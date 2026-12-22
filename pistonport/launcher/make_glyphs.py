"""Draw glyphs_xbox.bin, the Xbox button pictures boot.py puts in place of the PlayStation ones.

The game keeps each on-screen button as its own small BC3 texture, named by a hash. The pictures
here are drawn from scratch in the same style; nothing in the file comes from the game.

File: records of an 8-byte texture hash and the 4096 bytes after that texture's 256-byte GNF header.
Usage: python make_glyphs.py [preview.png]   (needs Pillow and NumPy)
"""
from pathlib import Path
import struct
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

here = Path(__file__).resolve().parent
FONT = here.parent.parent / "launcher/src/bin/pistonport/astryx/assets/themes/fonts/poppins/Poppins-Bold.ttf"
SIZE, SCALE = 64, 8          # texture size, and how much larger the pictures are drawn
BLUE, LIGHT = (0, 104, 232, 255), (214, 222, 240, 255)
DARK, MID = (26, 27, 33), (84, 86, 98)


def canvas():
    return Image.new("RGBA", (SIZE * SCALE, SIZE * SCALE), (0, 0, 0, 0))


def shaded(mask, top, bottom):
    """A vertical gradient cut out by mask."""
    n = SIZE * SCALE
    t = np.linspace(0, 1, n)[:, None, None]
    rgb = np.broadcast_to(np.array(top) * (1 - t) + np.array(bottom) * t, (n, n, 3)).astype(np.uint8)
    return Image.merge("RGBA", (*Image.fromarray(rgb, "RGB").split(), mask))


def solid(draw_shape, top, bottom):
    mask = Image.new("L", (SIZE * SCALE,) * 2, 0)
    draw_shape(ImageDraw.Draw(mask))
    return shaded(mask, top, bottom)


def box(cx, cy, rx, ry=None):
    ry = rx if ry is None else ry
    return [v * SCALE for v in (cx - rx, cy - ry, cx + rx, cy + ry)]


def text(image, value, cx, cy, size, fill, outline=(12, 12, 16, 255)):
    font = ImageFont.truetype(str(FONT), int(size * SCALE))
    ImageDraw.Draw(image).text((cx * SCALE, cy * SCALE), value, font=font, fill=fill, anchor="mm",
                               stroke_width=int(1.2 * SCALE), stroke_fill=outline)


