"""Prepare the CUSA07027 PistonPort image from an existing local game dump."""

import argparse
import hashlib
import importlib.util
import math
import os
import struct
import subprocess
import sys
from pathlib import Path

# What the four programs load into memory (see program_digest). CUSA07027 (Europe), CUSA07044
# (America and Asia) and CUSA07083 (Brazil) v01.00 share them.
PROGRAMS = {
    "eboot.bin": "36ccf9a9629a4f687aaa73fbfd6abdb91d6a7ed52a54b169bb55ff7131850d8b",
    "sce_module/libc.prx": "10f6712b122c3398255b805af4d71588145c43b890d60ed4fe471542e75050a5",
    "sce_module/libSceFios2.prx": "107e1c4260966576b6c2cbb066e62b01d2922eaf29cfd9d3c3edd9b062d9c561",
    "sce_module/libSceNpToolkit2.prx": "a61d84374910f654c7d7f45a0e5c811ae3a76b7b18bab19f850137a8fea8e7c1",
}
RESOLUTIONS = {
    "540p": (960, 540),
    "720p": (1280, 720),
    "1280x800": (1280, 800),
    "900p": (1600, 900),
    "native": (1920, 1080),
    "2560x1080": (2560, 1080),
    "1440p": (2560, 1440),
    "3440x1440": (3440, 1440),
    "3840x1600": (3840, 1600),
    "5120x1440": (5120, 1440),
    "4K": (3840, 2160),
}
_RESOLUTION_ALIASES = {
    "540p": "540p",
    "960x540": "540p",
    "720p": "720p",
    "1280x720": "720p",
    "1280x800": "1280x800",
    "800p": "1280x800",
    "900p": "900p",
    "1600x900": "900p",
    "native": "native",
    "1080p": "native",
    "1920x1080": "native",
    "2560x1080": "2560x1080",
    "1440p": "1440p",
    "2560x1440": "1440p",
    "3440x1440": "3440x1440",
    "3840x1600": "3840x1600",
    "5120x1440": "5120x1440",
    "4k": "4K",
    "2160p": "4K",
    "3840x2160": "4K",
}
# 512 is not offered: a player with Intel UHD graphics got black cars and scenery that 1024
# fixed (#16). Not reproduced on a UHD 770, where 512 is also no faster than 1024.
SHADOW_RESOLUTIONS = (1024, 2048, 3072, 4096)
FOV_SCALES = (85, 90, 95, 100, 110, 120, 130)
BASE_DMEM_MB = 5056
# The toolkit and public NetCtl callbacks use the same PS4 calling convention.
# Both use the offline network provider in this build.
ALIASES = {
    "wIsKy+TfeLs#libSceNetCtlForNpToolkit": "UJ+Z7Q+4ck0#libSceNetCtl",
    "TywrFKCoLGY#libSceSaveData": "ZkZhskCPXFw#libSceSaveData",
    "JELHf4xPufo#libSceNpManagerForToolkit": "3Zl8BePTh9Y#libSceNpManager",
    "u5oqtlIP+Fw#libSceNetCtlForNpToolkit": "iQw3iQPhvUQ#libSceNetCtl",
    "2oUqKR5odGc#libSceNetCtlForNpToolkit": "Rqm2OnZMCz0#libSceNetCtl",
}
EXPORTS = {
    "NWtTN10cJzE#libSceLibcInternalExt": "sceLibcHeapGetTraceInfo",
    "uWyW3v98sU4#libkernel": "sceKernelCheckReachability",
    "clVvL4ZDntw#libScePad": "scePadSetMotionSensorState",
    "WslcK1FQcGI#libkernel": "sceKernelIsNeoMode",
    "0z45PIH+SNI#libSceSaveData": "cars3_mount2",
    "j2AIqSqJP0w#libkernel": "cars3_getdents",
    "-o5uEDpN+oY#libkernel": "cars3_utc_to_local",
    "0NTHN1NKONI#libkernel": "cars3_local_to_utc",
    "XgvSuIdnMlw#libSceSaveData": "cars3_get_param",
    "65VH0Qaaz6s#libSceSaveData": "cars3_mount_info",
    "cGjO3wM3V28#libSceSaveData": "cars3_load_icon",
    "FIs3-UQT9sg#libScePosix": "cars3_get_sched",
    "Xs9hdiD7sAA#libScePosix": "cars3_set_sched",
    "isruqthpYcw#libSceSharePlay": "cars3_share_initialize",
    "UaLjloJinow#libSceSharePlay": "cars3_share_terminate",
    "kvYEw2lBndk#libSceGameLiveStreaming": "cars3_stream_initialize",
    "9yK6Fk8mKOQ#libSceGameLiveStreaming": "cars3_stream_terminate",
    "wuI7c7UNk0A#libSceUserServiceForNpToolkit": "cars3_user_subscribe",
    "spW--yoLQ9o#libSceUserServiceForNpToolkit": "cars3_user_unsubscribe",
    "0c7HbXRKUt4#libSceNpManagerForToolkit": "cars3_np_subscribe",
    "YIvqqvJyjEc#libSceNpManagerForToolkit": "cars3_np_unsubscribe",
    "v6EZ-YWRdMs#libScePlayGo": "scePlayGoGetEta",
    "3OMbYZBaa50#libScePlayGo": "scePlayGoGetLanguageMask",
    "Nn7zKwnA5q0#libScePlayGo": "scePlayGoGetToDoList",
    "-Q1-u1a7p0g#libScePlayGo": "scePlayGoPrefetch",
    "LosLlHOpNqQ#libScePlayGo": "scePlayGoSetLanguageMask",
    "BpFoboUJoZU#libkernel": "sceKernelCreateEventFlag",
    "8mql9OcQnd4#libkernel": "sceKernelDeleteEventFlag",
    "IOnSvHzqu6A#libkernel": "sceKernelSetEventFlag",
    "7uhBFWRAS60#libkernel": "sceKernelClearEventFlag",
    "JTvBflhYazQ#libkernel": "sceKernelWaitEventFlag",
    "9lvj5DjHZiA#libkernel": "sceKernelPollEventFlag",
    "hVYD7Ou2pCQ#libSceFiber": "sceFiberInitialize",
    "JeNX5F-NzQU#libSceFiber": "sceFiberFinalize",
    "p+zLIOg27zU#libSceFiber": "sceFiberGetSelf",
    "B0ZX2hx9DMw#libSceFiber": "sceFiberReturnToThread",
    "a0LLrZWac0M#libSceFiber": "sceFiberRun",
    "PFT2S-tJ7Uk#libSceFiber": "sceFiberSwitch",
}
IMPORTS = {
    "IWIBBdTHit4#libkernel": "cars3_map_flag_page",
    "eV9wAD2riIA#libkernel": "cars3_kernel_stat",
    "geDaqgH9lTg#libkernel": "cars3_key_create",
    "gjP9-KQzoUk#libScePad": "cars3_pad_info",
    "32HQAQdwM2o#libSceSaveData": "cars3_mount",
    "1G3lF1Gg1k8#libkernel": "cars3_open",
    "Cg4srZ6TKbU#libkernel": "cars3_read",
    "UK2Tl2DWUns#libkernel": "cars3_close",
    "oib76F-12fk#libkernel": "cars3_seek",
    "taRWhTJFTgE#libkernel": "cars3_get_direntries",
    "kOcnerypnQA#libkernel": "cars3_zone",
    "uWIYLFkkwqk#libScePlayGo": "cars3_chunk_locus",
    "188x57JYp0g#libkernel": "cars3_sem_create",
    "R1Jvn8bSCW8#libkernel": "cars3_sem_delete",
    "Zxa0VhQVTsk#libkernel": "cars3_sem_wait",
    "4czppHBiriw#libkernel": "cars3_sem_signal",
    "1tKyG7RlMJo#libkernel": "cars3_thread_priority",
    "aI+OeCz8xrQ#libkernel": "cars3_thread_self",
    "W0Hpm2X0uPE#libkernel": "cars3_set_priority",
    "+BzXYkqYeLE#libkernel": "cars3_key_set",
    "eoht7mQOCmo#libkernel": "cars3_key_get",
}


