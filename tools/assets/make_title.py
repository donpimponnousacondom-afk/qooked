#!/usr/bin/env python3
"""Draw the title of the main menu, gfx/ttl_main.lmp: QOOKED, set in the letters of LibreQuake's own title pictures.

    python3 tools/assets/make_title.py data assets/qooked

LibreQuake's titles are rows of letters, 14 pixels apart, in a frame 8 pixels wide. Q, K and E come from its main title, O and D from
"LOAD". The first five letters of the main title are orange and the last five blue; both words have an E, so comparing the two tells
which blue stands for which orange. All of it is then dyed blood red.
"""
import struct
import sys

CELL, EDGE = 14, 8
WORD = [("ttl_main", 5), ("p_load", 1), ("p_load", 1), ("ttl_main", 8), ("ttl_main", 9), ("p_load", 3)]
GLOW = 224
REDS = [247, 248, 249, 250, 251, 236]  # from dark to light, the last for the edge that catches the light


def read(path):
    data = open(path, "rb").read()
    w, h = struct.unpack("<ii", data[:8])
    return w, h, data[8:8 + w * h]


def cut(pic, x, wide):
    w, h, px = pic
    return [bytes(px[y * w + x:y * w + x + wide]) for y in range(h)]


def main(data, out):
    palette = open(f"{data}/gfx/palette.lmp", "rb").read()
    light = lambda c: 2 * palette[c * 3] + 5 * palette[c * 3 + 1] + palette[c * 3 + 2]
    pics = {n: read(f"{data}/gfx/{n}.lmp") for n in ("ttl_main", "p_load")}
    letter = lambda name, i: cut(pics[name], EDGE + i * CELL, CELL)

    # The orange and the blue E, pixel by pixel. Only letters use the colours that glow, the last 32; the rest is the board behind them.
    to_orange = {}
    for a, b in zip(letter("ttl_main", 4), letter("ttl_main", 9)):
        for orange, blue in zip(a, b):
            if orange >= GLOW and blue >= GLOW:
                to_orange[blue] = orange
    inks = sorted(set(to_orange.values()), key=light)
    dye = dict(zip(inks, REDS[-len(inks):]))

    wide, high = 2 * EDGE + CELL * len(WORD), pics["p_load"][1]
    rows = cut(pics["p_load"], 0, EDGE)
    for name, i in WORD:
        for y, r in enumerate(letter(name, i)):
            rows[y] += bytes(dye.get(to_orange.get(c, c), c) for c in r)
    for y, r in enumerate(cut(pics["p_load"], pics["p_load"][0] - EDGE, EDGE)):
        rows[y] += r
    assert all(len(r) == wide for r in rows)
    with open(f"{out}/gfx/ttl_main.lmp", "wb") as f:
        f.write(struct.pack("<ii", wide, high) + b"".join(rows))
    print(f"{out}/gfx/ttl_main.lmp: {wide} x {high}, inks {inks} -> {[dye[c] for c in inks]}")


if __name__ == "__main__":
    main(*sys.argv[1:3])
