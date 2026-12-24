"""Paints the chainsaw's skin: every pixel knows its place on the model, its shadow and its distance to the next edge."""
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import saw_mesh as sm
from quakelib import quantise, raster
from saw_pose import faces

USABLE = np.r_[0:128, 160:192]              # no fullbrights, none of the blue, pink and yellow rows


def pack(m, size, pad=2):
    """Give every patch a rectangle. Patches with the same share name use one. The largest scale that fits wins."""
    first = {}
    for p in m.patches:
        first.setdefault(p.share or id(p), p)
    want = list(first.values())

    def attempt(k):
        rects, sky = [], np.zeros(size[0], int)         # how high each column is filled
        for p in sorted(want, key=lambda p: (-min(p.size), -max(p.size))):
            p.turned = p.size[1] > p.size[0]            # lay long things down
            w, h = (max(int(q * k), 5) + pad for q in (p.size[::-1] if p.turned else p.size))
            if w > size[0]:
                return None
            tops = np.lib.stride_tricks.sliding_window_view(sky, w).max(1)
            x = int(tops.argmin()); y = int(tops[x])
            if y + h > size[1]:
                return None
            sky[x:x + w] = y + h
            rects.append((p, (x + 1, y + 1, w - pad, h - pad)))
        return rects
    lo, hi = 0.5, 80.0
    for _ in range(40):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if attempt(mid) else (lo, mid)
    for p, r in attempt(lo):
        p.rect = r
    for p in m.patches:
        p.rect, p.turned = first[p.share or id(p)].rect, first[p.share or id(p)].turned
    return lo


def skin_coords(m, uv):
    """Vertex places in the skin, whole pixels as the format wants them."""
    out, at = [], 0
    for p in m.patches:
        n = p.grid.shape[0] * p.grid.shape[1]
        x, y, w, h = p.rect
        out.append(np.array([x, y]) + (uv[at:at + n, ::-1] if p.turned else uv[at:at + n]) * np.array([w - 1, h - 1]))
        at += n
    return np.rint(np.concatenate(out)).astype(int)


# ---------------------------------------------------------------- noise

def _hash(i, seed):
    h = (i[..., 0] * 374761393 + i[..., 1] * 668265263 + i[..., 2] * 2147483647 + seed * 1274126177) & 0xffffffff
    h = ((h ^ (h >> 13)) * 1274126177) & 0xffffffff
    return ((h ^ (h >> 16)) & 0xffff) / 65535.0


def noise(p, freq, seed=0, octaves=4):
    out, amp, total = 0, 1.0, 0.0
    for o in range(octaves):
        q = np.asarray(p) * freq * 2 ** o + 1000
        i = np.floor(q).astype(np.int64)
        f = q - i
        f = f * f * (3 - 2 * f)
        v = 0
        for c in range(8):
            d = np.array([c & 1, c >> 1 & 1, c >> 2 & 1])
            v = v + _hash(i + d, seed + o) * np.prod(np.where(d, f, 1 - f), -1)
        out, total, amp = out + v * amp, total + amp, amp * 0.5
    return out / total


def occlusion(pos, nrm, tri_pos, count=110, res=300, reach=9.0):
    """How much of the sky each point sees, from depth pictures taken from all sides. Far things shade less."""
    k = np.arange(count) + 0.5
    z = 1 - 2 * k / count
    a = np.pi * (1 + 5 ** 0.5) * k
    dirs = np.column_stack([np.cos(a) * np.sqrt(1 - z * z), np.sin(a) * np.sqrt(1 - z * z), z])
    c = tri_pos.reshape(-1, 3).mean(0)
    rad = np.linalg.norm(tri_pos.reshape(-1, 3) - c, axis=1).max() * 1.01
    seen, total = np.zeros(len(pos)), np.zeros(len(pos))
    tris = np.arange(len(tri_pos) * 3).reshape(-1, 3)
    for d in dirs:
        u = np.cross(d, [0, 0, 1.0] if abs(d[2]) < 0.9 else [1.0, 0, 0]); u /= np.linalg.norm(u)
        v = np.cross(d, u)
        def proj(p):
            q = p - c
            return np.column_stack([(q @ u / rad + 1) * res / 2, (q @ v / rad + 1) * res / 2, q @ d / rad + 2])
        zb, _ = raster((res, res), proj(tri_pos.reshape(-1, 3)), np.zeros((len(tris), 3, 1), "f4"), tris, cull=False)
        w = np.clip(nrm @ d, 0, None)
        q = proj(pos + nrm * 0.12)
        near = (zb[np.clip(q[:, 1].astype(int), 0, res - 1), np.clip(q[:, 0].astype(int), 0, res - 1)] - q[:, 2]) * rad
        hidden = np.where(near > 0.25, np.clip(1.25 - near / reach, 0, 1), 0)
        seen += w * (1 - hidden); total += w
    return seen / np.maximum(total, 1e-6)