def face(letter, ring, bright):
    im = canvas()
    im.alpha_composite(solid(lambda d: d.ellipse(box(29, 29, 28.5), 255), ring, [v * 3 // 4 for v in ring]))
    im.alpha_composite(solid(lambda d: d.ellipse(box(29, 29, 23), 255), MID, DARK))
    text(im, letter, 29, 29.5, 34, (*bright, 255))
    return im


def shoulder(label, trigger):
    # Bumpers are wide and flat, triggers tall with one rounded outer corner.
    left = label[0] == "L"
    def shape(grow):
        def draw(d):
            if trigger:
                area = [v * SCALE for v in (4 - grow, 2.5 - grow, 54 + grow, 55 + grow)]
                d.rounded_rectangle(area, (8 + grow) * SCALE, 255)
                # Cut the lower outer corner to a wide curve.
                n, r = SIZE * SCALE, (26 + grow) * SCALE
                cut = Image.new("L", (n, n), 255)
                x0 = area[0] if left else area[2] - r
                cd = ImageDraw.Draw(cut)
                cd.rectangle([x0, area[3] - r, x0 + r, area[3]], fill=0)
                cx = area[0] if left else area[2] - 2 * r
                cd.pieslice([cx, area[3] - 2 * r, cx + 2 * r, area[3]], 90 if left else 0, 180 if left else 90, fill=255)
                d._image.paste(0, mask=cut.point(lambda v: 255 - v))
            else:
                d.rounded_rectangle([v * SCALE for v in (2.5 - grow, 11 - grow, 55.5 + grow, 47 + grow)], (11 + grow) * SCALE, 255)
        return draw
    im = canvas()
    im.alpha_composite(solid(shape(2), BLUE[:3], (0, 84, 196)))
    im.alpha_composite(solid(shape(-1.5), MID, DARK))
    text(im, label, 29, 27 if trigger else 29.5, 31, LIGHT)
    return im


def system(kind):
    im = canvas()
    im.alpha_composite(solid(lambda d: d.ellipse(box(29, 29, 27), 255), BLUE[:3], (0, 84, 196)))
    im.alpha_composite(solid(lambda d: d.ellipse(box(29, 29, 23), 255), MID, DARK))
    d = ImageDraw.Draw(im)
    if kind == "menu":
        for y in (20, 29, 38):
            d.rounded_rectangle(box(29, y, 12.5, 2.4), 2 * SCALE, LIGHT)
    else:  # view: two overlapping windows
        d.rounded_rectangle(box(24.5, 25, 9, 7.5), 2 * SCALE, None, LIGHT, 3 * SCALE)
        d.rounded_rectangle(box(33, 33, 11, 9.5), 3 * SCALE, (45, 46, 54, 255))
        d.rounded_rectangle(box(33, 33, 9, 7.5), 2 * SCALE, None, LIGHT, 3 * SCALE)
    return im


def stick_click(label):
    im = canvas()  # this texture shows only its top-left 45x45 pixels
    im.alpha_composite(solid(lambda d: d.ellipse(box(22.5, 22.5, 22), 255), BLUE[:3], (0, 84, 196)))
    im.alpha_composite(solid(lambda d: d.ellipse(box(22.5, 22.5, 18.5), 255), MID, DARK))
    text(im, label, 22.5, 23, 21, LIGHT)
    return im


def shrink(im):
    """Average premultiplied colour, then spread edge colours outward so no dark fringe is encoded."""
    a = np.asarray(im, np.float64).reshape(SIZE, SCALE, SIZE, SCALE, 4)
    alpha = a[..., 3:].mean((1, 3))
    rgb = (a[..., :3] * a[..., 3:]).sum((1, 3)) / np.maximum(a[..., 3:].sum((1, 3)), 1e-9)
    known = alpha[..., 0] > 0
    for _ in range(4):
        total, count = np.zeros_like(rgb), np.zeros(known.shape)
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            near = np.roll(known, (dy, dx), (0, 1))
            total += np.roll(rgb, (dy, dx), (0, 1)) * near[..., None]
            count += near
        grow = ~known & (count > 0)
        rgb[grow] = total[grow] / count[grow][:, None]
        known |= grow
    return np.concatenate((rgb, alpha), 2).round().clip(0, 255)


def pack565(c):
    r, g, b = (c * (31, 63, 31) / 255).round().astype(int)
    return int(r << 11 | g << 5 | b)


def unpack565(v):
    return np.array([(v >> 11) * 255 / 31, (v >> 5 & 63) * 255 / 63, (v & 31) * 255 / 31])


def bc3(block):
    """One 4x4 RGBA block: endpoints along the main colour axis, then the nearest entries."""
    rgb, alpha = block[:, :3], block[:, 3]
    hi, lo = int(alpha.max()), int(alpha.min())
    if hi == lo:
        out = struct.pack("BB6x", hi, lo)
    else:
        table = np.array([hi, lo] + [((7 - i) * hi + i * lo) / 7 for i in range(1, 7)])
        bits = sum(int(k) << 3 * i for i, k in enumerate(np.abs(alpha[:, None] - table).argmin(1)))
        out = struct.pack("BB", hi, lo) + bits.to_bytes(6, "little")
    seen = rgb[alpha > 0] if (alpha > 0).any() else rgb
    mean = seen.mean(0)
    axis = np.linalg.eigh((seen - mean).T @ (seen - mean))[1][:, -1]
    along = (seen - mean) @ axis
    best = None
    for inset in (0, 1 / 16, 1 / 8):
        span = along.max() - along.min()
        ends = [pack565((mean + axis * t).clip(0, 255)) for t in (along.max() - span * inset, along.min() + span * inset)]
        c0, c1 = max(ends), min(ends)
        p, q = unpack565(c0), unpack565(c1)
        distance = ((rgb[:, None] - np.array([p, q, (2 * p + q) / 3, (p + 2 * q) / 3])) ** 2).sum(2)
        picks = distance.argmin(1) if c0 != c1 else np.zeros(16, int)
        error = (distance[np.arange(16), picks] * (alpha > 0)).sum()
        if best is None or error < best[0]:
            best = error, struct.pack("<HHI", c0, c1, sum(int(k) << 2 * i for i, k in enumerate(picks)))
    return out + best[1]


def encode(pixels):
    """Blocks in the order the texture stores them: 8x8-block tiles, bits of x and y interleaved."""
    out = bytearray()
    for ty in range(0, 16, 8):
        for tx in range(0, 16, 8):
            for i in range(64):
                x = tx + (i & 1 | i >> 1 & 2 | i >> 2 & 4)
                y = ty + (i >> 1 & 1 | i >> 2 & 2 | i >> 3 & 4)
                out += bc3(pixels[y * 4:y * 4 + 4, x * 4:x * 4 + 4].reshape(16, 4))
    return bytes(out)


def pictures():
    menu, view = system("menu"), system("view")
    return {
        "97064b57b9452f2f": face("A", (74, 148, 34), (140, 226, 84)),    # cbi_buttonx
        "4a90ad306c889d68": face("B", (178, 32, 28), (255, 98, 88)),     # cbi_buttoncircle
        "3c346083c0483936": face("X", (20, 98, 196), (96, 178, 255)),    # cbi_buttonsquare
        "d760ae25cffbf0aa": face("Y", (206, 148, 8), (255, 212, 72)),    # cbi_buttontriangle
        "f0ea10b0c4443c4a": shoulder("LB", False),                       # cbi_buttonl1
        "84b6df51abf8217f": shoulder("RB", False),                       # cbi_buttonr1
        "1a8a7e4deaf6645c": shoulder("LT", True),                        # cbi_buttonl2
        "4227fcad33d823c4": shoulder("RT", True),                        # cbi_buttonr2
        "1b93073912e9024c": menu,                                        # cbi_buttonoptions
        "89f792d4bfb149f9": menu,                                        # cbi_buttonstart
        "55e4bca53eda12af": view,                                        # cbi_buttonshare
        "e5b9c3321795fcbb": view,                                        # cbi_buttonselect
        "a1bc9d6bd087fc99": view,                                        # cbi_buttontouchpad
        "f16f1717d190810f": stick_click("RS"),                           # cbi_rstick_r3
    }


if __name__ == "__main__":
    drawn = {name: shrink(im) for name, im in pictures().items()}
    data = b"".join(bytes.fromhex(name) + encode(px) for name, px in drawn.items())
    (here / "glyphs_xbox.bin").write_bytes(data)
    if len(sys.argv) > 1:
        sheet = Image.new("RGBA", (SIZE * 7, SIZE * 2), (70, 90, 70, 255))
        for i, px in enumerate(drawn.values()):
            sheet.alpha_composite(Image.fromarray(px.astype(np.uint8), "RGBA"), (i % 7 * SIZE, i // 7 * SIZE))
        sheet.save(sys.argv[1])
