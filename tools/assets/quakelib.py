"""Quake's file formats and a small software renderer, for the scripts that make Qooked's own assets."""
import struct
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "data"
OUT = ROOT / "assets" / "qooked"


def palette():
    """256 x 3, 0..255. LibreQuake's palette has the values every Quake engine expects."""
    return np.frombuffer((DATA / "gfx/palette.lmp").read_bytes(), np.uint8).reshape(256, 3).astype("f4")


def _lab(rgb):
    """Oklab, so that "nearest colour" agrees with the eye."""
    c = np.asarray(rgb, "f4") / 255
    c = np.where(c > 0.04045, ((c + 0.055) / 1.055) ** 2.4, c / 12.92)
    lms = c @ np.array([[0.4122214708, 0.2119034982, 0.0883024619], [0.5363325363, 0.6806995451, 0.2817188376],
                        [0.0514459929, 0.1073969566, 0.6299787005]], "f4")
    return np.cbrt(lms) @ np.array([[0.2104542553, 1.9779984951, 0.0259040371], [0.7936177850, -2.4285922050, 0.7827717662],
                                    [-0.0040720468, 0.4505937099, -0.8086757660]], "f4")


BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]], "f4") / 16 - 0.47


def quantise(rgb, colours, dither=5.0):
    """Picture h x w x 3 (0..255) to palette numbers, using only the given ones."""
    pal = palette()
    colours = np.asarray(colours)
    h, w = rgb.shape[:2]
    d = np.tile(BAYER, (h // 4 + 1, w // 4 + 1))[:h, :w, None] * dither
    px = _lab(np.clip(rgb + d, 0, 255).reshape(-1, 3))
    ref = _lab(pal[colours])
    out = np.empty(len(px), np.uint8)
    for i in range(0, len(px), 20000):
        dist = ((px[i:i + 20000, None] - ref[None]) ** 2 * np.array([1.0, 1.6, 1.6], "f4")).sum(2)
        out[i:i + 20000] = colours[dist.argmin(1)]
    return out.reshape(h, w)


def anorms():
    """The 162 normals of MDL files, rebuilt: an icosphere split twice, in the order of anorms.h."""
    text = (ROOT / "tools/assets/anorms.txt").read_text().split()
    return np.array(text, "f4").reshape(162, 3)


def vertex_normals(pos, tris):
    n = np.zeros_like(pos)
    fn = np.cross(pos[tris[:, 1]] - pos[tris[:, 0]], pos[tris[:, 2]] - pos[tris[:, 0]])
    for k in range(3):
        np.add.at(n, tris[:, k], fn)
    return n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)


def write_mdl(path, skins, st, tris, frames, flags=0, skin_interval=0.1, single_skins=False):
    """Write an MDL 6.

    skins   list of h x w uint8 pictures: one is a plain skin, several are one group that plays by itself,
            or with single_skins as many plain skins
    st      n x 2 ints; every vertex has one place in the skin, so seams double their vertexes
    tris    m x 3, clockwise seen from outside (Quake's way round)
    frames  list of (name, interval, [(positions n x 3, normals n x 3), ...]); one pose is a plain frame
    """
    allpos = np.concatenate([p for _, _, poses in frames for p, _ in poses])
    lo, hi = allpos.min(0), allpos.max(0)
    scale = np.maximum((hi - lo) / 255, 1e-6)
    h, w = skins[0].shape
    size = np.linalg.norm(allpos[tris[:, 1]] - allpos[tris[:, 0]], axis=1).mean() if len(tris) else 1
    an = anorms()
    f = bytearray(struct.pack("<4si3f3ff3f8if", b"IDPO", 6, *scale, *lo, np.linalg.norm(allpos, axis=1).max(), 0, 0, 0,
                              len(skins) if single_skins else 1, w, h, len(st), len(tris), len(frames), 0, flags, size))
    if len(skins) == 1 or single_skins:
        for s in skins:
            f += struct.pack("<i", 0) + s.tobytes()
    else:
        f += struct.pack("<2i", 1, len(skins)) + struct.pack("<%df" % len(skins), *[skin_interval * (i + 1) for i in range(len(skins))])
        for s in skins:
            f += s.tobytes()
    f += np.column_stack([np.zeros(len(st)), st]).astype("<i4").tobytes()
    f += np.column_stack([np.ones(len(tris)), tris]).astype("<i4").tobytes()

    def pose(name, p, n):
        v = np.clip(np.rint((p - lo) / scale), 0, 255).astype(np.uint8)
        idx = (n @ an.T).argmax(1).astype(np.uint8)
        box = bytes([*v.min(0), 0, *v.max(0), 0])
        return box, box + name.encode().ljust(16, b"\0") + np.column_stack([v, idx]).tobytes(), v
    for name, interval, poses in frames:
        if len(poses) == 1:
            f += struct.pack("<i", 0) + pose(name, *poses[0])[1]
        else:
            made = [pose("%s%d" % (name, i + 1), *q) for i, q in enumerate(poses)]
            vs = np.concatenate([m[2] for m in made])
            f += struct.pack("<2i", 1, len(poses)) + bytes([*vs.min(0), 0, *vs.max(0), 0])
            f += struct.pack("<%df" % len(poses), *[interval * (i + 1) for i in range(len(poses))])
            for m in made:
                f += m[1]
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_bytes(f)


class Mdl:
    """Just enough of a reader to look at a model."""

    def __init__(self, path):
        d = Path(path).read_bytes()
        h = struct.unpack_from("<4si3f3ff3f8if", d)
        assert h[0] == b"IDPO" and h[1] == 6
        self.scale, self.lo = np.array(h[2:5]), np.array(h[5:8])
        ns, self.w, self.h, nv, nt, nf = h[12:18]
        at = 84
        self.skins = []
        for _ in range(ns):
            kind, = struct.unpack_from("<i", d, at); at += 4
            n = 1
            if kind:
                n, = struct.unpack_from("<i", d, at); at += 4 + 4 * n
            for _ in range(n):
                self.skins.append(np.frombuffer(d, np.uint8, self.w * self.h, at).reshape(self.h, self.w)); at += self.w * self.h
        st = np.frombuffer(d, "<i4", nv * 3, at).reshape(-1, 3); at += 12 * nv
        tr = np.frombuffer(d, "<i4", nt * 4, at).reshape(-1, 4); at += 16 * nt
        self.tris = tr[:, 1:]
        uv = st[self.tris][:, :, 1:].astype("f4")
        back = (tr[:, :1] == 0) & (st[self.tris][:, :, 0] != 0)
        uv[:, :, 0] += back * (self.w // 2)
        self.uv = uv + 0.5
        self.frames = []
        for _ in range(nf):
            kind, = struct.unpack_from("<i", d, at); at += 4
            n = 1
            if kind:
                n, = struct.unpack_from("<i", d, at); at += 12 + 4 * n
            poses = []
            for _ in range(n):
                v = np.frombuffer(d, np.uint8, nv * 4, at + 24).reshape(-1, 4); at += 24 + 4 * nv
                poses.append((v[:, :3] * self.scale + self.lo).astype("f4"))
            self.frames.append(poses)
        self.size = at


def raster(size, screen, attrs, tris, depth=None, cull=True):
    """Fill triangles. screen: n x 3 (x, y, 1/z); attrs: per corner m x 3 x k, perspective correct.
    Returns the depth picture (1/z) and k channels. Clockwise on the screen (y down) is the front."""
    w, h = size
    zbuf = np.zeros((h, w), "f4") if depth is None else depth
    out = np.zeros((h, w, attrs.shape[2]), "f4")
    for t, (a, b, c) in enumerate(tris):
        p = screen[[a, b, c]]
        area = (p[1, 0] - p[0, 0]) * (p[2, 1] - p[0, 1]) - (p[2, 0] - p[0, 0]) * (p[1, 1] - p[0, 1])
        if abs(area) < 1e-9 or (cull and area < 0):
            continue
        x0, x1 = max(int(np.floor(p[:, 0].min() - 0.5)), 0), min(int(np.ceil(p[:, 0].max() + 0.5)), w)
        y0, y1 = max(int(np.floor(p[:, 1].min() - 0.5)), 0), min(int(np.ceil(p[:, 1].max() + 0.5)), h)
        if x0 >= x1 or y0 >= y1:
            continue
        X, Y = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
        w0 = ((p[1, 0] - X) * (p[2, 1] - Y) - (p[2, 0] - X) * (p[1, 1] - Y)) / area
        w1 = ((p[2, 0] - X) * (p[0, 1] - Y) - (p[0, 0] - X) * (p[2, 1] - Y)) / area
        w2 = 1 - w0 - w1
        iz = w0 * p[0, 2] + w1 * p[1, 2] + w2 * p[2, 2]
        z = zbuf[y0:y1, x0:x1]
        ok = (w0 >= 0) & (w1 >= 0) & (w2 >= 0) & (iz > z)
        if not ok.any():
            continue
        z[ok] = iz[ok]
        W = np.stack([w0 * p[0, 2], w1 * p[1, 2], w2 * p[2, 2]], -1)[ok] / iz[ok][:, None]
        out[y0:y1, x0:x1][ok] = W @ attrs[t]
    return zbuf, out


def view(size, pos, tris, uv, skin, fov_y=73.74, bg=None, light=(-0.35, 0.45, 0.82), lerp_light=0.55, scale=1):
    """The picture a player sees: eye at 0 0 0, looking along x, y to the left, z up. fov_y 73.74 is Quake's fov 90."""
    W, H = size[0] * scale, size[1] * scale
    f = H / 2 / np.tan(np.radians(fov_y) / 2)
    n = vertex_normals(pos, tris)
    n = -n                                      # Quake's triangles run clockwise
    shade = np.clip(lerp_light + 0.75 * (n @ (np.array(light) / np.linalg.norm(light))), 0.25, 1.5)
    corner = np.concatenate([uv, shade[tris][:, :, None]], 2).reshape(-1, 3)
    P = pos[tris].reshape(-1, 3)
    # clip at a near plane of 2 units
    verts, att, out = [], [], []
    for t in range(len(tris)):
        poly = [(P[3 * t + k], corner[3 * t + k]) for k in range(3)]
        if min(q[0][0] for q in poly) < 2:
            res = []
            for i in range(3):
                (p, a), (q, b) = poly[i], poly[(i + 1) % 3]
                if p[0] >= 2: res.append((p, a))
                if (p[0] >= 2) != (q[0] >= 2):
                    s = (2 - p[0]) / (q[0] - p[0]); res.append((p + (q - p) * s, a + (b - a) * s))
            poly = res
        for k in range(1, len(poly) - 1):
            out.append([len(verts), len(verts) + 1, len(verts) + 2])
            for q in (poly[0], poly[k], poly[k + 1]):
                verts.append(q[0]); att.append(q[1])
    V = np.array(verts, "f4"); A = np.array(att, "f4").reshape(-1, 3, 3); T = np.array(out)
    S = np.column_stack([W / 2 - V[:, 1] / V[:, 0] * f, H / 2 - V[:, 2] / V[:, 0] * f, 1 / V[:, 0]])
    z, img = raster((W, H), S, A, T)
    pal = palette()
    sh, sw = skin.shape
    idx = skin[np.clip(img[..., 1].astype(int), 0, sh - 1), np.clip(img[..., 0].astype(int), 0, sw - 1)]
    lit = np.where(idx >= 224, 1.0, img[..., 2])[..., None]
    rgb = np.clip(pal[idx] * lit, 0, 255)
    back = np.full((H, W, 3), 46, "f4") if bg is None else bg
    pic = np.where(z[..., None] > 0, rgb, back)
    if scale > 1:
        pic = pic.reshape(size[1], scale, size[0], scale, 3).mean((1, 3))
    return pic.astype(np.uint8)