# ---------------------------------------------------------------- runes, our own letters

RUNES = ["04-42 22-20 02-24", "00-04 00-32 32-04", "00-04 40-44 01-43 03-41", "20-24 21-43 21-03", "00-04 00-31 31-02 02-34", "20-24 20-02 02-24 20-42 42-24",
         "00-44 40-04 20-24", "04-20 20-44 12-32", "00-04 04-42 02-40", "40-00 00-44 44-04", "20-24 00-22 22-40"]


def rune_plate(width, height, per_unit=24):
    """Two pictures over the bar's flank: the letters, and the light they throw."""
    W, H = int(width * per_unit), int(height * per_unit)
    img = Image.new("L", (W, H))
    d = ImageDraw.Draw(img)
    for k, r in enumerate(RUNES[:6]):
        x0, y0, sx, sy = (4.9 + 3.5 * k + 1.0) * per_unit, (height / 2 - 1.55) * per_unit, 0.56 * per_unit, 0.775 * per_unit
        for stroke in r.split():
            a, b = [(x0 + int(q[0]) * sx, y0 + int(q[1]) * sy) for q in stroke.split("-")]
            d.line([a, b], fill=255, width=int(0.46 * per_unit))
            for e in (a, b):
                r_ = 0.23 * per_unit
                d.ellipse([e[0] - r_, e[1] - r_, e[0] + r_, e[1] + r_], fill=255)
    soft = lambda s: np.asarray(img.filter(ImageFilter.GaussianBlur(s * per_unit)), "f4") / 255
    return soft(0.04), soft(0.09), soft(0.38) * 1.3


def sample(pic, x, y):
    h, w = pic.shape
    return pic[np.clip(y * h, 0, h - 1).astype(int), np.clip(x * w, 0, w - 1).astype(int)]


mix = lambda a, b, t: np.asarray(a, "f4") * (1 - t[:, None]) + np.asarray(b, "f4") * t[:, None]
step = lambda a, b, x: np.clip((x - a) / (b - a), 0, 1)


def metal(p, edge, base, rust=0.5, seed=0, bright=(150, 146, 138)):
    """Iron that has seen some work: rust in the hollows, scratches, bare metal on the edges."""
    n1, n2, fine = noise(p, 0.45, seed), noise(p, 1.6, seed + 9), noise(p, 5.0, seed + 5, 3)
    c = np.asarray(base, "f4") * (0.7 + 0.6 * fine)[:, None]
    r = step(0.62 - 0.22 * rust, 0.74 - 0.2 * rust, 0.6 * n1 + 0.4 * n2)
    c = mix(c, np.column_stack([70 + 60 * n2, 36 + 34 * n2, 16 + 16 * n2]), r * (0.55 + 0.45 * fine) * min(1, rust + 0.25))
    stretched = noise(p * np.array([0.35, 6.0, 1.3]), 1.0, seed + 3, 2)
    c = mix(c, bright, step(0.76, 0.84, stretched) * 0.4)
    return mix(c, bright, np.clip(edge * step(0.28, 0.6, n2 + 0.25 * fine) * 1.1, 0, 0.9))


