"""The letters of the ULTRAQOOKED trailer, drawn from bars with cut corners like plates out of a saw. No font is needed for them.

`mask` draws a line of them at any width and weight: wide and heavy for the big words, narrow for the counter. The logo sets ULTRA over the
QOOKED of the first trailer (tools/film/letters.py). Small print is Cantarell (SIL Open Font License 1.1).
"""
import math, pathlib, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
LEVEL = 0.84                                        # level bars are thinner than upright ones, or the letters look clogged
FINE = 4                                            # letters are drawn so many times larger and then made small


def stroke(points, thick, closed=False):
    """A bar of even thickness along the points, with sharp bends: one polygon, or an outer and an inner one."""
    p = [points[0]]
    for q in points[1:]:
        if math.dist(q, p[-1]) > 1e-6:
            p.append(q)
    p = np.array(p, float)
    n = len(p)
    d = [p[(i + 1) % n] - p[i] for i in range(n if closed else n - 1)]
    side = [np.array([v[1], -v[0]]) / math.hypot(*v) for v in d]
    left, right = [], []
    for i in range(n):
        a, b = (side[i - 1], side[i]) if closed else (side[max(i - 1, 0)], side[min(i, n - 2)])
        m = (a + b) * (thick / 2 / max(1 + float(a @ b), 0.25))
        left.append(tuple(p[i] + m))
        right.append(tuple(p[i] - m))
    if not closed:
        return left + right[::-1], None
    area = lambda q: abs(sum(q[i - 1][0] * q[i][1] - q[i][0] * q[i - 1][1] for i in range(len(q))))
    return (left, right) if area(left) > area(right) else (right, left)


def arc(cx, cy, rx, ry, a, b, n=24):
    return [(cx + rx * math.cos(math.radians(a + (b - a) * i / n)), cy + ry * math.sin(math.radians(a + (b - a) * i / n))) for i in range(n + 1)]


