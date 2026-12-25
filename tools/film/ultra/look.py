"""What is done to the pictures of the ULTRAQOOKED trailer after they are filmed: push, shake, whip, split colours, flash, letters, logo, counter.

Everything is planned for the whole film when the program starts, so any picture can be made by itself and many processes work at the same
time. Sizes are in pixels of a film 1080 high; `u` brings them to the size that is made.
"""
import math
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter
from scipy.ndimage import gaussian_filter, zoom
import glyphs

HOT = np.float32([255, 250, 236])
WARM = np.float32([255, 206, 128])
RED = np.float32([255, 44, 22])
DEEP = np.float32([186, 8, 8])
EMBER = np.float32([255, 84, 14])


def smooth(a, b, x):
    x = np.clip((x - a) / (b - a), 0, 1)
    return x * x * (3 - 2 * x)


def noise(h, w, cells, seed, stretch=1.0):
    """Soft noise from 0 to 1."""
    rng = np.random.default_rng(seed)
    gy, gx = max(2, round(cells * h / w * stretch)) + 3, cells + 3
    g = rng.random((gy, gx)).astype(np.float32)
    big = zoom(g, (h / (gy - 2.0) + 0.05, w / (gx - 2.0) + 0.05), order=3)[:h, :w]
    return np.clip(big, 0, 1)


def picture(a):
    return Image.fromarray(np.clip(a + 0.5, 0, 255).astype(np.uint8))


def dust(shape, seed):
    """Grain that keeps soft glows from showing steps."""
    return np.random.default_rng(seed).random(shape, dtype=np.float32) - 0.5


class Sprite:
    """Something that is laid over the picture: a colour with its own opacity, and light that is added around it."""

    def __init__(self, colour, alpha, glow=None):
        self.im = picture(colour)
        self.a = picture(alpha * 255)
        self.glow = picture(glow) if glow is not None else None
        self.w, self.h = self.im.size


def over(pic, s, cx, cy, scale=1.0, sy=None, alpha=1.0, light=1.0):
    """Lays the sprite with its middle at cx, cy."""
    sy = scale if sy is None else sy
    w, h = max(2, round(s.w * scale)), max(2, round(s.h * sy))
    x0, y0 = round(cx - w / 2), round(cy - h / 2)
    box = (max(0, x0), max(0, y0), min(pic.width, x0 + w), min(pic.height, y0 + h))
    if box[0] >= box[2] or box[1] >= box[3] or alpha <= 0:
        return
    part = (box[0] - x0, box[1] - y0, box[2] - x0, box[3] - y0)
    if (w, h) == (s.w, s.h):
        fit = lambda im: im.crop(part) if part != (0, 0, w, h) else im
    else:
        src = (part[0] / w * s.w, part[1] / h * s.h, part[2] / w * s.w, part[3] / h * s.h)
        fit = lambda im: im.resize((part[2] - part[0], part[3] - part[1]), Image.BILINEAR, box=src)
    a = fit(s.a)
    if alpha < 1:
        a = a.point([round(i * alpha) for i in range(256)])
    under = pic.crop(box)
    under.paste(fit(s.im), (0, 0), a)
    if s.glow is not None and light > 0:
        g = fit(s.glow)
        if light != 1:
            g = g.point([min(255, round(i * light)) for i in range(256)] * 3)
        under = ImageChops.screen(under, g)
    pic.paste(under, box[:2])


# --- Words ---------------------------------------------------------------------------------------------------------------------


def worn(m, u, seed, much=1.0):
    """Scratches and chips, as on a plate that has been used."""
    h, w = m.shape
    rng = np.random.default_rng(seed)
    n = gaussian_filter(rng.standard_normal((h, w)).astype(np.float32), (0.8 * u, 26 * u))
    n /= n.std()
    chips = gaussian_filter(rng.standard_normal((h, w)).astype(np.float32), 2.6 * u)
    chips /= chips.std()
    edge = 1 - gaussian_filter(m, 5 * u)
    gone = np.clip((n - 2.35) * 2.2, 0, 1) * 0.85 + np.clip((chips + edge * 2.2 - 3.35) * 2.5, 0, 1)
    return m * (1 - np.clip(gone * much, 0, 1))


def word(text, size, u, slant=0.18, red=(), weight=28, wide=100, gap=10, seed=5):
    """A big word: white-hot, or red between two *stars*, with a hard shadow and a glow. Returns a sprite."""
    plain, reds, on = "", [], False
    for ch in text:
        if ch == "*":
            on = not on
            continue
        plain += ch
        reds.append(on)
    pad = round(size * u * 0.62)
    m, places = glyphs.mask(plain, size * u, w=wide, t=weight, c=17 if weight > 20 else 12, gap=gap, slant=slant, pad=pad)
    h, w = m.shape
    lean = slant * size * u
    y = np.arange(h, dtype=np.float32)[:, None]
    x = np.arange(w, dtype=np.float32)[None]
    middle = x + slant * (y - pad - size * u)       # upright again
    hot = np.zeros((h, w), np.float32)
    for (left, broad), r in zip(places, reds):
        if r:
            hot[(middle >= left - gap * size * u / 200) & (middle < left + broad + gap * size * u / 200)] = 1
    down = np.clip((y - pad) / (size * u), 0, 1)[..., None]
    white = HOT * (1 - down ** 2.2) + WARM * down ** 2.2
    blood = RED * (1 - down * 0.8) + DEEP * down * 0.8
    face = white * (1 - hot[..., None]) + blood * hot[..., None]
    m2 = worn(m, u, seed)
    # Light from above: a thin bright edge on top, a dark one below.
    e = gaussian_filter(m, 1.2 * u)
    gy = np.gradient(e, axis=0) * u
    face = face + np.clip(gy * 3, 0, 1)[..., None] * 60 - np.clip(-gy * 3, 0, 1)[..., None] * 70
    hard = np.roll(np.roll(m, round(size * u * 0.055), 0), round(size * u * 0.045), 1)
    soft = gaussian_filter(m, size * u * 0.13)
    back = np.clip(np.maximum(hard * 0.92, soft * 0.95), 0, 1)
    alpha = m2 + (1 - m2) * back
    colour = face * (m2 / np.maximum(alpha, 1e-3))[..., None] + np.float32([8, 3, 3]) * (1 - m2 / np.maximum(alpha, 1e-3))[..., None]
    near, far = gaussian_filter(m, size * u * 0.10), gaussian_filter(m, size * u * 0.30)
    tint = EMBER * (1 - hot[..., None] * 0.0)
    glow = tint * ((near * 0.16 + far * 0.34) * (1 - m * 0.8))[..., None]
    # The glow ends before the edge of the sprite does.
    rim = np.minimum(np.minimum(x, w - 1 - x) / (pad * 0.6), np.minimum(y, h - 1 - y) / (pad * 0.6))
    rim = np.clip(rim, 0, 1)
    s = Sprite(colour, alpha * rim, glow * (rim ** 1.5)[..., None] + dust((h, w, 1), 3))
    s.slant, s.lean = slant, lean
    return s