def set_60fps_presentation(image):
    # CUSA07027 01.00 requests two vblanks in the base-PS4 mode. Select one
    # both when opening VideoOut (zero-based rate) and when restoring the
    # renderer's setting after a transition (one-based interval).
    changes = [
        (0x5A8C5, "0f b6 f1 41 89 74 24 50", "31 f6 90 41 89 74 24 50"),
        (0x58D333, "be 02 00 00 00 55", "be 01 00 00 00 55"),
        # If a pixel counter's valid bit is still clear, Octane already has
        # a timeout path. Poll for at most 500 us instead of 20 ms. Leave the
        # separate frame-ready wait, the result checks and the simulation
        # timestep untouched.
        (0x78037, "48 05 20 4e 00 00", "48 05 f4 01 00 00"),
    ]
    for offset, original, replacement in changes:
        expected = bytes.fromhex(original)
        if image[offset : offset + len(expected)] != expected:
            raise ValueError(f"Unexpected presentation code at {offset:#x}")
        image[offset : offset + len(expected)] = bytes.fromhex(replacement)


def parse_resolution(value):
    key = _RESOLUTION_ALIASES.get(str(value or "").strip().lower(), "native")
    return key, RESOLUTIONS[key]


def parse_shadow_resolution(value):
    try:
        size = int(str(value).strip())
    except (TypeError, ValueError):
        return 2048
    if size == 512:  # saved by v1.1.16 and older
        return 1024
    return size if size in SHADOW_RESOLUTIONS else 2048


