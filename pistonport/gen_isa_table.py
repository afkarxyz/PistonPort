"""Generate a G3ISA1 rewrite table for Cars 3: Driven to Win (CUSA07027 / CUSA07044 / CUSA07083).

Scans all executable segments of a prepared G3PROBE5 image for MOVBE, BMI1
(ANDN, BEXTR, BLSI, BLSMSK, BLSR, TZCNT), and LZCNT instructions and emits a
G3ISA1 binary table consumed by spartanport-probe's `--isa-rewrite` loader.
"""
from __future__ import annotations

import hashlib
import struct
import sys
from pathlib import Path

from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import (
    X86_OP_MEM,
    X86_OP_REG,
    X86_REG_AX, X86_REG_BX, X86_REG_CX, X86_REG_DX,
    X86_REG_SI, X86_REG_DI, X86_REG_BP, X86_REG_SP,
    X86_REG_R8W, X86_REG_R9W, X86_REG_R10W, X86_REG_R11W,
    X86_REG_R12W, X86_REG_R13W, X86_REG_R14W, X86_REG_R15W,
    X86_REG_EAX, X86_REG_EBX, X86_REG_ECX, X86_REG_EDX,
    X86_REG_ESI, X86_REG_EDI, X86_REG_EBP, X86_REG_ESP,
    X86_REG_R8D, X86_REG_R9D, X86_REG_R10D, X86_REG_R11D,
    X86_REG_R12D, X86_REG_R13D, X86_REG_R14D, X86_REG_R15D,
    X86_REG_RAX, X86_REG_RBX, X86_REG_RCX, X86_REG_RDX,
    X86_REG_RSI, X86_REG_RDI, X86_REG_RBP, X86_REG_RSP,
    X86_REG_R8, X86_REG_R9, X86_REG_R10, X86_REG_R11,
    X86_REG_R12, X86_REG_R13, X86_REG_R14, X86_REG_R15,
    X86_REG_RIP, X86_REG_INVALID,
)

ISA_MOVBE_LOAD = 1
ISA_MOVBE_STORE = 2
ISA_LZCNT = 3
ISA_TZCNT = 4
ISA_ANDN = 5
ISA_BEXTR = 6
ISA_BLSI = 7
ISA_BLSMSK = 8
ISA_BLSR = 9

ISA_MODE_JMP = 0
ISA_MODE_INT3 = 2

ISA_NO_REG = 0xFF
ISA_MEM_NONE = 0
ISA_MEM_DST = 1
ISA_MEM_SRC = 2
ISA_MEM_RIP_RELATIVE = 1

REG_MAP: dict[int, tuple[int, int]] = {
    # 16-bit
    X86_REG_AX: (0, 16), X86_REG_CX: (1, 16), X86_REG_DX: (2, 16), X86_REG_BX: (3, 16),
    X86_REG_SP: (4, 16), X86_REG_BP: (5, 16), X86_REG_SI: (6, 16), X86_REG_DI: (7, 16),
    X86_REG_R8W: (8, 16), X86_REG_R9W: (9, 16), X86_REG_R10W: (10, 16), X86_REG_R11W: (11, 16),
    X86_REG_R12W: (12, 16), X86_REG_R13W: (13, 16), X86_REG_R14W: (14, 16), X86_REG_R15W: (15, 16),
    # 32-bit
    X86_REG_EAX: (0, 32), X86_REG_ECX: (1, 32), X86_REG_EDX: (2, 32), X86_REG_EBX: (3, 32),
    X86_REG_ESP: (4, 32), X86_REG_EBP: (5, 32), X86_REG_ESI: (6, 32), X86_REG_EDI: (7, 32),
    X86_REG_R8D: (8, 32), X86_REG_R9D: (9, 32), X86_REG_R10D: (10, 32), X86_REG_R11D: (11, 32),
    X86_REG_R12D: (12, 32), X86_REG_R13D: (13, 32), X86_REG_R14D: (14, 32), X86_REG_R15D: (15, 32),
    # 64-bit
    X86_REG_RAX: (0, 64), X86_REG_RCX: (1, 64), X86_REG_RDX: (2, 64), X86_REG_RBX: (3, 64),
    X86_REG_RSP: (4, 64), X86_REG_RBP: (5, 64), X86_REG_RSI: (6, 64), X86_REG_RDI: (7, 64),
    X86_REG_R8: (8, 64), X86_REG_R9: (9, 64), X86_REG_R10: (10, 64), X86_REG_R11: (11, 64),
    X86_REG_R12: (12, 64), X86_REG_R13: (13, 64), X86_REG_R14: (14, 64), X86_REG_R15: (15, 64),
}

