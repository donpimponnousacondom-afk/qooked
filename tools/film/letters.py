"""Everything that is written over the pictures of the trailer: the name, the lines, the big words, fades and bars.

The name QOOKED is drawn here from circles and bars, like the icon: the tail of the Q is the bar of a chainsaw. All other letters are
Cantarell (SIL Open Font License 1.1, Debian package fonts-cantarell). All light is added as light, not as numbers of the file.
"""
import subprocess
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter, zoom

v = np.arange(256) / 255
LIGHT = np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4).astype(np.float32)
v = np.arange(16385) / 16384
SHOWN = (np.where(v <= 0.0031308, v * 12.92, 1.055 * v ** (1 / 2.4) - 0.055) * 255).astype(np.float32)
del v
GRAIN = np.random.default_rng(1).random((4, 1080, 1920, 1), dtype=np.float32)

WHITE = np.float32([1.0, 0.93, 0.84])
HOT = np.float32([1.9, 1.45, 0.85])
EMBER = np.float32([1.0, 0.26, 0.035])


def light(pic):
    return LIGHT[pic]


def shown(x, k=0):
    h, w = x.shape[:2]
    x = SHOWN[(np.clip(x, 0, 1) * 16384 + 0.5).astype(np.int32)]
    return np.clip(x + GRAIN[k % 4, :h, :w], 0, 255).astype(np.uint8)


def mix(a, b, x):
    """Two pictures over each other, `x` = how much of the second."""
    return shown(light(a) * (1 - x) + light(b) * x)


def smooth(a, b, x):
    x = min(max((x - a) / (b - a), 0.0), 1.0) if b > a else float(x >= a)
    return x * x * (3 - 2 * x)


def soft(x):
    """Very bright light does not end in a hard edge."""
    return np.where(x > 0.75, 0.75 + 0.25 * (1 - np.exp(-(x - 0.75) / 0.25)), x)


def font(size, weight=800):
    path = subprocess.run(["fc-match", "-f", "%{file}", "Cantarell"], capture_output=True, text=True).stdout
    if "Cantarell" not in path:
        raise SystemExit("the font Cantarell is missing (Debian: fonts-cantarell)")
    f = ImageFont.truetype(path, size)
    try:
        f.set_variation_by_axes([weight])
    except OSError:
        pass
    return f


def word(text, size, w, h, y, track=0.0, weight=800, x=0.5):
    """A line of text as a mask of the whole picture. `track` = more room between letters, in parts of the size."""
    s = 3
    f = font(round(size * s), weight)
    gap = track * size * s
    widths = [f.getlength(c) for c in text]
    whole = sum(widths) + gap * (len(text) - 1)
    im = Image.new("L", (w * s, h * s))
    d = ImageDraw.Draw(im)
    px = w * s * x - whole / 2
    base = h * s * y + f.getbbox("H")[3] / 2 - f.getbbox("H")[1] / 2
    for c, cw in zip(text, widths):
        d.text((px, base), c, font=f, fill=255, anchor="ls")
        px += cw + gap
    return np.asarray(im.resize((w, h), Image.LANCZOS), np.float32) / 255