def shapes(ch, w, t, c):
    """What one letter is made of, 100 high: ("bar", points, closed[, thickness]) and ("flat", points), and its width. Level bars are thinner."""
    h, v = t / 2, t * LEVEL                          # half an upright bar; a level bar
    l, r, o, u, m = h, w - h, v / 2, 100 - v / 2, 50
    box = lambda x0, y0, x1, y1: ("flat", [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
    ring = [(l + c, o), (r - c, o), (r, o + c), (r, u - c), (r - c, u), (l + c, u), (l, u - c), (l, o + c)]
    e = min(c, h * 0.86) if m - o - v < 2 * c else c  # corners where the room inside is small
    k = t * 1.16                                     # width of a slanted bar, measured level
    slope = lambda x0, y0, x1, y1, k=k: ("flat", [(x0, y0), (x0 + k, y0), (x1 + k, y1), (x1, y1)])
    loop = lambda y0, y1: ("bar", [(l + e, y0), (r - e, y0), (r, y0 + e), (r, y1 - e), (r - e, y1), (l + e, y1), (l, y1 - e), (l, y0 + e)], True)
    bowl = ("bar", [(l, o), (r - e, o), (r, o + e), (r, 64 - v / 2 - e), (r - e, 64 - v / 2), (l, 64 - v / 2)], True)
    six = [loop(44, u), ("bar", [(l, 60), (l, o + e), (l + e, o), (r - e, o), (r, o + e), (r, 29)], False)]
    turned = lambda parts: [(p[0], [(w - x, 100 - y) for x, y in p[1]], *p[2:]) for p in parts]
    small = [(8, 0), (17, 0), (25, 8), (25, 28), (17, 36), (8, 36), (0, 28), (0, 8)]
    g = {
        "A": [("bar", [(l, 100), (l, o + c), (l + c, o), (r - c, o), (r, o + c), (r, 100)], False), box(h, 55, w - h, 55 + v)],
        "B": [("bar", [(l, o), (r - e - 4, o), (r - 4, o + e), (r - 4, m - 7), (r - 9, m), (r, m + 9), (r, u - e), (r - e, u), (l, u)], True), box(h, m - v / 2, w - t, m + v / 2)],
        "C": [("bar", [(r, 36), (r, o + c), (r - c, o), (l + c, o), (l, o + c), (l, u - c), (l + c, u), (r - c, u), (r, u - c), (r, 64)], False)],
        "D": [("bar", [(l, o), (r - c * 1.35, o), (r, o + c * 1.35), (r, u - c * 1.35), (r - c * 1.35, u), (l, u)], True)],
        "E": [box(0, 0, t, 100), box(0, 0, w * 0.94, v), box(0, m - v / 2, w * 0.86, m + v / 2), box(0, 100 - v, w * 0.94, 100)],
        "F": [box(0, 0, t, 100), box(0, 0, w * 0.94, v), box(0, 45, w * 0.84, 45 + v)],
        "G": [("bar", [(r, 33), (r, o + c), (r - c, o), (l + c, o), (l, o + c), (l, u - c), (l + c, u), (r - c, u), (r, u - c), (r, 50 + v / 2)], False), box(w * 0.54, 50, w, 50 + v)],
        "H": [box(0, 0, t, 100), box(w - t, 0, w, 100), box(0, m - v / 2, w, m + v / 2)],
        "I": [box(0, 0, t, 100)],
        "J": [("bar", [(r, 0), (r, u - c), (r - c, u), (l + c, u), (l, u - c), (l, 62)], False)],
        "K": [box(0, 0, t, 100), ("flat", [(t - 1, 58), (w - k * 1.12, 0), (w, 0), (t - 1, 58 + t * 1.12)]), ("flat", [(t + 10, 47), (t + 10 + k * 0.62, 30), (w + 3, 100), (w + 3 - k * 1.14, 100)])],
        "L": [box(0, 0, t, 100), box(0, 100 - v, w * 0.92, 100)],
        "M": [box(0, 0, t, 100), box(w - t, 0, w, 100), ("flat", [(0, 0), (k, 0), (w / 2, 46), (w - k, 0), (w, 0), (w / 2 + k * 0.42, 82), (w / 2 - k * 0.42, 82)])],
        "N": [box(0, 0, t, 100), box(w - t, 0, w, 100), slope(0, 0, w - k * 1.12, 100, k * 1.12)],
        "O": [("bar", ring, True)],
        "P": [bowl, box(0, 0, t, 100)],
        "Q": [("bar", ring, True), slope(w * 0.46, 58, w * 0.72, 106)],
        "R": [bowl, box(0, 0, t, 100), slope(w * 0.40, 56, w - k * 0.98, 100)],
        "S": [("bar", [(r, 31), (r, o + e), (r - e, o), (l + e, o), (l, o + e), (l, m - e), (l + e, m), (r - e, m), (r, m + e), (r, u - e), (r - e, u), (l + e, u), (l, u - e), (l, 69)], False)],
        "T": [box(0, 0, w, v), box(w / 2 - h, 0, w / 2 + h, 100)],
        "U": [("bar", [(l, 0), (l, u - c), (l + c, u), (r - c, u), (r, u - c), (r, 0)], False)],
        "V": [("flat", [(0, 0), (k, 0), (w / 2, 66), (w - k, 0), (w, 0), (w / 2 + k * 0.55, 100), (w / 2 - k * 0.55, 100)])],
        "W": [("flat", [(0, 0), (k, 0), (w * 0.27 + k * 0.2, 62), (w * 0.5 - k * 0.42, 12), (w * 0.5 + k * 0.42, 12), (w * 0.73 - k * 0.2, 62), (w - k, 0), (w, 0), (w * 0.73 + k * 0.5, 100),
                        (w * 0.73 - k * 0.45, 100), (w * 0.5, 54), (w * 0.27 + k * 0.45, 100), (w * 0.27 - k * 0.5, 100)])],
        "X": [slope(0, 0, w - k * 1.1, 100, k * 1.1), slope(w - k * 1.1, 0, 0, 100, k * 1.1)],
        "Y": [("flat", [(0, 0), (k * 1.1, 0), (w / 2, 36), (w - k * 1.1, 0), (w, 0), (w / 2 + h, 62), (w / 2 - h, 62)]), box(w / 2 - h, 48, w / 2 + h, 100)],
        "Z": [box(0, 0, w, v), box(0, 100 - v, w, 100), slope(w - k * 1.25, v - 1, 0, 101 - v, k * 1.25)],
        "0": [("bar", ring, True)],
        "1": [box(w * 0.30, 0, w * 0.30 + t, 100), ("flat", [(w * 0.30 + 1, 0), (w * 0.30 + 1, v * 1.3), (0, v * 1.3 + 12), (0, 19)])],
        "2": [("bar", [(l, 32), (l, o + e), (l + e, o), (r - e, o), (r, o + e), (r, 38)], False), slope(w - t * 1.25, 37.5, 0, 101 - v, t * 1.25), box(0, 100 - v, w, 100)],
        "3": [("bar", [(l, 28), (l, o + e), (l + e, o), (r - e, o), (r, o + e), (r, m - 7), (r - 6, m), (r, m + 7), (r, u - e), (r - e, u), (l + e, u), (l, u - e), (l, 72)], False),
              box(w * 0.36, m - v / 2, w - t, m + v / 2)],
        "4": [("bar", [(l, 0), (l, 66), (w, 66)], False), box(w - t * 1.35, 0, w - t * 0.35, 100)],
        "5": [("bar", [(w * 0.97, o), (l, o), (l, 45), (r - e, 45), (r, 45 + e), (r, u - e), (r - e, u), (l + e, u), (l, u - e), (l, 71)], False)],
        "6": six,
        "7": [box(0, 0, w, v), slope(w - k, v - 1, w * 0.22, 100)],
        "8": [loop(o, m), loop(m, u)],
        "9": turned(six),
        "%": [("bar", [(x + a, y + b) for a, b in small], True, t * 0.55) for x, y in ((8, 7), (w * 1.18 - 33, 57))] + [slope(w * 1.18 - 40, 0, 20, 100, k * 0.62)],
        ".": [box(0, 100 - t * 0.95, t, 100)],
        ",": [("flat", [(t * 0.2, 100 - t), (t * 1.2, 100 - t), (t * 0.7, 100 + t * 0.7), (0, 100 + t * 0.7)])],
        "!": [box(0, 0, t, 64), box(0, 100 - t * 0.9, t, 100)],
        "-": [box(0, m - v / 2, w * 0.6, m + v / 2)],
        ":": [box(0, 22, t, 22 + t), box(0, 100 - t, t, 100)],
        "/": [slope(w * 0.62 - k, 0, 0, 100)],
        " ": [],
    }
    wide = {"I": t, "1": w * 0.30 + t, ".": t, ",": t * 1.2, "!": t, "-": w * 0.6, ":": t, "%": w * 1.18, " ": w * 0.42, "E": w * 0.94, "F": w * 0.94, "L": w * 0.92, "/": w * 0.62,
            "K": w + 3}
    return g.get(ch, g["-"]), wide.get(ch, w)


def mask(text, high, w=100, t=28, c=17, gap=10, slant=0.0, pad=0):
    """A line of letters as a mask, `high` pixels high, cut out with `pad` pixels around it. Also returns the left edge and width of every letter."""
    u = high * FINE / 100
    row, at = [], 0.0
    for ch in text:
        parts, wide = shapes(ch, w * {"M": 1.2, "W": 1.36}.get(ch, 1), t, c)
        row.append((parts, at, wide))
        at += wide + gap
    whole = at - gap
    lean = slant * 100
    p = pad * FINE
    im = Image.new("L", (int(math.ceil((whole + lean) * u)) + 2 * p, int(math.ceil(100 * u)) + 2 * p))
    for parts, x, _ in row:
        letter(im, parts, p + x * u, p, u, t, slant)
    size = (max(1, round(im.width / FINE)), max(1, round(im.height / FINE)))
    out = np.asarray(im.resize(size, Image.BOX), np.float32) / 255
    return out, [((p + x * u) / FINE, wide * u / FINE) for _, x, wide in row]


def letter(im, parts, at, y, u, t, slant):
    """Draws the parts of one letter. A ring has a hole, so it goes over the other bars only where it is iron."""
    place = lambda q: [(at + px * u - slant * (py - 100) * u, y + py * u) for px, py in q]
    d = ImageDraw.Draw(im)
    for p in parts:
        if p[0] == "flat":
            d.polygon(place(p[1]), fill=255)
            continue
        # Bars are laid in a space that is stretched upwards and pressed flat again, so level ones come out thinner.
        outer, inner = ([(x, y * LEVEL) for x, y in q] if q else None for q in stroke([(x, y / LEVEL) for x, y in p[1]], p[3] if len(p) > 3 else t, p[2]))
        if inner is None:
            d.polygon(place(outer), fill=255)
            continue
        ring = Image.new("L", im.size)
        e = ImageDraw.Draw(ring)
        e.polygon(place(outer), fill=255)
        e.polygon(place(inner), fill=0)
        im.paste(255, (0, 0), ring)


MEDIA = []                                          # folders where a font file may lie as well


def cantarell(size, weight=800):
    places = [*MEDIA, "/usr/share/fonts", "/usr/local/share/fonts", pathlib.Path.home() / ".local/share/fonts", pathlib.Path.home() / ".fonts"]
    path = next((str(f) for d in places for f in sorted(pathlib.Path(d).rglob("Cantarell*VF*.[ot]tf")) + sorted(pathlib.Path(d).rglob("Cantarell*.[ot]tf"))), None)
    if not path:
        raise SystemExit("the font Cantarell is missing (Debian: fonts-cantarell)")
    f = ImageFont.truetype(path, size)
    try:
        f.set_variation_by_axes([weight])
    except OSError:
        pass
    return f


def small(text, size, weight=700, track=0.02):
    """A line of small print as a mask."""
    s = 3
    f = cantarell(round(size * s), weight)
    gap = track * size * s
    wide = [f.getlength(ch) for ch in text]
    im = Image.new("L", (int(sum(wide) + gap * len(text)) + 4 * s, int(size * s * 1.4)))
    d, x = ImageDraw.Draw(im), 2.0 * s
    for ch, cw in zip(text, wide):
        d.text((x, size * s * 1.05), ch, font=f, fill=255, anchor="ls")
        x += cw + gap
    return np.asarray(im.resize((im.width // s, im.height // s), Image.LANCZOS), np.float32) / 255


if __name__ == "__main__":
    rows = [mask(t, 90, slant=0.18, pad=8)[0] for t in ("ABCDEFGHIJKLM", "NOPQRSTUVWXYZ", "0123456789%.,!-:/", "150% SPEED HOLD JUMP.", "NO STAIRS. WELL DONE.")]
    rows += [mask("0123456789", 90, w=50, t=14, c=9, gap=9, pad=8)[0]]
    wide = max(r.shape[1] for r in rows)
    out = np.vstack([np.pad(r, ((0, 0), (0, wide - r.shape[1]))) for r in rows])
    Image.fromarray((out * 255).astype(np.uint8)).save(sys.argv[1])