MNEMONIC_KIND = {
    "lzcnt": ISA_LZCNT,
    "tzcnt": ISA_TZCNT,
    "andn": ISA_ANDN,
    "bextr": ISA_BEXTR,
    "blsi": ISA_BLSI,
    "blsmsk": ISA_BLSMSK,
    "blsr": ISA_BLSR,
}

RECORD_STRUCT = struct.Struct("<Q12B4sq15sB15sB")
HEADER_STRUCT = struct.Struct("<8sQ32s4I")
assert RECORD_STRUCT.size == 64
assert HEADER_STRUCT.size == 64


def parse_probe_image(data: bytes):
    magic, size, _entry, ns, nr, ni, _flags = struct.unpack_from("<8s6Q", data, 0)
    if magic != b"G3PROBE5":
        raise ValueError(f"Unsupported image magic: {magic!r}")
    nmods = struct.unpack_from("<Q", data, 96)[0]
    binding_start = 104 + 56 * nmods
    nb = struct.unpack_from("<Q", data, binding_start)[0]
    segment_start = binding_start + 8 + nb * 24
    name_start = segment_start + ns * 24
    relocation_start = name_start + ni * 128
    image_start = relocation_start + nr * 32
    if image_start + size != len(data):
        raise ValueError("Unexpected G3PROBE5 layout")
    segs = [struct.unpack_from("<3Q", data, segment_start + i * 24) for i in range(ns)]
    return data[image_start : image_start + size], segs


def encode_mem(insn, op):
    m = op.mem
    if m.base == X86_REG_RIP:
        if m.index != X86_REG_INVALID:
            raise ValueError(f"RIP-relative with index at {insn.address:#x}")
        return ISA_NO_REG, ISA_NO_REG, 0, ISA_MEM_RIP_RELATIVE, insn.address + insn.size + m.disp
    base = ISA_NO_REG if m.base == X86_REG_INVALID else REG_MAP[m.base][0]
    index = ISA_NO_REG if m.index == X86_REG_INVALID else REG_MAP[m.index][0]
    scale = m.scale if index != ISA_NO_REG else 1
    return base, index, scale, 0, m.disp


