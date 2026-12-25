#!/usr/bin/env python3
"""Draw the pictures that Qooked adds to the menus, in the letters of LibreQuake's own:

    gfx/ttl_main.lmp        the title of the main menu, QOOKED
    gfx/sp_ultraqooked.lmp  the line ULTRAQOOKED of the single player menu

    python3 tools/assets/make_title.py data assets/qooked

LibreQuake's titles are rows of letters, 14 pixels apart, in a frame 8 pixels wide. Q, K and E come from its main title, O and D from
"LOAD". The first five letters of the main title are orange and the last five blue; both words have an E, so comparing the two tells
which blue stands for which orange. All of it is then dyed blood red.

The line of the menu has its letters from the menus, where they stand on nothing. Eleven of them do not fit between the brackets of the
cursor, so each gives up two columns in the middle of its strokes. It is red as well, with a bright edge to be read from afar.
"""
import struct
import sys

CELL, EDGE = 14, 8
WORD = [("ttl_main", 5), ("p_load", 1), ("p_load", 1), ("ttl_main", 8), ("ttl_main", 9), ("p_load", 3)]
GLOW = 224
REDS = [247, 248, 249, 250, 251, 236]  # from dark to light, the last for the edge that catches the light

LINE = "ULTRAQOOKED"
HIGH, TOP = 20, 2  # of a line in the menu, and what is free above its letters
EMPTY = 255
EDGED = [249, 250, 236, 239]
# Where a letter of 12 x 16 pixels lies: picture, x, y, and the columns that it can do without.
LETTERS = {
    "U": ("mainmenu", 88, 62, (4, 7)),
    "L": ("mainmenu", 116, 62, (4, 5)),
    "T": ("mainmenu", 102, 82, (1, 10)),
    "R": ("mp_menu", 65, 22, (4, 5)),
    "A": ("mainmenu", 60, 62, (4, 7)),
    "Q": ("mainmenu", 60, 82, (4,)),
    "O": ("sp_menu", 75, 23, (4, 7)),
    "K": ("ttl_main", 121, 6, (4, 5)),
    "E": ("sp_menu", 103, 44, (4, 5)),
    "D": ("sp_menu", 103, 23, (4, 5)),
}


def read(path):
    data = open(path, "rb").read()
    w, h = struct.unpack("<ii", data[:8])
    return w, h, data[8:8 + w * h]


def write(path, rows):
    wide, high = len(rows[0]), len(rows)
    assert all(len(r) == wide for r in rows)
    with open(path, "wb") as f:
        f.write(struct.pack("<ii", wide, high) + b"".join(rows))
    print(f"{path}: {wide} x {high}")


def cut(pic, x, wide):
    w, h, px = pic
    return [bytes(px[y * w + x:y * w + x + wide]) for y in range(h)]


def title(pics, letter, dye):
    rows = cut(pics["p_load"], 0, EDGE)
    for name, i in WORD:
        for y, r in enumerate(letter(name, i)):
            rows[y] += bytes(dye.get(c, c) for c in r)
    for y, r in enumerate(cut(pics["p_load"], pics["p_load"][0] - EDGE, EDGE)):
        rows[y] += r
    return rows


def line(pics, dye):
    rows = [b""] * HIGH
    for c in LINE:
        name, x, y, spare = LETTERS[c]
        there = cut(pics[name], x, 12)[y:y + 16]
        for i in range(HIGH):
            r = there[i - TOP] if TOP <= i < TOP + 16 else bytes([EMPTY] * 12)
            r = bytes(dye.get(v, EMPTY) for k, v in enumerate(r) if k not in spare)
            rows[i] += r.ljust(12, bytes([EMPTY]))
    return [r[:-2] for r in rows]


def main(data, out):
    palette = open(f"{data}/gfx/palette.lmp", "rb").read()
    light = lambda c: 2 * palette[c * 3] + 5 * palette[c * 3 + 1] + palette[c * 3 + 2]
    pics = {n: read(f"{data}/gfx/{n}.lmp") for n in ("ttl_main", "p_load", "mainmenu", "sp_menu", "mp_menu")}
    letter = lambda name, i: cut(pics[name], EDGE + i * CELL, CELL)

    # The orange and the blue E, pixel by pixel. Only letters use the colours that glow, the last 32; the rest is the board behind them.
    to_orange = {}
    for a, b in zip(letter("ttl_main", 4), letter("ttl_main", 9)):
        for orange, blue in zip(a, b):
            if orange >= GLOW and blue >= GLOW:
                to_orange[blue] = to_orange[orange] = orange
    inks = sorted(set(to_orange.values()), key=light)

    def dye(reds):
        red = dict(zip(inks, reds))
        return {c: red[orange] for c, orange in to_orange.items()}

    write(f"{out}/gfx/ttl_main.lmp", title(pics, letter, dye(REDS[-len(inks):])))
    write(f"{out}/gfx/sp_ultraqooked.lmp", line(pics, dye(EDGED)))


if __name__ == "__main__":
    main(*sys.argv[1:3])