SLAM = ((1.9, 0.6), (1.24, 1.0), (0.96, 1.0), (1.015, 1.0))                         # size and opacity of the first pictures


class Word:
    """Slams in within four pictures, shakes once, and is torn apart by the cut that ends it."""

    def __init__(self, d, film, u):
        self.a, self.b, self.u, self.d = film.at(d["at"]), film.at(d["to"]), u, d
        self.s = word(d["text"], d.get("size", 150), u, slant=d.get("slant", 0.18), weight=d.get("weight", 28), wide=d.get("wide", 100), gap=d.get("gap", 10), seed=len(d["text"]))
        self.x, self.y = film.w * d.get("x", 0.5), film.h * d.get("y", 0.79)
        limit = film.w * 0.94
        broad = self.s.w - 1.24 * d.get("size", 150) * u
        if broad > limit:
            raise SystemExit(f"\"{d['text']}\" is too wide by {broad / limit - 1:.0%}: make its size smaller")
        self.tear = d.get("tear", 4)
        rng = np.random.default_rng(len(d["text"]) * 7 + self.a)
        cuts = np.sort(rng.uniform(0.24, 0.76, 5))
        self.strips = list(zip([0.0, *cuts], [*cuts, 1.0]))
        self.ways = np.where(np.arange(6) % 2 == 0, 1, -1) * rng.uniform(0.6, 1.4, 6)

    def draw(self, pic, k, light):
        t, left = k - self.a, self.b - k
        s = self.s
        if t < len(SLAM):
            grow, alpha = SLAM[t]
            over(pic, s, self.x, self.y, grow, alpha=alpha, light=1.8)
            return
        fall = math.exp(-(t - 3) / 4.0)
        dx, dy = 13 * self.u * fall * math.sin(t * 2.1), 9 * self.u * fall * math.cos(t * 2.7)
        grow = 1 + 0.018 * (t - 4) / 60
        heat = 1 + 1.2 * math.exp(-(t - 4) / 7)
        if left > self.tear or self.tear == 0:
            over(pic, s, self.x + dx, self.y + dy, grow, light=heat)
            return
        # Torn into strips that leave to both sides, faster and faster.
        go = ((self.tear - left + 1) / self.tear) ** 2.2
        for (y0, y1), way in zip(self.strips, self.ways):
            a, b = round(y0 * s.h), round(y1 * s.h)
            part = Sprite.__new__(Sprite)
            part.im, part.a = s.im.crop((0, a, s.w, b)), s.a.crop((0, a, s.w, b))
            part.glow = s.glow.crop((0, a, s.w, b))
            part.w, part.h = s.w, b - a
            over(pic, part, self.x + way * go * 420 * self.u, self.y + ((a + b) / 2 - s.h / 2) * grow, grow * (1 + go * 0.5), sy=grow, light=heat)


class Line:
    """A small line, plain and quiet."""

    def __init__(self, d, film, u):
        self.a, self.b, self.d, self.u = film.at(d["at"]), film.at(d["to"]), d, u
        size = d.get("size", 40) * u
        if d.get("print"):
            m = glyphs.small(d["text"], size, d.get("weight", 700), d.get("track", 0.02))
        else:
            m, _ = glyphs.mask(d["text"], size, w=d.get("wide", 74), t=d.get("weight", 15), c=11, gap=d.get("gap", 26), slant=d.get("slant", 0.0))
        pad = round(size * 0.8)
        m = np.pad(m, pad)
        soft = np.clip(gaussian_filter(m, size * 0.24) * 1.3, 0, 1) * d.get("shade", 0.75)
        alpha = m + (1 - m) * soft
        tone = np.float32(d.get("colour", [236, 232, 224]))
        self.s = Sprite(np.broadcast_to(tone, (*m.shape, 3)) * (m / np.maximum(alpha, 1e-3))[..., None], alpha)
        if self.s.w - 2 * pad > film.w * 0.96:
            raise SystemExit(f"\"{d['text']}\" is too wide: make its size smaller")
        x = d.get("x", 0.5)
        self.x = film.w * x if d.get("side", "middle") == "middle" else film.w * x + self.s.w / 2 - pad
        self.y = film.h * d["y"]

    def draw(self, pic, k, light):
        t, left = k - self.a, self.b - k
        way = max(1, self.d.get("in", 10))
        a = min(1.0, (t + 1) / way, left / max(1, self.d.get("out", 1)))
        over(pic, self.s, self.x + (1 - min(1, (t + 1) / way)) ** 3 * 40 * self.u, self.y, alpha=a * self.d.get("bright", 1.0))


# --- The logo ------------------------------------------------------------------------------------------------------------------