def parse_fov_scale(value):
    try:
        scale = int(str(value).strip())
    except (TypeError, ValueError):
        return 100
    return scale if scale in FOV_SCALES else 100


def required_heap_spec(resolution="native", shadow_resolution=2048):
    _, (width, height) = parse_resolution(resolution)
    shadow = parse_shadow_resolution(shadow_resolution)
    pixels = width * height
    if pixels > 5_000_000:
        return b'size="3.6G"', 8192
    if pixels > 2_200_000 or shadow > 2048:
        return b'size="2.8G"', 6144
    return None, BASE_DMEM_MB


def required_dmem_mb(resolution="native", shadow_resolution=2048):
    return required_heap_spec(resolution, shadow_resolution)[1]


def _probe_image_offset(data):
    header = struct.Struct("<8s6Q")
    if len(data) < 104:
        raise ValueError("Truncated PistonPort image")
    magic, size, _entry, ns, nr, ni, _flags = header.unpack_from(data)
    if magic != b"G3PROBE5":
        raise ValueError("Unsupported PistonPort image version")
    nmods = struct.unpack_from("<Q", data, 96)[0]
    binding_start = 104 + 56 * nmods
    if binding_start + 8 > len(data):
        raise ValueError("Unexpected probe image layout")
    nb = struct.unpack_from("<Q", data, binding_start)[0]
    segment_start = binding_start + 8 + nb * 24
    name_start = segment_start + ns * 24
    relocation_start = name_start + ni * 128
    image_start = relocation_start + nr * 32
    if image_start + size != len(data):
        raise ValueError("Unexpected probe image layout")
    return image_start, size


def _replace_bytes(image, offset, expected, replacement, label):
    end = offset + len(expected)
    if image[offset:end] != expected:
        raise ValueError(f"Unexpected {label} bytes at {offset:#x}")
    image[offset:end] = replacement