def paint(m, scale, size, bloody=(0.0, 1.0)):
    """One picture for each amount of blood."""
    pictures = len(bloody)
    W, H = size
    tris, uv, owner = faces(m)
    pos = np.concatenate([p.grid.reshape(-1, 3) for p in m.patches])
    # which patch paints each shared place: the first
    seen, painter = {}, {}
    for i, p in enumerate(m.patches):
        painter[i] = seen.setdefault(p.rect, i) == i
    fn = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
    fn /= np.maximum(np.linalg.norm(fn, axis=1, keepdims=True), 1e-9)
    vn = np.zeros_like(pos)
    for k in range(3):
        np.add.at(vn, tris[:, k], fn)
    vn /= np.maximum(np.linalg.norm(vn, axis=1, keepdims=True), 1e-9)

    # fill the rectangles a little beyond their borders, so that filtering never sees the background
    P, N, UV, ID = np.zeros((H, W, 3)), np.zeros((H, W, 3)), np.zeros((H, W, 2)), np.full((H, W), -1)
    for i, p in enumerate(m.patches):
        if not painter[i]:
            continue
        t = np.where(owner == i)[0]
        x, y, w, h = p.rect
        place = uv[tris[t]][:, :, ::-1] if p.turned else uv[tris[t]]
        scr = np.concatenate([(place * np.array([w, h])).reshape(-1, 2), np.ones((len(t) * 3, 1))], 1)
        n = vn[tris[t]] if p.smooth else np.repeat(fn[t][:, None], 3, 1)
        attr = np.concatenate([pos[tris[t]], n, uv[tris[t]]], 2)
        z, got = raster((w, h), scr, attr, np.arange(len(t) * 3).reshape(-1, 3), cull=False)
        # grow into empty pixels
        full = np.pad(got, ((1, 1), (1, 1), (0, 0))); have = np.pad(z > 0, 1)
        for _ in range(max(w, h)):
            if have.all():
                break
            for ax, dr in ((0, 1), (0, -1), (1, 1), (1, -1)):
                src, ok = np.roll(full, dr, ax), np.roll(have, dr, ax)
                put = ok & ~have
                full[put] = src[put]; have |= put
        box = np.s_[max(y - 1, 0):y + h + 1, max(x - 1, 0):x + w + 1]
        full = full[(y == 0):, (x == 0):][:P[box].shape[0], :P[box].shape[1]]
        P[box], N[box], UV[box], ID[box] = full[..., :3], full[..., 3:6], full[..., 6:8], i

    todo = ID >= 0
    p_, n_, uv_, id_ = P[todo], N[todo], UV[todo], ID[todo]
    n_ /= np.maximum(np.linalg.norm(n_, axis=1, keepdims=True), 1e-9)
    solid = tris[~np.isin(owner, [i for i, p in enumerate(m.patches) if p.mat in ("rope",) or p.bone == "grip"])]
    ao = occlusion(p_, n_, pos[solid])
    edge = edges(m, tris, owner, pos, fn, p_, id_)

    glow = np.zeros((pictures, len(p_)))
    rgb = np.zeros((pictures, len(p_), 3), "f4")
    for i, patch in enumerate(m.patches):
        q = id_ == i
        if not q.any():
            continue
        for k in range(pictures):
            c, g = material(patch, p_[q], n_[q], uv_[q], ao[q], edge[q], 0.0, bloody[k])
            if bloody[k] > 0:
                c, g = splash(patch, p_[q], c, g, bloody[k])
            rgb[k, q] = c
            if g is not None:
                glow[k, q] = g
    light = (0.22 + 0.9 * ao ** 1.3) * (0.82 + 0.25 * n_[:, 2] + 0.10 * n_[:, 1])
    out = []
    for k in range(pictures):
        pic = np.zeros((H, W, 3), "f4")
        pic[todo] = rgb[k] * light[:, None]
        idx = quantise(pic, USABLE, dither=3.0)
        g = np.zeros((H, W)); g[todo] = glow[k]
        b = np.tile([[-0.25, 0.25], [0.0, -0.5]], (H // 2 + 1, W // 2 + 1))[:H, :W]
        idx = np.where(g > 0.12, np.clip(np.rint(225 + g * 12.5 + b), 225, 238), idx).astype(np.uint8)
        out.append(idx)
    return out


def edges(m, tris, owner, pos, fn, p_, id_):
    """0..1: how close a point is to an outer edge of its own patch."""
    out = np.zeros(len(p_))
    for i, patch in enumerate(m.patches):
        q = np.where(id_ == i)[0]
        if not len(q) or patch.mat in ("glow", "sleeve"):
            continue
        sides = {}
        for t in np.where(owner == i)[0]:
            for k in range(3):
                a, b = tris[t][k], tris[t][(k + 1) % 3]
                sides.setdefault((min(a, b), max(a, b)), []).append(t)
        seg = []
        for (a, b), ts in sides.items():
            if len(ts) == 1:
                if patch.wrap or patch.mat == "chain":
                    continue
            else:
                n0, n1 = fn[ts[0]], fn[ts[1]]
                other = tris[ts[1]].sum() - a - b
                if n0 @ n1 > 0.93 or (pos[other] - pos[a]) @ n0 > 0:      # flat or a hollow
                    continue
            seg.append((pos[a], pos[b]))
        if not seg:
            continue
        A, B = np.array([s[0] for s in seg]), np.array([s[1] for s in seg])
        d = np.full(len(q), 1e9)
        for a, b in zip(A, B):
            ab = b - a
            t = np.clip((p_[q] - a) @ ab / max(ab @ ab, 1e-9), 0, 1)
            d = np.minimum(d, np.linalg.norm(p_[q] - a - t[:, None] * ab, axis=1))
        out[q] = np.exp(-(d / 0.17) ** 1.3)
    return out


BLOOD = (74, 6, 4)
_plate = rune_plate(sm.BAR_L + 1 + sm.NOSE - 0.1, 2 * sm.BAR_H - 0.2)


def splash(patch, p, c, g, much):
    """Blood that the work throws back: a closed coat on the bar, thinner towards the engine, drops and runs on hands and tank."""
    if patch.mat in ("glow", "rope"):
        return c, g
    near = {"bar": 0.56, "chain": 0.52, "tooth": 0.70}.get(patch.mat)
    if near is None:
        near = np.clip(0.42 + 0.030 * p[:, 0], 0.10, 0.50)
        if patch.bone != "saw":
            near = np.full(len(p), 0.36)
    coat = 0.62 * noise(p * np.array([0.8, 1, 0.5]), 0.75, 51) + 0.38 * noise(p, 2.1, 52)
    if patch.mat in ("bar", "chain"):                                     # the chain smears it along the bar, steel shows between the streaks
        coat = 0.35 * coat + 0.40 * noise(p * np.array([0.16, 1, 1.6]), 1.0, 54) + 0.25 * noise(p * np.array([0.35, 1, 4.5]), 1.0, 55)
    drop = noise(p * np.array([1.0, 1, 0.6]), 2.6, 53, 2)
    wet = np.maximum(step(0.0, 0.05, coat - (1 - near * much) + 0.12), step(0.80 - 0.25 * near * much, 0.84 - 0.25 * near * much, drop))
    thick = step(0.02, 0.22, coat - (1 - near * much) + 0.12)
    colour = np.asarray((104, 7, 5), "f4") * ((1 - 0.45 * thick) * (0.72 + 0.56 * noise(p * np.array([0.4, 1, 1.4]), 1.7, 56)))[:, None]
    return mix(c, colour, wet * (0.72 + 0.22 * thick)), None if g is None else g * (1 - 0.55 * wet)


def material(patch, p, n, uv, ao, edge, phase, much=0.0):
    """Colour 0..255 without light, and the glow 0..1 or None. much: how bloody it is, 0..1. Clean means old, dry stains."""
    dry = 0.09 * (1 - much)
    m, u, v = patch.mat, uv[:, 0], uv[:, 1]
    fine = noise(p, 5.0, 77, 3)
    if m == "bar":
        x, z = p[:, 0], p[:, 2]
        c = metal(p, edge * 0, (112, 109, 104), 0.32, 1, (190, 186, 176))
        c *= (0.86 + 0.28 * noise(p * np.array([0.25, 1, 9.0]), 1.0, 4, 2))[:, None]            # grinding marks
        lx = (x + 1) / (sm.BAR_L + 1 + sm.NOSE - 0.1); lz = 0.5 - z / (2 * sm.BAR_H - 0.2)
        core, letter, halo = (sample(pic, lx, lz) for pic in _plate)
        inside = step(0, 0.12, np.minimum(np.minimum(x - 3.4, 25.6 - x), 2.3 - np.abs(z)))
        frame = np.exp(-(np.minimum(np.minimum(np.abs(x - 3.4), np.abs(x - 25.6)) + 9 * (np.abs(z) > 2.45), np.abs(np.abs(z) - 2.3) + 9 * ((x < 3.3) | (x > 25.7))) / 0.14) ** 2)
        bronze = metal(p, edge * 0, (128, 82, 34), 0.35, 5, (196, 150, 74)) * (0.40 + 0.25 * fine)[:, None]
        c = mix(c, bronze, inside)
        c = mix(c, (206, 158, 78), frame * 0.85)
        c = mix(c, (14, 9, 6), np.clip(letter * 1.3, 0, 1))
        c = mix(c, (170, 62, 14), np.clip(halo * inside * 0.45, 0, 0.45))
        for bx in (4.1, 24.9):                                                                  # rivets
            for bz in (1.75, -1.75):
                r = np.hypot(x - bx, z - bz)
                c = mix(c, (214, 170, 92), step(0.34, 0.24, r)); c = mix(c, (30, 18, 8), step(0.12, 0.0, np.abs(r - 0.38)) * 0.8)
        drip = noise(p * np.array([1.0, 1, 0.45]), 0.9, 21)
        wet = step(0.50, 0.58, drip + 0.16 * step(15, 27, x) + 0.17 * step(2.2, 3.7, np.abs(z)) - 0.17 - dry)
        c = mix(c, np.asarray(BLOOD) * (0.8 + 0.7 * fine)[:, None], wet * 0.88)
        pulse = 0.92                                                                            # shaders/saw.glsl makes them beat
        g = np.where(core > 0.5, (0.45 + 0.55 * core) * pulse * (0.75 + 0.4 * fine) * (1 - 0.7 * wet), 0)
        return c, np.clip(g, 0, 1)
    if m == "chain":
        s = u * (sm.LOOP_L + 2) - 1
        link = sm.PITCH * 2 / 3
        a = (s / link - phase) % 1.0
        c = metal(p, edge, (64, 62, 60), 0.45, 3, (176, 172, 164))
        plate = np.minimum(np.abs(a - 0.5) * link, 9)
        c = mix(c, (10, 9, 8), step(0.13, 0.03, np.abs(plate - 0.5 * link + 0.10)))
        c = mix(c, (170, 164, 150), step(0.17, 0.10, np.abs(np.hypot((a - 0.3) * link, 0) - 0)) * 0.8 * (np.abs(n[:, 1]) > 0.5))
        c = mix(c, (150, 146, 138), step(0.5, 0.2, np.abs(a - 0.55)) * 0.35)
        wet = step(0.5, 0.62, noise(p, 0.8, 31) - dry)
        return mix(c, BLOOD, wet * 0.6), None
    if m == "tooth":
        c = metal(p, edge, (150, 146, 138), 0.15, 8, (232, 228, 214))
        c = mix(c, (226, 222, 208), step(0.55, 0.05, v))
        return mix(c, np.asarray(BLOOD) * 1.25, step(0.5, 0.56, noise(p, 1.3, 14) - dry) * step(0.05, 0.5, v) * 0.85), None
    if m == "iron":
        c = metal(p, edge, (46, 44, 43), 0.55, 2)
        if abs(p[:, 0]).max() > 5 and len(p) > 400:
            x, z = p[:, 0], p[:, 2]
            for px in (-0.9, -8.6):                                                              # riveted bands
                band = step(0.55, 0.45, np.abs(x - px))
                c = mix(c, metal(p, edge, (74, 70, 64), 0.4, 6), band)
                c = mix(c, (8, 7, 6), step(0.10, 0.02, np.abs(np.abs(x - px) - 0.55)))
                around = np.where(np.abs(n[:, 1]) > np.abs(n[:, 2]), z, p[:, 1]) % 1.3 - 0.65
                r = np.hypot(x - px, around)
                c = mix(c, (150, 142, 128), step(0.25, 0.15, r)); c = mix(c, (10, 8, 7), step(0.09, 0.0, np.abs(r - 0.30)) * 0.8)
            slot = (np.abs(n[:, 2]) < 0.4) & (np.abs(x + 4.6) > 3.1) & (x > -8.0) & (x < -1.5)
            c = mix(c, (6, 6, 6), slot * step(0.28, 0.2, np.abs((z + 0.4) % 1.1 - 0.55)))
        oil = step(0.56, 0.66, noise(p * np.array([1, 1, 0.4]), 0.7, 40))
        return mix(c, (16, 13, 11), oil * 0.65), None
    if m == "bronze":
        c = metal(p, edge, (118, 76, 32), 0.30, 11, (222, 176, 96))
        return mix(c, (44, 62, 48), step(0.58, 0.70, noise(p, 0.9, 12)) * 0.5), None
    if m == "emblem":
        q = (uv - 0.5) * 2
        r, a = np.hypot(q[:, 0], q[:, 1]), np.arctan2(q[:, 1], q[:, 0])
        c = metal(p, edge, (112, 72, 30), 0.3, 13, (226, 180, 100))
        saw = 0.60 + 0.20 * ((a / (2 * np.pi) * 12) % 1.0)                                       # a sun with the teeth of a saw
        dark = (r > 0.36) & (r < saw)
        c = mix(c, (22, 13, 7), dark * 1.0)
        rim = np.exp(-((r - saw) / 0.035) ** 2) + np.exp(-((r - 0.36) / 0.03) ** 2) + np.exp(-((r - 0.90) / 0.03) ** 2)
        c = mix(c, (228, 184, 104), np.clip(rim, 0, 1) * 0.8)
        eye = (r < 0.27) & (np.abs(q[:, 0]) < 0.075 + 0.05 * np.cos(q[:, 1] * 6))
        c = mix(c, (30, 12, 6), step(0.33, 0.28, r) * 0.9)
        beat = 0.62 + 0.38 * np.cos(2 * np.pi * phase)
        return c, np.where(eye, beat, np.where(r < 0.27, 0.16 + 0.10 * beat, 0))
    if m == "fins":
        c = metal(p, edge * 1.2, (62, 59, 56), 0.4, 15, (176, 168, 152)) * (0.5 + 0.5 * step(0.35, 0.8, ao))[:, None]
        return mix(c, (92, 46, 22), step(0.55, 1.0, v) * 0.45), None
    if m == "head":
        r = np.hypot(*(uv.T - 0.5)) * 2
        c = metal(p, edge, (122, 78, 32), 0.25, 16, (226, 180, 100))
        c = mix(c, (24, 16, 9), step(0.07, 0.0, np.abs(r - 0.55)))
        a = np.arctan2(uv[:, 1] - 0.5, uv[:, 0] - 0.5) / (2 * np.pi) * 6 % 1 - 0.5
        return mix(c, (30, 20, 12), step(0.08, 0.04, np.hypot(a * 0.8, r - 0.76))), None
    if m == "pipe":
        c = metal(p, edge * 0.35, (50, 44, 40), 0.7, 17, (128, 112, 92)) * 0.85
        hot = step(0.62, 1.05, v + 0.18 * (noise(p, 1.2, 18) - 0.5))
        c = mix(c, (38, 36, 56), step(0.30, 0.5, v) * step(0.75, 0.5, v) * 0.5)                  # blued by the heat
        c = mix(c, (112, 34, 12), hot * 0.8)
        weld = np.exp(-((v * 6 % 1 - 0.5) / 0.09) ** 2) * (v < 0.7)
        return mix(c, (30, 24, 20), weld * 0.6), None
    if m == "glow":
        r = np.hypot(*(uv.T - 0.5)) * 2
        puff = 0.80 + 0.20 * np.cos(2 * np.pi * phase * 1 + 1.2)
        return np.full((len(p), 3), 30.0), np.clip((1.12 - r * 0.85) * puff * (0.72 + 0.5 * noise(p + phase * 3, 1.6, 19)), 0.14, 1)
    if m == "tank":
        c = metal(p, edge, (96, 16, 10), 0.12, 20, (120, 112, 100))
        chip = step(0.55, 0.60, noise(p, 1.4, 22) + 0.22 * edge)
        c = mix(c, metal(p, edge, (52, 44, 38), 0.9, 23), chip)
        return mix(c, (170, 130, 62), step(0.09, 0.05, np.abs(np.abs(v - 0.52) - 0.16)) * (1 - chip) * 0.75), None
    if m == "leather":
        length = v * patch.size[1]
        turn_ = (length / 0.95 + u * 0.5) % 1.0                                                  # wound strap
        c = np.asarray((74, 46, 26), "f4") * (0.55 + 0.8 * noise(p, 2.2, 24))[:, None]
        c = mix(c, (12, 8, 5), step(0.16, 0.0, np.minimum(turn_, 1 - turn_)) * 0.95)
        return mix(c, (126, 88, 54), step(0.25, 0.05, np.abs(turn_ - 0.35)) * 0.35 * step(0.4, 0.6, fine)), None
    if m == "rope":
        return np.full((len(p), 3), (120, 100, 70), "f4"), None
    if m == "glove":
        c = np.asarray((58, 38, 26), "f4") * (0.6 + 0.7 * noise(p, 2.5, 25))[:, None]
        lame = (v * 4.2) % 1.0
        plate = metal(p, edge, (86, 82, 78), 0.35, 26, (188, 182, 170))
        plate = mix(plate, (8, 7, 6), step(0.14, 0.02, np.minimum(lame, 1 - lame)))
        return mix(c, plate, step(0.05, 0.0, v - 0.86) * step(0.30, 0.42, np.abs(u - 0.0) if patch.wrap else u * 0 + 1)), None
    if m == "plate":
        c = metal(p, edge, (92, 88, 82), 0.35, 27, (196, 190, 178))
        c = mix(c, (10, 8, 7), step(0.05, 0.01, np.abs((v * 3.0) % 1.0 - 0.5) * 0.5) * 0.9)
        return mix(c, np.asarray(BLOOD), step(0.60, 0.68, noise(p, 0.9, 28) - dry) * 0.7), None
    if m == "cuff":
        c = metal(p, edge, (84, 80, 75), 0.45, 29, (196, 190, 178))
        hem = np.exp(-((v - 0.80) / 0.018) ** 2) + np.exp(-((v - 0.16) / 0.018) ** 2)
        c = mix(c, (16, 12, 9), np.clip(hem, 0, 1) * 0.9)
        band = step(0.80, 0.82, v) * step(0.98, 0.96, v)
        c = mix(c, metal(p, edge, (126, 82, 34), 0.25, 30, (222, 176, 96)), band)
        rv = np.hypot((u * 5 % 1 - 0.5) * 0.8, (v - 0.89) * 6)
        c = mix(c, (232, 196, 120), step(0.2, 0.12, rv)); c = mix(c, (20, 12, 6), step(0.07, 0, np.abs(rv - 0.27)) * 0.8)
        ridge = np.abs((u * 3) % 1 - 0.5)
        c = mix(c, (176, 170, 158), step(0.05, 0.02, ridge) * (v > 0.2) * (v < 0.76) * 0.5)
        wet = step(0.52, 0.62, noise(p * np.array([1, 1, 0.6]), 0.55, 33) - dry)
        return mix(c, np.asarray(BLOOD) * (0.7 + 0.7 * fine)[:, None], wet * 0.8), None
    if m == "sleeve":                                                                            # mail
        a, b = u * 13, v * patch.size[1] * 1.6
        a = a + 0.5 * (np.floor(b) % 2)
        r = np.hypot((a % 1) - 0.5, (b % 1) - 0.5)
        c = np.asarray((34, 31, 29), "f4") * (0.6 + 0.8 * noise(p, 1.0, 34))[:, None]
        return mix(c, (112, 104, 94), step(0.15, 0.04, np.abs(r - 0.36)) * (0.35 + 0.6 * fine)), None
    return np.full((len(p), 3), 90.0), None