def fire(x):
    """The colours of heat, for 0 to 1: black, deep red, orange, yellow, white."""
    r = np.clip(x * 2.6, 0, 1)
    g = np.clip(x * 1.9 - 0.52, 0, 1) ** 1.15
    b = np.clip(x * 2.6 - 1.62, 0, 1) ** 1.4
    return np.stack([r, g, b], -1) * 255


class Logo:
    """ULTRA over QOOKED, leaning into the speed. A chain cuts through it, the edges of the cut burn, and flames stand on it."""

    LEAN = 0.16

    def __init__(self, d, film, u):
        import letters as old
        self.a, self.b, self.u, self.d = film.at(d["at"]), film.at(d["to"]), u, d
        self.x, self.y = film.w * d.get("x", 0.5), film.h * d.get("y", 0.42)
        high = d.get("size", 230) * u                # height of QOOKED
        k = high / 100
        whole = 637 * k
        pad = round(high * 0.62)
        up = 70 * k                                  # room of ULTRA over it
        w, h = round(whole) + 2 * pad + round(high * 0.4), round(high + up) + 2 * pad
        base = old.name(high, w, h, (pad + up + high / 2) / h)
        # ULTRA from the same bars, as wide as the name below it.
        n = 5
        gap = 15.0
        t = 22.0
        broad = (637 - 4 * gap + 20) / n
        top = self.ultra(broad, 58, t, gap, k, w, h, pad)
        m = np.maximum(base, top)
        m = np.asarray(Image.fromarray((m * 255).astype(np.uint8)).transform((w, h), Image.AFFINE, (1, self.LEAN, -self.LEAN * h * 0.56, 0, 1, 0), Image.BICUBIC), np.float32) / 255
        self.m, self.w, self.h, self.k, self.pad = m, w, h, k, pad
        yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
        # The cut: from the lower left up to the right, through QOOKED.
        self.slope = -0.085
        cy = pad + up + high * 0.52
        self.line = lambda x: cy + (x - w / 2) * self.slope
        far = (yy - self.line(xx)) / math.hypot(1, self.slope)   # distance to the cut, positive below it
        self.far = far
        half = 6.6 * k
        self.half = half
        rough = (noise(h, w, 150, 4) - 0.5) * 2.4 * k
        self.upper = m * np.clip(-(far + half + rough) / (0.8 * u) + 0.5, 0, 1)
        self.lower = m * np.clip((far - half + rough) / (0.8 * u) + 0.5, 0, 1)
        self.whole = m
        # Speed: thin slits in the left half of ULTRA and of the round letters.
        self.near = np.exp(-np.maximum(np.abs(far) - half, 0) / (6.5 * k))
        e = gaussian_filter(m, 1.5 * u)
        gy, gx = np.gradient(e)
        self.rim = np.clip((gy * 0.9 + gx * 0.35) * 3.2 * u, 0, 1) * m
        self.under = np.clip((-gy * 0.9 - gx * 0.35) * 3.2 * u, 0, 1) * m
        self.down = np.clip((yy - pad) / (up + high), 0, 1)
        under = np.roll(m, round(7 * k), 0)
        self.crest = np.clip(gaussian_filter(m * (1 - under), 2.6 * k) * 1.7, 0, 1) * m
        self.n1, self.n2 = noise(h * 2, w, 26, 11), noise(h * 2, w, 60, 12)
        self.glow = gaussian_filter(m, 9 * k)
        self.halo = gaussian_filter(m, 26 * k)
        q = 2                                         # flames are made at half the size
        self.q = q
        small = np.asarray(Image.fromarray((m * 255).astype(np.uint8)).resize((w // q, h // q), Image.BOX), np.float32) / 255
        rise = small.copy()
        reach = round(34 * k / q)
        for i in range(1, reach):
            rise[:-i] = np.maximum(rise[:-i], small[i:] * (1 - i / reach) ** 1.1)
        self.rise = gaussian_filter(rise, 1.6 * k / q)
        self.small = small
        self.t1, self.t2, self.t3 = noise(h // q * 3, w // q, 34, 21, 0.8), noise(h // q * 3, w // q, 74, 22, 0.8), noise(h // q * 3, w // q, 15, 23, 0.7)
        rim = np.minimum(np.minimum(xx, w - 1 - xx), np.minimum(yy, h - 1 - yy)) / (pad * 0.5)
        self.edge = np.clip(rim, 0, 1) ** 1.3
        self.sparks = np.random.default_rng(9)
        s = self.sparks
        self.sp = dict(born=s.uniform(0, 1, 420), side=s.uniform(-1, 1, 420), vx=s.normal(-5.5, 5.0, 420), vy=s.normal(-6.5, 5.5, 420), life=s.uniform(9, 30, 420), hot=s.uniform(0.6, 1, 420))

    def ultra(self, broad, high, t, gap, k, w, h, pad):
        f = glyphs.FINE
        im = Image.new("L", (w * f, h * f))
        g = Image.new("L", im.size)
        ox = w / 2 - 637 * k / 2
        x = 0.0
        hh = t / 2
        L, R, T, B = hh, broad - hh, hh, high - hh
        r = 26.0
        bend = glyphs.arc
        parts = {
            "U": [("bar", [(L, 0), (L, B - r)] + bend(L + r, B - r, r, r, 180, 90, 12) + bend(R - r, B - r, r, r, 90, 0, 12) + [(R, 0)], False)],
            "L": [("flat", [(0, 0), (t, 0), (t, high), (0, high)]), ("flat", [(0, high - t), (broad * 0.96, high - t), (broad * 0.96, high), (0, high)])],
            "T": [("flat", [(0, 0), (broad, 0), (broad, t), (0, t)]), ("flat", [(broad / 2 - hh, 0), (broad / 2 + hh, 0), (broad / 2 + hh, high), (broad / 2 - hh, high)])],
            "R": [("flat", [(0, 0), (t, 0), (t, high), (0, high)]), ("bar", [(hh, T), (R - 13, T)] + bend(R - 13, T + 13, 13, 13, -90, 90, 14) + [(hh, T + 26)], False),
                  ("flat", [(broad * 0.44, 36), (broad * 0.44 + 31, 36), (broad + 2, high), (broad - 29, high)])],
            "A": [("flat", [(broad / 2 - 16, 0), (broad / 2 + 16, 0), (broad + 5, high), (broad - 23, high), (broad / 2, 19), (23, high), (-5, high)]),
                  ("flat", [(broad * 0.27, 38), (broad * 0.73, 38), (broad * 0.80, 52), (broad * 0.20, 52)])],
        }
        save, glyphs.LEVEL = glyphs.LEVEL, 1.0
        # The room after each letter is set by eye: T stands over the foot of L.
        for ch, room in zip("ULTRA", (gap + 5, -9, gap + 1, 3, 0)):
            glyphs.letter(im, parts[ch], (ox + (x + 3) * k) * f, (pad - 2 * k) * f, k * f, t, 0.0)
            x += broad + room
        glyphs.LEVEL = save
        return np.asarray(im.resize((w, h), Image.BOX), np.float32) / 255

    def draw(self, pic, k, light):
        t, left = k - self.a, self.b - k
        u, kk = self.u, self.k
        cutting = np.clip((t - 6) / 13, 0, 1) if not self.d.get("cut_at_once") else 1.0      # how far the chain has come
        heat = math.exp(-max(0, t - 3) / 16)
        card = self.d.get("card", False)
        # The iron: hotter below, alive, white at the blow and close to the cut.
        h, w = self.h, self.w
        y1, y2 = int(t * 1.6 * u) % h, int(t * 3.1 * u) % h
        n = self.n1[y1:y1 + h] * 0.62 + self.n2[y2:y2 + h] * 0.38
        head = self.pad * 0.2 + cutting * (w - self.pad * 0.4)
        x = np.arange(w, dtype=np.float32)[None]
        passed = np.clip((head - x) / (30 * u), 0, 1)
        body = 0.34 + 0.32 * self.down + (n - 0.5) * 0.62 + heat * 0.62 + self.crest * (0.30 + 0.35 * n) + self.near * passed * (0.50 + 0.5 * math.exp(-max(0, t - 19) / 30))
        face = fire(np.clip(body, 0.30, 1.0))
        face = face * (1 - 0.55 * self.under[..., None]) + np.float32([255, 214, 150]) * (self.rim * 0.62)[..., None]
        move = np.clip((t - 8) / 12, 0, 1)
        slide = 7.0 * kk * (1 - (1 - move) ** 3)
        apart = 0.0
        if left <= 6 and self.d.get("tear", True):
            apart = ((7 - left) / 6) ** 2.4 * 900 * u
        whole = self.whole * (1 - passed)
        layers = []
        for half, way in ((self.upper, 1), (self.lower, -1)):
            layers.append((np.clip(whole * (self.far < 0 if way > 0 else self.far >= 0) + half * passed, 0, 1), way))
        grow, alpha = SLAM[t] if t < len(SLAM) else (1 + 0.012 * min(t - 4, 400) / 60, 1.0)
        fall = math.exp(-max(0, t - 4) / 5.0)
        cx, cy = self.x + 16 * u * fall * math.sin(t * 2.2), self.y + 11 * u * fall * math.cos(t * 2.9)
        a = np.zeros((h, w), np.float32)
        colour = np.zeros((h, w, 3), np.float32)
        for m, way in layers:
            s = round(way * slide)
            mm, ff = np.roll(m, s, 1), np.roll(face, s, 1)
            colour = colour * (1 - mm[..., None]) + ff * mm[..., None]
            a = a + (1 - a) * mm
        shade = np.clip(np.maximum(np.roll(np.roll(a, round(5 * kk), 0), round(4 * kk), 1) * 0.9, np.clip(self.halo * 1.5, 0, 1) * 0.72), 0, 1) * self.edge
        alpha_all = a + (1 - a) * shade
        colour = colour / np.maximum(alpha_all, 1e-3)[..., None]
        # Flames: what burns above every edge, torn by noise that rises.
        q = self.q
        hs, ws = h // q, w // q
        r1, r2, r3 = int(t * 4.2 * u) % hs, int(t * 7.5 * u) % hs, int(t * 2.6 * u) % hs
        f = self.t1[r1:r1 + hs] * 0.5 + self.t2[r2:r2 + hs] * 0.3 + self.t3[r3:r3 + hs] * 0.35
        strong = 1.0 if card else 0.72
        fl = np.clip(self.rise * 1.55 - f * 1.32 + 0.12 * heat, 0, 1) * (1 - self.small * 0.85) * strong * min(1, t / 6)
        flames = fire(np.clip(fl * 1.25, 0, 1)) * np.clip(fl * 3, 0, 1)[..., None]
        flames = np.asarray(picture(flames).resize((w, h), Image.BILINEAR), np.float32)
        breathe = 0.85 + 0.3 * float(n[h // 2, w // 2])
        glow = EMBER * ((self.glow * 0.34 + self.halo * 0.42) * (1 - a * 0.85) * (breathe + 1.6 * heat))[..., None]
        add = (flames + glow) * self.edge[..., None] + dust((h, w, 1), k)
        spr = Sprite(colour, alpha_all, add)
        d = ImageDraw.Draw(spr.im)
        self.chain(spr, t, passed, head)
        if apart:
            y0 = round(self.line(w / 2))
            for part, way in ((0, 1), (1, -1)):
                p = Sprite.__new__(Sprite)
                keep = Image.new("L", (w, h))
                ImageDraw.Draw(keep).polygon([(0, self.line(0)), (w, self.line(w)), (w, 0 if part == 0 else h), (0, 0 if part == 0 else h)], fill=255)
                p.im, p.a = spr.im, ImageChops.multiply(spr.a, keep)
                p.glow = ImageChops.multiply(spr.glow, Image.merge("RGB", (keep,) * 3))
                p.w, p.h = w, h
                over(pic, p, cx + way * apart, cy + way * apart * self.slope, grow, light=1)
        else:
            over(pic, spr, cx, cy, grow, alpha=alpha)
        self.fly(pic, t, cx, cy, grow)

    def chain(self, spr, t, passed, head):
        """The links and teeth that run through the cut."""
        w, h, kk = self.w, self.h, self.k
        f = 2
        band = round(26 * kk)
        y0 = int(min(self.line(0), self.line(w)) - band)
        high = int(abs(self.line(0) - self.line(w)) + 2 * band)
        im = Image.new("RGB", (w * f, high * f))
        a = Image.new("L", im.size)
        d, e = ImageDraw.Draw(im), ImageDraw.Draw(a)
        step = 14.0 * kk
        run = (t * 5.2 * self.u) % step
        left, right = self.pad * 0.22, min(head, w - self.pad * 0.22)
        put = lambda pts: [(px * f, (self.line(px) + py - y0) * f) for px, py in pts]
        b = 3.0 * kk
        if right > left:
            # A band of steel with teeth on both sides, like the bar in the Q, and dark rivets in it.
            band_ = put([(left, -b), (right, -b), (right, b), (left, b)])
            d.polygon(band_, fill=(255, 232, 190)); e.polygon(band_, fill=255)
            x = left - 2 * step + run
            while x < right:
                for way, off in ((-1, 0.0), (1, 0.5)):
                    q = x + off * step
                    if left <= q and q + step * 0.8 <= right:
                        tooth = put([(q, way * b * 0.8), (q + step * 0.80, way * b * 0.8), (q + step * 0.20, way * 8.6 * kk), (q + step * 0.02, way * 8.0 * kk)])
                        d.polygon(tooth, fill=(255, 248, 232)); e.polygon(tooth, fill=255)
                q = x + step * 0.42
                if left <= q <= right:
                    (cx, cy), r = put([(q, 0)])[0], 1.15 * kk * f
                    d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(120, 30, 6))
                x += step
            # It fades out at both ends.
            soft = np.clip(np.minimum(np.arange(w * f) / f - left, w - self.pad * 0.22 - np.arange(w * f) / f) / (self.pad * 0.5), 0, 1)
            a = Image.fromarray((np.asarray(a, np.float32) * soft[None]).astype(np.uint8))
        im, a = im.resize((w, high), Image.BOX), a.resize((w, high), Image.BOX)
        spr.im.paste(im, (0, y0), a)
        spr.a.paste(ImageChops.lighter(spr.a.crop((0, y0, w, y0 + high)), a), (0, y0))
        g = np.asarray(a, np.float32) / 255
        g = gaussian_filter(g, 5 * kk)[..., None] * EMBER * 0.9
        spr.glow.paste(ImageChops.screen(spr.glow.crop((0, y0, w, y0 + high)), picture(g)), (0, y0))

    def fly(self, pic, t, cx, cy, grow):
        """Sparks from the place where the chain bites, and a few that rise afterwards."""
        u, s = self.u, self.sp
        start = 6 + s["born"] * 13
        late = s["born"] > 0.72
        if self.d.get("card"):
            start = np.where(late, 20 + (s["born"] - 0.72) / 0.28 * 260, start)
        age = t - start
        on = (age >= 0) & (age < s["life"] * np.where(late, 2.0, 1.0))
        if not on.any():
            return
        lay = Image.new("RGB", pic.size)
        d = ImageDraw.Draw(lay)
        for i in np.nonzero(on)[0]:
            g = age[i]
            x0 = self.pad * 0.2 + np.clip((start[i] - 6) / 13, 0, 1) * (self.w - self.pad * 0.4) if not (late[i] and self.d.get("card")) else self.pad + (s["side"][i] * 0.5 + 0.5) * (self.w - 2 * self.pad)
            y0 = self.line(x0)
            place = lambda q: (cx - self.w * grow / 2 + (x0 + s["vx"][i] * u * 1.6 * q) * grow, cy - self.h * grow / 2 + (y0 + (s["vy"][i] * q * 1.7 + 0.34 * q * q * (0.12 if late[i] else 1)) * u) * grow)
            p, q = place(max(0, g - 1.3)), place(g)
            f = (1 - g / (s["life"][i] * (2.0 if late[i] else 1.0))) * s["hot"][i]
            d.line([p, q], fill=tuple(int(c) for c in fire(np.float32(0.35 + 0.65 * f))), width=max(1, round((1.2 + 2.4 * f) * u)))
        pic.paste(ImageChops.lighter(pic, ImageChops.screen(pic, lay)))


class Fuse:
    """A cut that burns through the dark from the left to the right and arrives with the next beat: for the silent beat before a drop."""

    def __init__(self, d, film, u):
        self.a, self.b, self.u, self.w, self.h = film.at(d["at"]), film.at(d["to"]), u, film.w, film.h
        self.y = film.h * d.get("y", 0.5)
        r = np.random.default_rng(self.a)
        n = 260
        self.sp = dict(born=np.sort(r.uniform(0, 1, n)), vx=r.normal(-9, 6, n), vy=r.normal(-3.5, 6.5, n), life=r.uniform(6, 17, n), hot=r.uniform(0.5, 1, n))
        self.rough = gaussian_filter(r.standard_normal(film.w + 200), 3 * u) * 9 * u

    def line(self, x):
        return self.y + (self.w / 2 - x) * 0.085

    def draw(self, pic, k, light):
        t = (k - self.a + 1) / (self.b - self.a)
        u, w = self.u, self.w
        head = w * (t ** 1.5) * 1.04
        lay = Image.new("RGB", pic.size)
        d = ImageDraw.Draw(lay)
        n = 48
        for i in range(n):
            x0, x1 = head * i / n, head * (i + 1) / n
            f = 0.30 + 0.70 * math.exp(-(head - x1) / (w * 0.16))
            thick = max(1, round((1.5 + 5.5 * f) * u))
            y0, y1 = (self.line(x) + self.rough[int(max(0, x))] * 0.5 for x in (x0, x1))
            d.line([(x0, y0), (x1, y1)], fill=tuple(int(c) for c in fire(np.float32(0.25 + 0.75 * f))), width=thick)
        s = self.sp
        for i in range(len(s["born"])):
            birth = (s["born"][i] ** (1 / 1.5)) * (self.b - self.a)
            age = k - self.a - birth
            if not 0 <= age < s["life"][i]:
                continue
            x0 = w * s["born"][i]
            place = lambda q: (x0 + s["vx"][i] * u * 1.7 * q, self.line(x0) + (s["vy"][i] * 1.7 * q + 0.42 * q * q) * u)
            f = (1 - age / s["life"][i]) * s["hot"][i]
            d.line([place(max(0, age - 1.5)), place(age)], fill=tuple(int(c) for c in fire(np.float32(0.3 + 0.7 * f))), width=max(1, round((1.4 + 2.6 * f) * u)))
        soft = lay.resize((max(8, w // 8), max(8, self.h // 8)), Image.BOX).filter(ImageFilter.GaussianBlur(3.2 * u * 2)).resize(pic.size, Image.BILINEAR)
        soft = soft.point([min(255, round(i * c)) for c in (3.2, 1.5, 0.5) for i in range(256)])
        pic.paste(ImageChops.screen(ImageChops.screen(pic, soft), lay))


# --- The counter ---------------------------------------------------------------------------------------------------------------


class Counter:
    """The speed of the player as in the jump maps of old: narrow digits, a thin bar that is full at 1500."""

    FULL = 1500

    def __init__(self, film, u):
        self.u, self.film = u, film
        self.high = 104 * u
        self.tones = {"white": (244, 244, 240), "orange": (255, 150, 26), "red": (255, 40, 26), "grey": (150, 150, 150)}
        self.digits = {}
        pad = round(14 * u)
        for name, tone in self.tones.items():
            for ch in "0123456789":
                m, _ = glyphs.mask(ch, self.high, w=50, t=14.5, c=9, slant=0.10, pad=pad)
                self.digits[name, ch] = self.sprite(m, tone, 5 * u)
            for text in ("U/S",):
                m, _ = glyphs.mask(text, 26 * u, w=64, t=15, c=10, gap=20, slant=0.10, pad=pad)
                self.digits[name, text] = self.sprite(m, tone, 4 * u)
        self.step = 63 * self.high / 104 / 1.0
        self.values, self.jerk, self.shown = self.plan()

    def sprite(self, m, tone, blur):
        soft = np.clip(gaussian_filter(m, blur) * 1.25, 0, 1) * 0.62
        a = m + (1 - m) * soft
        return Sprite(np.broadcast_to(np.float32(tone), (*m.shape, 3)) * (m / np.maximum(a, 1e-3))[..., None], a)

    def plan(self):
        """The number of every picture, how long ago a new hundred was passed, and whether it is shown at all."""
        n = self.film.n
        v, on, jerk = np.zeros(n), np.zeros(n, bool), np.full(n, 99.0)
        for s in self.film.shots:
            got = s.speeds()
            if got is None or not s.eyes:
                continue
            v[s.first:s.first + s.n], on[s.first:s.first + s.n] = got, True
            best, since = int(got[0] // 100), 99.0
            for i in range(s.n):
                if got[i] // 100 > best:
                    best, since = int(got[i] // 100), 0.0
                jerk[s.first + i] = since
                since += 1
        return v, jerk, on

    def draw(self, pic, k, light):
        if not self.shown[k]:
            return
        u = self.u
        v = self.values[k - k % 3 if self.shown[k - k % 3] else k]      # twenty new numbers a second can be read, sixty cannot
        raw = k < self.film.at("5.1")
        tone = "grey" if raw else "red" if v >= 1000 else "orange" if v >= 700 else "white"
        kick = 0 if raw else math.exp(-self.jerk[k] / 3.2)
        x, y = self.film.w - 96 * u, self.film.h - 150 * u - kick * 11 * u
        grow = 1 + 0.13 * kick
        for i, ch in enumerate(reversed(str(int(v)))):
            over(pic, self.digits[tone, ch], x - (i + 0.5) * self.step * grow, y, grow)
        # The bar.
        wide, thin = round(330 * u), max(2, round(7 * u))
        x1, y1 = round(self.film.w - 96 * u), round(self.film.h - 82 * u)
        x0 = x1 - wide
        d = ImageDraw.Draw(pic, "RGBA")
        d.rectangle((x0 - 2 * u, y1 - 2 * u, x1 + 2 * u, y1 + thin + 2 * u), fill=(0, 0, 0, 120))
        d.rectangle((x0, y1, x1, y1 + thin), fill=(255, 255, 255, 46))
        d.rectangle((x0, y1, x0 + round(wide * min(1, v / self.FULL)), y1 + thin), fill=(*self.tones[tone], 255))
        for mark in (500, 1000):
            xm = x0 + round(wide * mark / self.FULL)
            d.rectangle((xm, y1 - 5 * u, xm + max(1, round(2 * u)), y1 + thin + 5 * u), fill=(255, 255, 255, 130))
        over(pic, self.digits[tone, "U/S"], x0 + 36 * u, y1 - 30 * u)


class Keys:
    """The keys the player holds, small and opposite the counter, as in the jump films of old: W, A S D, the jump key and the mouse button."""

    PLACES = {"w": (1, 0, 1), "a": (0, 1, 1), "s": (1, 1, 1), "d": (2, 1, 1), "j": (0, 2, 2), "f": (2, 2, 1)}
    NAMES = {"w": "W", "a": "A", "s": "S", "d": "D", "j": "JUMP", "f": ""}

    def __init__(self, film, u):
        self.u, self.film = u, film
        self.side, self.gap = 50 * u, 7 * u
        self.rows = [None] * film.n
        for s in film.shots:
            got = film.keys(s) if s.eyes else None
            if got:
                self.rows[s.first:s.first + s.n] = got
        # How warm a key still is: it lights up at once and goes out within a few pictures, so that a short tap can be seen.
        self.heat = np.zeros((film.n, 6), np.float32)
        for k in range(film.n):
            row = self.rows[k]
            if row:
                now = np.float32([c != "-" for c in row])
                before = self.heat[k - 1] * 0.62 if k and self.rows[k - 1] else 0
                self.heat[k] = np.maximum(now, before)
        self.signs = {}
        pad = round(3 * u)
        for key, name in self.NAMES.items():
            if name:
                self.signs[key] = glyphs.mask(name, 19 * u, w=60, t=16, c=10, gap=20, slant=0.10, pad=pad)[0]

    def draw(self, pic, k):
        if not self.rows[k]:
            return
        u, raw = self.u, k < self.film.at("5.1")
        x0, y0 = 96 * u, self.film.h - 75 * u - 3 * self.side - 2 * self.gap
        d = ImageDraw.Draw(pic, "RGBA")
        for i, key in enumerate("wasdjf"):
            col, row, wide = self.PLACES[key]
            x, y = x0 + col * (self.side + self.gap), y0 + row * (self.side + self.gap)
            x1, y1, h = x + wide * self.side + (wide - 1) * self.gap, y + self.side, float(self.heat[k][i])
            tone = (200, 200, 200) if raw else (255, 150, 26)
            c = 8 * u
            shape = [(x + c, y), (x1, y), (x1, y1 - c), (x1 - c, y1), (x, y1), (x, y + c)]
            d.polygon(shape, fill=(*(round(a * h) for a in tone), round(70 + 165 * h)))
            d.line([*shape, shape[0]], fill=(255, 255, 255, round(90 + 140 * h)), width=max(1, round(2 * u)))
            if key == "f":
                r = 6 * u
                d.ellipse(((x + x1) / 2 - r, (y + y1) / 2 - r, (x + x1) / 2 + r, (y + y1) / 2 + r), outline=(255, 255, 255, 230), width=max(1, round(2.4 * u)), fill=(20, 12, 4, 255) if h > 0.5 else None)
            else:
                m = self.signs[key]
                sign = Image.new("RGB", (m.shape[1], m.shape[0]), (20, 12, 4) if h > 0.5 else (240, 240, 236))
                pic.paste(sign, (round((x + x1) / 2 - m.shape[1] / 2), round((y + y1) / 2 - m.shape[0] / 2)), Image.fromarray((np.clip(m, 0, 1) * 255).astype(np.uint8)))


# --- The whole picture ---------------------------------------------------------------------------------------------------------


class Look:
    def __init__(self, film):
        self.film, self.w, self.h = film, film.w, film.h
        self.u = u = film.h / 1080
        n = film.n
        self.zoom, self.dx, self.dy, self.rot = np.ones(n), np.zeros(n), np.zeros(n), np.zeros(n)
        self.split, self.flash, self.whip, self.rush, self.black = np.zeros(n), np.zeros(n), np.zeros(n), np.zeros(n), np.zeros(n, bool)
        self.colour, self.dark, self.out = np.ones(n), np.ones(n), np.ones(n)
        self.flashes = []
        t = np.arange(n)
        rng = np.random.default_rng(3)
        for d in film.d.get("look", []):
            much = d.get("much", 1.0)
            at = [film.at(x) for x in (d["at"] if isinstance(d.get("at"), list) else [d["at"]] if "at" in d else [])]
            if "every" in d:
                at += list(range(film.at(d["from"]), film.at(d["to"]), round(d["every"] * film.beat)))
            for a in at:
                self.hit(d["do"], a, much, d, rng)
        for i, s in enumerate(film.shots):
            z = s.d.get("zoom")
            if z:
                self.zoom[s.first:s.first + s.n] *= z[0] + (z[1] - z[0]) * (np.arange(s.n) / max(1, s.n - 1))
            self.colour[s.first:s.first + s.n] = s.d.get("colour", 1.0)
            for x in s.d.get("shake", []):
                x = x if isinstance(x, list) else [x, 1.0]
                self.hit("shake", film.at(x[0]), x[1], {}, rng)
            for x in s.d.get("punch", []):
                x = x if isinstance(x, list) else [x, 1.0]
                self.hit("push", film.at(x[0]), 0.05 * x[1], {}, rng)
            for x in s.d.get("flash", []):
                x = x if isinstance(x, list) else [x, 0.6]
                self.hit("flash", film.at(x[0]), x[1], {}, rng)
            if i == 0:
                continue
            how, a = s.d.get("cut", "hard"), s.first
            if how == "hard":
                for j, x in enumerate((1.0, 0.6, 0.25)):
                    if a + j < n:
                        self.split[a + j] = max(self.split[a + j], x)
            elif how.startswith("whip"):
                way = -1 if how == "whip-left" else 1
                for j, x in ((-3, 0.25), (-2, 0.6), (-1, 1.0), (0, -1.0), (1, -0.5), (2, -0.18)):
                    self.whip[a + j] = way * x
            elif how == "smash":
                for j, x in ((-3, 0.12), (-2, 0.35), (-1, 0.8), (0, -0.55), (1, -0.28), (2, -0.1)):
                    self.rush[a + j] = x
        # Never more than three flashes in any second.
        f = sorted(set(self.flashes))
        for i in range(len(f) - 3):
            if f[i + 3] - f[i] < film.fps:
                raise SystemExit(f"four flashes within a second at {film.name(f[i])}: take one out")
        self.items = []
        kinds = {"word": Word, "line": Line, "logo": Logo, "fuse": Fuse}
        for d in film.d.get("letters", []):
            if film.at(d["at"]) < film.hi and film.at(d["to"]) > film.lo:
                self.items.append(kinds[d["kind"]](d, film, u))
        self.counter = Counter(film, u)
        self.keys = Keys(film, u)

    def hit(self, do, a, much, d, rng):
        n = self.film.n
        t = np.arange(n) - a
        on = t >= 0
        if do == "push":
            self.zoom += np.where(on, much * np.exp(-np.maximum(t, 0) / d.get("long", 7.0)), 0)
        elif do == "shake":
            fall = np.where(on, np.exp(-np.maximum(t, 0) / d.get("long", 5.0)), 0) * much
            p = rng.uniform(0, 6.28, 3)
            self.dx += 15 * self.u * fall * np.sin(t * 2.05 + p[0])
            self.dy += 12 * self.u * fall * np.sin(t * 2.45 + p[1])
            self.rot += 0.0045 * fall * np.sin(t * 1.7 + p[2])
        elif do == "flash":
            self.flashes.append(a)
            self.flash += np.where(on, much * np.exp(-np.maximum(t, 0) / d.get("long", 4.0)), 0)
        elif do == "split":
            for j, x in enumerate((1.0, 0.7, 0.45, 0.2)):
                if a + j < n:
                    self.split[a + j] = max(self.split[a + j], x * much)
        elif do == "black":
            self.black[a:self.film.at(d["until"])] = True
        elif do == "dark":
            b = self.film.at(d["until"])
            way = d.get("way", 12)
            k = np.clip(np.minimum((t + 1) / way, (b - a - t) / max(1, d.get("back", 1))), 0, 1)
            self.dark *= 1 - much * np.where((t >= 0) & (t < b - a), k, 0)
        elif do == "fade":                                  # everything into the dark, letters too
            b = self.film.at(d["until"])
            self.out *= 1 - np.clip((t + 1) / (b - a), 0, 1)
        else:
            raise SystemExit(f"nobody knows how to do \"{do}\"")

    def turned(self, pic, z, dx, dy, r):
        w, h = self.w, self.h
        z += 2 * max(abs(dx) / w, abs(dy) / h) + abs(r) * w / h
        cx, cy = w / 2, h / 2
        if abs(r) < 1e-4:                                   # without a turn there is a quicker way
            x0, y0 = cx - (cx + dx) / z, cy - (cy + dy) / z
            return pic.resize((w, h), Image.BICUBIC, box=(max(0, x0), max(0, y0), min(w, x0 + w / z), min(h, y0 + h / z)))
        c, s = math.cos(r) / z, math.sin(r) / z
        return pic.transform((w, h), Image.AFFINE, (c, s, cx - c * (cx + dx) - s * (cy + dy), -s, c, cy + s * (cx + dx) - c * (cy + dy)), Image.BICUBIC)

    def finish(self, k, raw):
        """Picture k: takes and gives an array h x w x 3."""
        w, h, u = self.w, self.h, self.u
        if self.black[k]:
            pic = Image.new("RGB", (w, h))
        else:
            pic = Image.fromarray(raw)
            z, dx, dy, r = self.zoom[k], self.dx[k], self.dy[k], self.rot[k]
            if abs(z - 1) > 1e-3 or abs(dx) + abs(dy) > 0.2 or abs(r) > 1e-4:
                pic = self.turned(pic, z, dx, dy, r)
            if self.rush[k]:
                pic = self.rushed(pic, self.rush[k])
            if self.whip[k]:
                # Drawn out sideways, and mirrored at its edges, so that no seam runs through the picture.
                x = self.whip[k]
                n = max(8, round(w / (1 + 90 * abs(x) * u)))
                small = np.asarray(pic.resize((n, h), Image.BOX))
                wide = Image.fromarray(np.concatenate([small[:, ::-1], small, small[:, ::-1]], axis=1))
                left = n * (1 - 0.35 * x)
                pic = wide.resize((w, h), Image.BICUBIC, box=(left, 0, left + n, h))
            if self.colour[k] != 1:
                pic = Image.blend(pic.convert("L").convert("RGB"), pic, self.colour[k])
            if self.dark[k] < 1:
                pic = pic.point([round(i * self.dark[k]) for i in range(256)] * 3)
        for i in self.items:
            if i.a <= k < i.b:
                i.draw(pic, k, 1.0)
        if self.dark[k] > 0.5:
            self.counter.draw(pic, k, 1.0)
            self.keys.draw(pic, k)
        if self.out[k] < 1:
            pic = pic.point([round(255 * (i / 255 * self.out[k] ** 1.4)) for i in range(256)] * 3)
        f = self.flash[k]
        if f > 0.004:
            # Too much light, not a white veil: the picture burns out and keeps its contrast while it comes back.
            tone, f = (1.0, 0.90, 0.74), min(1.0, f)
            pic = pic.point([min(255, round(i * (1 + 3.2 * f) + 255 * c * f ** 2.3)) for c in tone for i in range(256)])
        out = np.asarray(pic)
        d = round(self.split[k] * 15 * u)
        if d > 0:
            out = out.copy()
            out[:, d:, 0] = np.asarray(pic)[:, :-d, 0]
            out[:, :-d, 2] = np.asarray(pic)[:, d:, 2]
        return out

    def rushed(self, pic, x):
        """The picture rushes at the viewer: drawn several times over itself, larger each time."""
        w, h = self.w // 2, self.h // 2
        small = pic.resize((w, h), Image.BILINEAR)
        far, sum_, n = abs(x), np.zeros((h, w, 3), np.float32), 9
        for i in range(n):
            z = 1 + (0.5 * far if x < 0 else 0.35 * far) + far * 0.34 * i / (n - 1)
            sum_ += np.asarray(small.transform((w, h), Image.AFFINE, (1 / z, 0, w / 2 * (1 - 1 / z), 0, 1 / z, h / 2 * (1 - 1 / z)), Image.BILINEAR), np.float32)
        return picture(sum_ / n).resize((self.w, self.h), Image.BILINEAR)