def name(high, w, h, y, x=0.5):
    """QOOKED as a mask of the whole picture, `high` = height of the letters in pixels."""
    s = 4
    u = high * s / 100                      # the letters are drawn 100 high
    thick = 23.0
    widths = [104, 104, 104, 92, 74, 94]
    gap = 13
    whole = sum(widths) + gap * 5
    im = Image.new("L", (w * s, h * s))
    d = ImageDraw.Draw(im)
    ox, oy = w * s * x - whole * u / 2, h * s * y - 50 * u

    def pts(l, at):
        return [(ox + (at + a) * u, oy + b * u) for a, b in l]

    def poly(l, at, fill=255):
        d.polygon(pts(l, at), fill=fill)

    def ring(at, fill=255):
        d.ellipse(pts([(0, -2), (104, 102)], at)[0] + pts([(0, -2), (104, 102)], at)[1], fill=fill)
        a = pts([(thick, thick - 2), (104 - thick, 102 - thick)], at)
        d.ellipse(a[0] + a[1], fill=0)

    def bar(at, x0, y0, x1, y1, half, teeth=True):
        """The bar of the saw: round at its end, with teeth on both sides."""
        n = np.array([x1 - x0, y1 - y0], float)
        long = np.hypot(*n)
        n /= long
        q = np.array([-n[1], n[0]])
        p0, p1 = np.array([x0, y0]), np.array([x1, y1])
        poly([p0 + q * half, p1 + q * half, p1 - q * half, p0 - q * half], at)
        c = pts([p1 - half, p1 + half], at)
        d.ellipse(c[0] + c[1], fill=255)
        if teeth:
            step = 8.5
            for i in range(int(long / step) + 1):
                for side in (1, -1):
                    b = p0 + n * (i * step + 1) + q * side * (half - 0.5)
                    poly([b, b + n * 6.2, b + n * (4.6 if side > 0 else 1.6) + q * side * 4.6], at)

    at = 0
    ring(at)
    # A dark gap sets the bar off from the ring.
    gapw = 5
    n = np.sqrt(0.5)
    p = [(56, 56 - (15 + gapw) * 0)]
    half = 10.5
    a, b = np.array([52.0, 50.0]), np.array([100.0, 98.0])
    q = np.array([-n, n])
    poly([a + q * (half + gapw), b + q * (half + gapw) + 20, b - q * (half + gapw) + 20, a - q * (half + gapw)], at, 0)
    bar(at, a[0], a[1], b[0] + 4, b[1] + 4, half)
    at += widths[0] + gap
    for _ in range(2):
        ring(at)
        at += 104 + gap
    # K
    poly([(0, 0), (thick, 0), (thick, 100), (0, 100)], at)
    poly([(thick - 1, 60), (62, 0), (91, 0), (thick - 1, 88)], at)
    poly([(38, 46), (55, 28), (95, 100), (66, 100)], at)
    at += widths[3] + gap
    # E
    poly([(0, 0), (thick, 0), (thick, 100), (0, 100)], at)
    for y0, x1 in ((0, 72), (39.5, 64), (100 - 21, 72)):
        poly([(0, y0), (x1, y0), (x1, y0 + 21), (0, y0 + 21)], at)
    at += widths[4] + gap
    # D
    c = pts([(-8, 0), (94, 100)], at)
    d.ellipse(c[0] + c[1], fill=255)
    poly([(-20, -4), (0, -4), (0, 104), (-20, 104)], at, 0)
    poly([(0, 0), (43, 0), (43, 100), (0, 100)], at)
    c = pts([(12, 21), (94 - thick, 79)], at)
    d.ellipse(c[0] + c[1], fill=0)
    poly([(thick, 21), (43, 21), (43, 79), (thick, 79)], at, 0)
    poly([(0, 21), (thick, 21), (thick, 79), (0, 79)], at)
    return np.asarray(im.resize((w, h), Image.LANCZOS), np.float32) / 255


def grown(mask, sx, sy, x=0.5, y=0.5):
    """The mask, larger by sx and sy around a point."""
    h, w = mask.shape
    im = Image.fromarray((mask * 255 + 0.5).astype(np.uint8))
    im = im.transform((w, h), Image.AFFINE, (1 / sx, 0, w * x * (1 - 1 / sx), 0, 1 / sy, h * y * (1 - 1 / sy)), Image.BICUBIC)
    return np.asarray(im, np.float32) / 255


class Item:
    pass