def patch_graphics(
    image,
    resolution="native",
    shadow_resolution=2048,
    motion_blur=False,
    fov_scale=100,
    skip_intro=False,
    high_lod=False,
    bloom=True,
):
    """Patch CUSA07027 01.00 guest image for resolution, ultrawide, shadows, FOV, LOD, intro skip, bloom, and motion blur."""
    res_key, (width, height) = parse_resolution(resolution)
    shadow = parse_shadow_resolution(shadow_resolution)
    fov = parse_fov_scale(fov_scale)

    if (width, height) != (1920, 1080):
        w0 = struct.pack("<I", 1920)
        h0 = struct.pack("<I", 1080)
        wh0 = w0 + h0
        w1 = struct.pack("<I", width)
        h1 = struct.pack("<I", height)
        wh1 = w1 + h1
        w0_16 = struct.pack("<H", 1920)
        h0_16 = struct.pack("<H", 1080)
        w1_16 = struct.pack("<H", width)
        h1_16 = struct.pack("<H", height)
        sw0_16 = struct.pack("<H", 1600)
        sh0_16 = struct.pack("<H", 900)
        hw0_16 = struct.pack("<H", 960)
        hh0_16 = struct.pack("<H", 540)
        hw1_16 = struct.pack("<H", width // 2)
        hh1_16 = struct.pack("<H", height // 2)
        # Update all internal render-target, VideoOut, initial viewport, scissor,
        # viewport-builder (1P/2P and 3P/4P splitscreen), and 3P/4P composite sites
        # while leaving the 1920x1080 UI layout intact.
        for offset, expected, replacement in (
            (0x4467EB, wh0, wh1),
            (0x5649C, wh0, wh1),
            (0x56DB8, w0, w1),
            (0x56DBF, h0, h1),
            (0xDE0370, wh0, wh1),
            (0xDE0380, wh0, wh1),
            (0x5A970, w0, w1),
            (0x5A976, h0, h1),
            (0x5A98B, w0, w1),
            (0x5A991, h0, h1),
            (0x8BD17, w0_16, w1_16),
            (0x8BD1D, h0_16, h1_16),
            (0x8BD3D, w0_16, w1_16),
            (0x8BD41, sw0_16, w1_16),
            (0x8BD45, sh0_16, h1_16),
            (0x8BD58, h0_16, h1_16),
            (0x7BEE8D, hw0_16 + hh0_16, hw1_16 + hh1_16),
            (0x7BEEAA, hw0_16, hw1_16),
            (0x7BEEB9, hh0_16, hh1_16),
        ):
            _replace_bytes(image, offset, expected, replacement, f"resolution ({res_key})")

        aspect = width / height
        if abs(aspect - (16.0 / 9.0)) > 1e-4:
            ar0_f = struct.pack("<f", 16.0 / 9.0)
            iar0_f = struct.pack("<f", 9.0 / 16.0)
            ar1_f = struct.pack("<f", aspect)
            iar1_f = struct.pack("<f", height / width)
            ar0_d = bytes.fromhex("00 00 00 20 c7 71 fc 3f")
            ar1_d = struct.pack("<d", aspect)
            for offset, expected, replacement in (
                (0x564E2, ar0_f, ar1_f),
                (0xDE0958, iar0_f + ar0_f, iar1_f + ar1_f),
                (0xDE0968, iar0_f + ar0_f, iar1_f + ar1_f),
                (0xE84630, ar0_d, ar1_d),
            ):
                _replace_bytes(image, offset, expected, replacement, f"aspect ratio ({res_key})")
            if aspect > (16.0 / 9.0) + 1e-4:
                # Switch ultrawide FOV handling from Vert- cropping to Hor+ so wider
                # displays expand horizontal view instead of zooming vertically.
                _replace_bytes(
                    image,
                    0x2EA99A,
                    bytes.fromhex("76 48"),
                    bytes.fromhex("eb 48"),
                    f"ultrawide Hor+ ({res_key})",
                )
                # Widen Scaleform's centered 2D orthographic canvas width from 1920.0f
                # to 1080.0f * aspect so 16:9 menus, HUD, and button prompts stay
                # 1:1 proportional and centered instead of stretching horizontally.
                ui_width = struct.pack("<f", 1080.0 * aspect)
                _replace_bytes(
                    image,
                    0x36A487,
                    struct.pack("<f", 1920.0),
                    ui_width,
                    f"ultrawide HUD width ({res_key})",
                )

    if shadow != 2048:
        # Octane reads a single base shadow-map float (2048.0f) and multiplies it
        # by the splitscreen scale factor (1.0 / 0.75 / 0.5) for the 3-cascade map.
        _replace_bytes(
            image,
            0xE32710,
            struct.pack("<f", 2048.0),
            struct.pack("<f", float(shadow)),
            f"shadow resolution ({shadow})",
        )

    if fov != 100:
        # Redirect camera FieldOfView deg->rad load to a 4-byte aligned padding
        # slot right after the function's tail jump, holding (pi/180) * fov_scale.
        scaled_deg2rad = struct.pack("<f", (math.pi / 180.0) * (fov / 100.0))
        _replace_bytes(
            image,
            0x2EA3A7,
            bytes.fromhex("48 8d 05 7a 32 af 00"),
            bytes.fromhex("48 8d 05 2e 00 00 00"),
            f"FOV load ({fov}%)",
        )
        _replace_bytes(
            image,
            0x2EA3DC,
            bytes.fromhex("90 90 90 90"),
            scaled_deg2rad,
            f"FOV constant ({fov}%)",
        )

    if skip_intro:
        # Skip the boot logo video loop (AvLogo / WBG_Logo / Pixar_Logo / DIS / CESA)
        # while keeping Bink setup/teardown intact, and zero the static splash timer.
        _replace_bytes(
            image,
            0x8B0562,
            bytes.fromhex("45 31 e4 4c 8d 7d 90"),
            bytes.fromhex("e9 da 01 00 00 90 90"),
            "skip intro videos",
        )
        _replace_bytes(
            image,
            0x69F3E7,
            bytes.fromhex("81 fb b7 0b 00 00"),
            bytes.fromhex("81 fb 00 00 00 00"),
            "skip logo splash timer",
        )

    if high_lod:
        # Enable Cars 3's built-in ForceHighLOD global flag so cars and track
        # props keep full-detail geometry instead of popping to low-LOD meshes.
        _replace_bytes(
            image,
            0x8C7BF1,
            bytes.fromhex("e8 6a b6 fe ff"),
            bytes.fromhex("b0 01 90 90 90"),
            "force high LOD",
        )

    # Fix high-FPS car smear: Octane scales per-car stencil reprojection blur by
    # (42.0 / dt_ms) / 14.0, which quadruples blur intensity at 120 FPS. Always
    # branch to the 33.0 ms reference divisor so shutter blur scales cleanly.
    _replace_bytes(
        image,
        0x7B1C9D,
        bytes.fromhex("74 0e"),
        bytes.fromhex("eb 0e"),
        "motion blur shutter",
    )
    if not motion_blur:
        # Skip MotionBlurPrepare + per-frame callback + MotionBlur composite.
        _replace_bytes(
            image,
            0x7BE789,
            bytes.fromhex("0f 84 7c 01 00 00"),
            bytes.fromhex("e9 7d 01 00 00 90"),
            "motion blur toggle",
        )

    if not bloom:
        # Zero g_LowWeight and g_HighWeight in Octane's Bloom UpscaleAccum setup
        # so bloomBuffer still clears cleanly to 0.0 each frame without glow.
        for offset, label in (
            (0x7CA4F4, "bloom low weight"),
            (0x7CA52D, "bloom high weight"),
        ):
            _replace_bytes(
                image,
                offset,
                bytes.fromhex("41 8b 4c 24 04"),
                bytes.fromhex("31 c9 90 90 90"),
                label,
            )

    xml_size, _ = required_heap_spec(res_key, shadow)
    if xml_size is not None:
        # Expand Octane's embedded GPU Data direct-memory heap XML entry (11 bytes)
        # so 1440p / ultrawide / 4K render targets and 3072 / 4096 shadows fit cleanly.
        _replace_bytes(image, 0xE3C4AE, b'size="2.2G"', xml_size, "GPU Data heap XML")


def patch_nptoolkit_trophy_sync(image):
    # Cars 3's Trophy Processor thread (0x43d20) allocates libSceNpToolkit2
    # Response structs on the stack (-88(%rbp)), calls unlockTrophy /
    # registerTrophyPack without clearing param.isAsync, and immediately
    # destroys the stack Response and yields. On Windows x64, sched_yield()'s
    # return address lands at that exact stack slot (-88(%rbp)), so when the
    # NpToolkit2 worker thread later writes {returnCode, state=0} (e.g.
    # 0x0000000080551609 for TROPHY_ALREADY_UNLOCKED), sched_yield() returns
    # into 0x80551609 and faults. Force both Trophy calls to wait for
    # Response::isPending() before returning.
    _replace_bytes(
        image,
        0x194C9A2,
        bytes.fromhex("41 80 7e 10 00 75 6c"),
        bytes.fromhex("41 80 7e 10 00 90 90"),
        "NpToolkit2 Trophy unlockTrophy sync wait",
    )
    _replace_bytes(
        image,
        0x194CB68,
        bytes.fromhex("41 80 7f 10 00 0f 85 9a 00 00 00"),
        bytes.fromhex("41 80 7f 10 00 90 90 90 90 90 90"),
        "NpToolkit2 Trophy registerTrophyPack sync wait",
    )


def apply_graphics_patches(
    base_path,
    output_path,
    resolution="native",
    shadow_resolution=2048,
    motion_blur=False,
    fov_scale=100,
    skip_intro=False,
    high_lod=False,
    bloom=True,
):
    base_path = Path(base_path)
    output_path = Path(output_path)
    data = base_path.read_bytes()
    image_start, _ = _probe_image_offset(data)
    image = bytearray(data[image_start:])
    patch_graphics(
        image,
        resolution=resolution,
        shadow_resolution=shadow_resolution,
        motion_blur=motion_blur,
        fov_scale=fov_scale,
        skip_intro=skip_intro,
        high_lod=high_lod,
        bloom=bloom,
    )
    if len(image) >= 0x194CB73:
        patch_nptoolkit_trophy_sync(image)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    tmp = output_path.with_name(f"{output_path.name}.{os.getpid()}.tmp")
    with tmp.open("wb") as handle:
        handle.write(data[:image_start])
        handle.write(image)
    tmp.replace(output_path)
    return output_path


def program_digest(data, reference):
    """Identify a program by what it loads, or None when it cannot be read. Dump tools wrap the
    same program differently (SELF, or a plain ELF as emulators use), so file hashes differ."""
    spec = importlib.util.spec_from_file_location("ps4_self", Path(reference) / "scripts/prepare.py")
    parser = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(parser)
    try:
        elf, header, segments, _, _ = parser.parse_self(data)
    except (ValueError, struct.error):
        return None
    h = hashlib.sha256(struct.pack("<Q", header[4]))
    for p in segments:
        if p["type"] in (1, 2, 0x61000000, 0x61000010):  # load, dynamic, its tables, relro
            h.update(struct.pack("<IIQQQ", p["type"], p["flags"], p["vaddr"], p["filesz"], p["memsz"]))
            h.update(elf[p["offset"]:p["offset"] + p["filesz"]])
    return h.hexdigest()


def prepare(game, reference, llvm, out, shad, prebuilt=None):
    from elftools.elf.elffile import ELFFile

    if program_digest((game / "eboot.bin").read_bytes(), reference) != PROGRAMS["eboot.bin"]:
        raise ValueError("Unsupported eboot.bin. This profile targets Cars 3: Driven to Win (CUSA07027 / CUSA07044 / CUSA07083) 01.00.")
    out.mkdir(parents=True, exist_ok=True)
    for tool in ("prepare.py", "link_modules.py"):
        command = [sys.executable, reference / "scripts" / tool, game, "--out", out]
        if tool == "link_modules.py":
            command += [
                "--modules",
                "libc.prx",
                "libSceFios2.prx",
                "libSceNpToolkit2.prx",
            ]
        subprocess.run(command, check=True)
    source = Path(__file__).resolve().parent
    original = (out / "boot-linked.bin").read_bytes()
    header = struct.Struct("<8s6Q")
    magic, size, entry, ns, nr, ni, flags = header.unpack_from(original)
    if magic != b"G3PROBE5":
        raise ValueError("Unsupported PistonPort image version")
    nmods = struct.unpack_from("<Q", original, 96)[0]
    binding_start = 104 + 56 * nmods
    nb = struct.unpack_from("<Q", original, binding_start)[0]
    segment_start = binding_start + 8 + nb * 24
    name_start = segment_start + ns * 24
    relocation_start = name_start + ni * 128
    image_start = relocation_start + nr * 32
    if image_start + size != len(original):
        raise ValueError("Unexpected probe image layout")

    base = (size + 0xFFFF) & ~0xFFFF
    if prebuilt is not None:
        elf = prebuilt
    else:
        from fibers import compile_fibers

        obj = out / "cars3-runtime.o"
        elf = out / "cars3-runtime.elf"
        subprocess.run(
            [
                llvm / "clang.exe",
                "-target",
                "x86_64-none-elf",
                "-O2",
                "-ffreestanding",
                "-fPIC",
                "-fno-stack-protector",
                "-c",
                source / "cars3_runtime.c",
                "-o",
                obj,
            ],
            check=True,
        )
        fibers = compile_fibers(shad, source, llvm, out)
        events = out / "cars3-events.o"
        saves = out / "cars3-save.o"
        subprocess.run(
            [
                llvm / "clang.exe",
                "-target",
                "x86_64-none-elf",
                "-O2",
                "-ffreestanding",
                "-fPIC",
                "-fno-stack-protector",
                "-c",
                source / "save_info.c",
                "-o",
                saves,
            ],
            check=True,
        )
        subprocess.run(
            [
                llvm / "clang.exe",
                "-target",
                "x86_64-none-elf",
                "-O2",
                "-ffreestanding",
                "-fPIC",
                "-fno-stack-protector",
                "-c",
                source / "event_flags.c",
                "-o",
                events,
            ],
            check=True,
        )
        subprocess.run(
            [
                llvm / "ld.lld.exe",
                "-T",
                source / "runtime.ld",
                f"--defsym=CARS3_BASE={base}",
                "-e",
                "cars3_module_start",
                obj,
                fibers,
                events,
                saves,
                "-o",
                elf,
            ],
            check=True,
        )
    image = bytearray(original[image_start:])
    set_60fps_presentation(image)
    segments = []
    bindings = []
    relocations = []
    names = [
        original[pos : pos + 128].split(b"\0", 1)[0].decode("ascii")
        for pos in range(name_start, relocation_start, 128)
    ]
    names.extend(name for name in IMPORTS if name not in names)
    bound = {
        struct.unpack_from("<Q", original, pos)[0]
        for pos in range(binding_start + 8, segment_start, 24)
    }
    with elf.open("rb") as f:
        module = ELFFile(f)
        for seg in module.iter_segments("PT_LOAD"):
            addr, length, perms = seg["p_vaddr"], seg["p_memsz"], seg["p_flags"]
            if not length or addr < len(image) or addr + length > 512 * 1024**2:
                raise ValueError("Invalid native runtime segment")
            data = seg.data()
            image.extend(bytes(addr + length - len(image)))
            image[addr : addr + len(data)] = data
            segments.append((addr, length, perms))
        symbols = module.get_section_by_name(".symtab")
        initializer = symbols.get_symbol_by_name("cars3_module_start")[0]["st_value"]
        for nid, name in EXPORTS.items():
            index = names.index(nid)
            address = symbols.get_symbol_by_name(name)[0]["st_value"]
            if index in bound or not any(
                p & 1 and a <= address < a + n for a, n, p in segments
            ):
                raise ValueError(f"Invalid binding for {name}")
            bindings.append((index, address, 1))
        for nid, name in IMPORTS.items():
            slot = symbols.get_symbol_by_name(name)[0]["st_value"]
            if not any(
                p & 2 and a <= slot and slot + 8 <= a + n for a, n, p in segments
            ):
                raise ValueError(f"Invalid runtime import slot {name}")
            relocations.append((slot, 1, names.index(nid), 0))
    path = out / "cars3-native.bin"
    tmp = path.with_suffix(".tmp")
    with tmp.open("wb") as f:
        f.write(
            header.pack(
                magic,
                len(image),
                entry,
                ns + len(segments),
                nr + len(relocations),
                len(names),
                flags,
            )
        )
        f.write(original[header.size : 96])
        f.write(struct.pack("<Q", nmods + 1))
        f.write(original[104:binding_start])
        f.write(struct.pack("<7Q", base, len(image) - base, initializer, 0, 0, 0, 0))
        f.write(struct.pack("<Q", nb + len(bindings)))
        f.write(original[binding_start + 8 : segment_start])
        for row in bindings:
            f.write(struct.pack("<3Q", *row))
        f.write(original[segment_start:name_start])
        for row in segments:
            f.write(struct.pack("<3Q", *row))
        for name in names:
            f.write(ALIASES.get(name, name).encode("ascii").ljust(128, b"\0"))
        f.write(original[relocation_start:image_start])
        for row in relocations:
            f.write(struct.pack("<4Q", *row))
        f.write(image)
    tmp.replace(path)
    print(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("game", "reference", "llvm", "out", "shad"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    prepare(
        *(
            path.resolve()
            for path in (args.game, args.reference, args.llvm, args.out, args.shad)
        )
    )
