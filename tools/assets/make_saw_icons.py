#!/usr/bin/env python3
"""Status bar pictures of the chainsaw, 24 x 16, as gfx/inv_saw.lmp and friends.   usage: make_saw_icons.py [--check FILE.png]

inv_saw     in the bag            inv2_saw   in the hand            inva1_saw .. inva5_saw   just picked up, glowing
The frame is that of LibreQuake's own weapon boxes (INV_SHOTGUN in gfx.wad, BSD-3-Clause), so that the box fits its neighbours.
"""
import struct
import sys

import numpy as np

from quakelib import DATA, OUT, palette, quantise

ART = """
........................
........................
........................
........................
........................
....##..................
...###..##..#.#.#.#.#...
....##..##.##########...
....##.##############...
....##.###.##########...
...####.##..#.#.#.#.#...
........................
........................
........................
........................
........................
""".split()


def frame():
    d = (DATA / "gfx.wad").read_bytes()
    n, at = struct.unpack_from("<ii", d, 4)
    for i in range(n):
        off, _, _, _, _, _, name = struct.unpack_from("<iiibbh16s", d, at + 32 * i)
        if name.split(b"\0")[0].upper() == b"INV_SHOTGUN":
            w, h = struct.unpack_from("<ii", d, off)
            pic = np.frombuffer(d, np.uint8, w * h, off + 8).reshape(h, w).copy()
            pic[5:12, 3:21] = 112                       # empty the box
            return pic
    raise SystemExit("INV_SHOTGUN is not in gfx.wad")


def main():
    pal = palette()
    base = pal[frame()]
    art = np.array([[c == "#" for c in row] for row in ART])
    y, x = np.mgrid[0:16, 0:24]
    halo = np.clip(1.25 - np.hypot((x - 11.5) / 12.5, (y - 7.5) / 6.5), 0, 1)[..., None]
    sheet = []
    for name, lit, glow in (("inv", 0.42, 0), ("inv2", 1, 0), ("inva1", 1, 0.35), ("inva2", 1, 0.6), ("inva3", 1, 0.85), ("inva4", 1, 0.5), ("inva5", 1, 0.15)):
        pic = base * (1 - halo * glow) + np.array([150, 30, 8]) * halo * glow
        body = np.where(x[..., None] < 11, [214, 60, 30], [236, 214, 180])      # red engine, bright bar
        body = np.where((x[..., None] < 7), [226, 84, 34], body)
        shade = np.where(np.roll(art, 1, 0), 1.0, 1.12)[..., None]
        pic = np.where(art[..., None], np.clip(body * shade * lit, 0, 255), pic)
        idx = quantise(pic, np.r_[0:128, 160:192, 224:240] if lit == 1 else np.r_[0:128, 160:192], dither=0)
        idx = np.where(art | (halo[..., 0] * glow > 0.02), idx, frame())
        path = OUT / "gfx" / (name + "_saw.lmp")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(struct.pack("<ii", 24, 16) + idx.astype(np.uint8).tobytes())
        sheet.append(idx)
    if "--check" in sys.argv:
        from PIL import Image
        Image.fromarray(pal.astype(np.uint8)[np.hstack(sheet)]).resize((24 * 7 * 7, 16 * 7), 0).save(sys.argv[sys.argv.index("--check") + 1])


if __name__ == "__main__":
    main()