class Letters:
    def __init__(self, film):
        self.film, self.w, self.h = film, film.w, film.h
        self.k = film.h / 720
        self.items = []
        rng = np.random.default_rng(7)
        n = np.zeros((self.h, self.w), np.float32)
        for cells, much in ((18, 1.0), (45, 0.6), (120, 0.35)):
            g = rng.random((max(2, cells * self.h // self.w) + 2, cells + 2)).astype(np.float32)
            n += much * zoom(g, (self.h / (g.shape[0] - 1.0), self.w / (g.shape[1] - 1.0)), order=1)[:self.h, :self.w]
        self.noise = np.argsort(np.argsort(n.ravel())).reshape(n.shape).astype(np.float32) / n.size
        self.wobble = gaussian_filter(rng.standard_normal(4000), 1.2)
        for d in film.d["letters"]:
            i = Item()
            i.d, i.kind, i.a, i.b = d, d["kind"], d["from"], d["to"]
            if i.kind in ("line", "word"):
                i.mask = word(d["text"], d["size"] * self.k, self.w, self.h, d["y"], d.get("track", 0.12), d.get("weight", 800))
            if i.kind == "name":
                i.mask = name(d["size"] * self.k, self.w, self.h, d["y"])
                e = gaussian_filter(i.mask, 1.6 * self.k)
                gy, gx = np.gradient(e)
                i.rim = np.clip((-gy * 0.9 - gx * 0.35) * -3.2 * self.k, 0, 1) * i.mask
                i.under = np.clip((gy * 0.9 + gx * 0.35) * -3.2 * self.k, 0, 1) * i.mask
            if i.kind in ("line", "word", "name"):
                small = i.mask[::4, ::4]
                small = np.asarray(Image.fromarray((i.mask * 255).astype(np.uint8)).resize((self.w // 4, self.h // 4), Image.BOX), np.float32) / 255
                big = d["size"] * self.k / 4
                i.near = gaussian_filter(small, big * 0.10)
                i.far = gaussian_filter(small, big * 0.42)
                i.wide = gaussian_filter(small, big * 1.2)
                i.y = d["y"]
            self.items.append(i)
        self.textures = {}

    def up(self, a):
        return np.asarray(Image.fromarray(a).resize((self.w, self.h), Image.BILINEAR), np.float32)

    def texture(self, name, k):
        """The next picture of another shot, as light: the letters are windows to it."""
        if name not in self.textures:
            shot = next(s for s in self.film.shots if s.name == name)
            self.textures[name] = [self.film.frames(shot), None, -1]
        t = self.textures[name]
        if t[2] != k:
            nxt = next(t[0], None)
            if nxt is not None:
                x = light(nxt)
                y = x.max(axis=2)
                t[1] = x * (0.85 / max(float(np.percentile(y[::4, ::4], 88)), 0.02))
            t[2] = k
        return t[1]

    def molten(self, i):
        """Iron that is hotter at the bottom of the letters."""
        if not hasattr(i, "iron"):
            y = np.clip((np.arange(self.h) / self.h - i.y) * self.h / (i.d["size"] * self.k) + 0.5, 0, 1).astype(np.float32)[:, None, None]
            i.iron = np.float32([0.95, 0.30, 0.045]) * (1 - y) + np.float32([1.15, 0.66, 0.20]) * y
        return i.iron

    def picture(self, shot, k, j, pic):
        return self.finish(k, pic, self.prepare(k))

    def prepare(self, k):
        """What must be read in the order of the film: the pictures that fill the name."""
        t = (k + 0.5) / self.film.fps
        return {i.d["fill"]: self.texture(i.d["fill"], k) for i in self.items if "fill" in i.d and i.a <= t < i.b and t >= i.d["ignite"]}

    def finish(self, k, pic, fills):
        """Picture k of the film with its letters. Several of these may run at the same time."""
        t = (k + 0.5) / self.film.fps
        now = [i for i in self.items if i.a <= t < i.b]
        if not now:
            return pic
        x = light(pic)
        for i in now:
            x = getattr(self, i.kind)(i, t, k, x, *((fills,) if i.kind == "name" else ()))
        out = shown(x, k)
        # The bars above and below a wide picture stay black, whatever glows.
        bar = (self.h - getattr(self.film, "high", self.h)) // 2
        if bar > 0:
            out[:bar] = 0
            out[self.h - bar:] = 0
        return out

    # --- The kinds -------------------------------------------------------------------------------------------------------------

    def fade(self, i, t, k, x):
        """Out of the dark, or into it."""
        much = smooth(i.a, i.b, t)
        return x * (much if i.d.get("way", "in") == "in" else 1 - much) ** 1.6

    def dark(self, i, t, k, x):
        """Holds the picture back, so that letters can be read."""
        much = smooth(i.a, i.a + i.d.get("in", 0.5), t) * (1 - smooth(i.b - i.d.get("out", 0.01), i.b, t))
        return x * (1 - much * i.d["much"])

    def flash(self, i, t, k, x):
        dt = t - i.a
        return soft(x + np.float32([1.0, 0.72, 0.45]) * i.d.get("much", 0.5) * np.exp(-dt / 0.07))

    def line(self, i, t, k, x):
        a = smooth(i.a, i.a + i.d.get("in", 0.35), t) * (1 - smooth(i.b - i.d.get("out", 0.3), i.b, t))
        if a <= 0:
            return x
        grow = 1 + 0.035 * (t - i.a) / max(i.b - i.a, 1) if i.d.get("grow", True) else 1.0
        m = grown(i.mask, grow, 1.0, 0.5, i.y) if grow != 1 else i.mask
        shade = self.up(i.far) * 1.1 + self.up(i.wide) * 0.6
        x = x * (1 - np.clip(shade, 0, 1)[..., None] * i.d.get("shade", 0.62) * a)
        return x * (1 - m[..., None] * a) + WHITE * m[..., None] * a * i.d.get("bright", 0.92)

    def word(self, i, t, k, x):
        """A big word that hits on the beat."""
        dt = t - i.a
        a = 1 - smooth(i.b - i.d.get("out", 0.02), i.b, t)
        punch = 1 + 0.10 * np.exp(-dt / 0.055) + 0.02 * dt
        heat = np.exp(-dt / 0.16)
        m = grown(i.mask, punch, punch, 0.5, i.y)[..., None] * a
        shade = self.up(i.far) * 0.9 + self.up(i.wide) * 0.8
        x = x * (1 - np.clip(shade, 0, 1)[..., None] * 0.6 * a)
        x = x * (1 - m) + (WHITE * (1 - heat) + HOT * heat) * m
        glow = self.up(i.near) * 0.5 + self.up(i.far) * 1.3 + self.up(i.wide) * 1.2
        return soft(x + EMBER * glow[..., None] * (0.10 + 1.1 * heat) * a)

    def name(self, i, t, k, x, fills):
        """QOOKED: embers at first, white-hot at the moment `ignite`, then full of lava."""
        dt = t - i.d["ignite"]
        grow = 1 + 0.05 * smooth(0, 1, (t - i.a) / (i.b - i.a)) * i.d.get("grow", 1)
        if dt < 0:
            p = 1 + dt / max(i.d["ignite"] - i.a, 0.01)
            m = grown(i.mask, grow, grow, 0.5, i.y)
            seen = np.clip((p * 0.62 - self.noise) / 0.10, 0, 1) * m
            edge = seen * (1 - np.clip((p * 0.62 - self.noise - 0.06) / 0.10, 0, 1))
            x = x * (1 - 0.35 * p)
            glow = self.up(i.far) * 0.35 * p * p
            return soft(x * (1 - seen[..., None] * 0.6) + EMBER * (seen * 0.5 * p + edge * 1.1)[..., None] + EMBER * glow[..., None])
        heat = float(np.exp(-dt / 0.30))
        flash = float(np.exp(-dt / 0.075))
        m = grown(i.mask, grow, grow, 0.5, i.y)[..., None]
        rim = grown(i.rim, grow, grow, 0.5, i.y)[..., None]
        under = grown(i.under, grow, grow, 0.5, i.y)[..., None]
        breathe = 1 + 0.10 * float(self.wobble[(k * 2) % 4000])
        dim = i.d.get("dim", 0.5) * smooth(0, 0.5, dt)
        x = x * (0.65 + 0.35 * (1 - smooth(0, 0.3, dt)) if dim == 0 else 1 - dim)
        fill = np.full_like(x, 0.25) * EMBER if "fill" not in i.d else fills[i.d["fill"]]
        # Never darker than glowing iron: the name must be read over everything.
        lava = np.maximum(fill, EMBER * 0.30) * 0.75 + self.molten(i) * (0.55 + 0.06 * breathe)
        face = lava * (1 - heat) + HOT * heat
        face = face * (1 - 0.6 * under) + np.float32([1.0, 0.72, 0.42]) * rim * 0.9
        x = x * (1 - m) + face * m
        glow = self.up(i.near) * 0.55 + self.up(i.far) * 0.75 + self.up(i.wide) * 0.8
        out = 1 - m * 0.8
        x = x + EMBER * glow[..., None] * out * (0.26 * breathe + 1.8 * heat) + np.float32([1.0, 0.70, 0.42]) * 0.55 * flash
        end = 1 - smooth(i.b - i.d.get("out", 0.01), i.b, t)
        return soft(x) * end if end < 1 else soft(x)