def build_record(insn) -> bytes:
    ops = insn.operands
    length = insn.size
    if length < 4 or length > 15:
        raise ValueError(f"Unsupported length {length} at {insn.address:#x}")
    mode = ISA_MODE_JMP if length >= 5 else ISA_MODE_INT3

    dst = src1 = src2 = ISA_NO_REG
    mem_slot = ISA_MEM_NONE
    base = index = ISA_NO_REG
    scale = 0
    mem_flags = 0
    disp = 0

    if insn.mnemonic == "movbe":
        if ops[0].type == X86_OP_REG and ops[1].type == X86_OP_MEM:
            kind = ISA_MOVBE_LOAD
            dst, width = REG_MAP[ops[0].reg]
            mem_slot = ISA_MEM_SRC
            base, index, scale, mem_flags, disp = encode_mem(insn, ops[1])
        elif ops[0].type == X86_OP_MEM and ops[1].type == X86_OP_REG:
            kind = ISA_MOVBE_STORE
            src1, width = REG_MAP[ops[1].reg]
            mem_slot = ISA_MEM_DST
            base, index, scale, mem_flags, disp = encode_mem(insn, ops[0])
        else:
            raise ValueError(f"Unexpected movbe operands at {insn.address:#x}")
    else:
        kind = MNEMONIC_KIND[insn.mnemonic]
        dst, width = REG_MAP[ops[0].reg]
        if len(ops) == 2:
            if ops[1].type == X86_OP_REG:
                src1 = REG_MAP[ops[1].reg][0]
            elif ops[1].type == X86_OP_MEM:
                mem_slot = ISA_MEM_SRC
                base, index, scale, mem_flags, disp = encode_mem(insn, ops[1])
            else:
                raise ValueError(f"Unexpected op1 at {insn.address:#x}")
        elif len(ops) == 3:
            if kind == ISA_ANDN:
                src1 = REG_MAP[ops[1].reg][0]
                if ops[2].type == X86_OP_REG:
                    src2 = REG_MAP[ops[2].reg][0]
                elif ops[2].type == X86_OP_MEM:
                    mem_slot = ISA_MEM_SRC
                    base, index, scale, mem_flags, disp = encode_mem(insn, ops[2])
                else:
                    raise ValueError(f"Unexpected andn op2 at {insn.address:#x}")
            elif kind == ISA_BEXTR:
                if ops[1].type == X86_OP_REG:
                    src1 = REG_MAP[ops[1].reg][0]
                elif ops[1].type == X86_OP_MEM:
                    mem_slot = ISA_MEM_SRC
                    base, index, scale, mem_flags, disp = encode_mem(insn, ops[1])
                else:
                    raise ValueError(f"Unexpected bextr op1 at {insn.address:#x}")
                src2 = REG_MAP[ops[2].reg][0]
            else:
                raise ValueError(f"Unexpected 3-op kind {kind} at {insn.address:#x}")
        else:
            raise ValueError(f"Unexpected operand count {len(ops)} at {insn.address:#x}")

    orig = bytes(insn.bytes).ljust(15, b"\x00")
    return RECORD_STRUCT.pack(
        insn.address,
        length, kind, width, mode,
        dst, src1, src2, mem_slot,
        base, index, scale, mem_flags,
        b"\x00\x00\x00\x00",
        disp,
        orig,
        0,
        b"\x00" * 15,
        0,
    )


def generate(image_path: Path, out_path: Path) -> None:
    image, segs = parse_probe_image(image_path.read_bytes())
    md = Cs(CS_ARCH_X86, CS_MODE_64)
    md.detail = True
    targets = set(MNEMONIC_KIND) | {"movbe"}
    records: list[tuple[int, bytes]] = []
    counts: dict[str, int] = {}

    for addr, ssz, sfl in segs:
        if not (sfl & 1):
            continue
        code = image[addr : addr + ssz]
        off = 0
        while off < len(code):
            found_any = False
            for insn in md.disasm(code[off:], addr + off):
                found_any = True
                if insn.mnemonic in targets:
                    records.append((insn.address, build_record(insn)))
                    counts[insn.mnemonic] = counts.get(insn.mnemonic, 0) + 1
                off = (insn.address - addr) + insn.size
            if not found_any:
                off += 1

    records.sort(key=lambda r: r[0])
    digest = hashlib.sha256(image).digest()
    header = HEADER_STRUCT.pack(b"G3ISA1\x00\x00", len(image), digest, len(records), 0, 0, 0)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    with out_path.open("wb") as f:
        f.write(header)
        for _, rec in records:
            f.write(rec)
    print(f"Wrote {len(records)} sites ({out_path.stat().st_size} bytes) to {out_path}")
    print("Breakdown:", counts)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(f"Usage: {sys.argv[0]} <prepared.bin> <out_isa_rewrite.bin>")
    generate(Path(sys.argv[1]), Path(sys.argv[2]))
