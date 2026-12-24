"""The chainsaw's shape, in its own space: x along the bar to the tip, y left, z up, the bar's root at 0 0 0."""
import numpy as np

V = lambda *a: np.array(a, "f8")
unit = lambda v: np.asarray(v, "f8") / max(np.linalg.norm(v), 1e-12)


class Patch:
    """A grid of points, rows x columns, with a place of its own in the skin."""

    def __init__(self, grid, mat, bone, size, share, tri=None, smooth=False):
        self.grid, self.mat, self.bone, self.size, self.share, self.tri, self.smooth = grid, mat, bone, size, share, tri, smooth
        self.rect = None
        self.wrap = False       # columns close into a tube; the skin runs round one half and mirrored back
        self.lids = []          # rows closed by a lid that takes its colours from the rim


class Mesh:
    def __init__(self):
        self.patches = []

    def grid(self, pts, mat, bone="saw", out=None, density=1.0, share=None, smooth=False, wrap=False):
        """out: a point inside the shape for tubes, or a direction for sheets given as ("dir", v)."""
        g = np.asarray(pts, "f8")
        a, b = g[1:, :-1] - g[:-1, :-1], g[:-1, 1:] - g[:-1, :-1]
        a2, b2 = g[1:, 1:] - g[:-1, 1:], g[1:, 1:] - g[1:, :-1]
        n = np.cross(a, b) + np.cross(a2, b2)
        mid = (g[1:, 1:] + g[:-1, :-1]) / 2
        if isinstance(out, tuple):
            s = (n @ np.asarray(out[1])).sum()
        else:
            s = (n * (mid - g[:, :-1].mean(1)[:-1, None] / 2 - g[:, :-1].mean(1)[1:, None] / 2)).sum()
        if s < 0:
            g = g[:, ::-1]
        wide = np.linalg.norm(np.diff(g, axis=1), axis=2).sum(1).max()
        high = np.linalg.norm(np.diff(g, axis=0), axis=2).sum(0).max()
        if wrap:
            g, wide = g[:, :-1], wide / 2
        p = Patch(g, mat, bone, (wide * density, high * density) if np.isscalar(density) else (wide * density[0], high * density[1]), share, smooth=smooth)
        p.wrap = wrap
        self.patches.append(p)
        return p

    def cap(self, pts, mat, direction, bone="saw", density=1.0, share=None, centre=None):
        """A flat, convex lid. centre: height of a middle point, which makes it a cone."""
        p = np.asarray(pts, "f8")
        n = np.cross(p[1] - p[0], p[2] - p[0])
        if n @ np.asarray(direction) < 0:
            p = p[::-1]
        d = unit(direction)
        u = unit(np.cross(d, V(0, 0, 1) if abs(d[2]) < 0.9 else V(1, 0, 0)))
        w = np.cross(d, u)
        st = np.column_stack([p @ u, -(p @ w)])
        size = np.ptp(st, axis=0)
        k = len(p)
        if centre is None:
            tri = [[0, i, i + 1] for i in range(1, k - 1)]
        else:
            c = p.mean(0) + d * centre
            p = np.vstack([p, c]); st = np.vstack([st, st.mean(0)])
            tri = [[k, i, (i + 1) % k] for i in range(k)]
        q = Patch(p[None], mat, bone, tuple(size * density), share, (np.array(tri), (st - st.min(0)) / np.maximum(size, 1e-9)))
        self.patches.append(q)
        return q

    def tube(self, path, radius, mat, sides=6, bone="saw", density=1.0, share=None, ends=(False, False), flat=1.0, up=V(0, 0, 1),
             turn=0.0, smooth=True):
        path = np.asarray(path, "f8")
        radius = np.broadcast_to(np.asarray(radius, "f8"), len(path))
        t = np.gradient(path, axis=0)
        t /= np.linalg.norm(t, axis=1, keepdims=True)
        u = unit(np.cross(up, t[0])) if abs(up @ t[0]) < 0.98 else unit(np.cross(V(1, 0, 0), t[0]))
        rings = []
        for i in range(len(path)):
            u = unit(u - t[i] * (u @ t[i]))
            w = np.cross(t[i], u)
            a = np.arange(sides + 1) * 2 * np.pi / sides + turn
            rings.append(path[i] + radius[i] * (np.cos(a)[:, None] * u + np.sin(a)[:, None] * w * flat))
        g = self.grid(rings, mat, bone, density=density, share=share, smooth=smooth, wrap=True)
        g.lids = [i for i, e in ((0, ends[0]), (len(path) - 1, ends[1])) if e is True]
        for e, r, d in ((ends[0], rings[0], -t[0]), (ends[1], rings[-1], t[-1])):
            if isinstance(e, str):
                self.cap(r[:-1], e, d, bone, density, share and share + "cap")
        return g

    def lathe(self, base, axis, profile, mat, sides, bone="saw", density=1.0, share=None, turn=0.0, cap=None, smooth=True, side=None):
        """profile: (distance along the axis, radius) pairs."""
        axis = unit(axis)
        u = unit(np.cross(axis, V(1, 0, 0) if side is None else side))
        w = np.cross(axis, u)
        a = np.arange(sides + 1) * 2 * np.pi / sides + turn
        ring = np.cos(a)[:, None] * u + np.sin(a)[:, None] * w
        rings = [np.asarray(base) + axis * h + ring * r for h, r in profile]
        self.grid(rings, mat, bone, density=density, share=share, smooth=smooth, wrap=True)
        if cap:
            self.cap(rings[-1][:-1], cap, axis, bone, density, share and share + "cap", centre=0.12 * profile[-1][1])


# ---------------------------------------------------------------- the bar and its chain

BAR_L, BAR_H, NOSE = 26.0, 3.7, 3.7


def loop(s):
    """Point and outward direction at length s along the chain: out over the top, round the nose, back below."""
    s = np.asarray(s, "f8")
    arc = np.pi * NOSE
    top, nose = s < BAR_L, (s >= BAR_L) & (s < BAR_L + arc)
    a = (s - BAR_L) / NOSE
    x = np.where(top, s, np.where(nose, BAR_L + NOSE * np.sin(a), BAR_L - (s - BAR_L - arc)))
    z = np.where(top, BAR_H, np.where(nose, NOSE * np.cos(a), -BAR_H))
    nx, nz = np.where(nose, np.sin(a), 0.0), np.where(top, 1.0, np.where(nose, np.cos(a), -1.0))
    return x, z, nx, nz


LOOP_L = 2 * BAR_L + np.pi * NOSE
TEETH = 22                  # that one sees
HIDDEN = 2
PITCH = (LOOP_L + 1.0) / TEETH


def tooth(i, phase):
    """Four corners of tooth i; phase 0..2 moves the chain by two teeth, and then it looks as at the start: teeth lean left and
    right in turn. The first and the last two hide in the housing; there they shrink to nothing."""
    s = -0.5 + (i - HIDDEN + phase) * PITCH
    ramp = lambda x: float(np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1)))
    k = ramp((s + 2.2) / 2.4) * ramp((LOOP_L + 2.2 - s) / 2.4)
    x0, z0, nx, nz = (float(v) for v in loop(s))
    t, n = V(nz, 0, -nx), V(nx, 0, nz)
    lean = 0.42 if i % 2 else -0.42
    c = V(x0, 0, z0)
    at = lambda along, up, y: c + (t * along + n * up + V(0, y, 0)) * k
    return np.array([at(-1.0, 0.3, 0.62), at(-1.0, 0.3, -0.62), at(0.95, 0.3, -lean), at(0.8, 1.8, lean)])


def bar(m, detail):
    xs = [-1.0, 8, 17, BAR_L]
    top = [(x, BAR_H - 0.1) for x in xs]
    arcs = np.linspace(0, np.pi / 2, 4 if detail else 3)[1:]
    top += [(BAR_L + (NOSE - 0.1) * np.sin(a), max((NOSE - 0.1) * np.cos(a), 0.02)) for a in arcs]
    for side, share in ((1, None), (-1, None if detail else "bar")):
        y = 0.38 * side
        m.grid([[V(x, y, z) for x, z in top], [V(x, y, -z) for x, z in top]], "bar", out=("dir", V(0, side, 0)),
               density=1.25 if side > 0 else 0.3, share=share)
    n_nose = 6 if detail else 5
    ss = np.concatenate([np.linspace(-1, BAR_L, 3), BAR_L + np.pi * NOSE * np.arange(1, n_nose) / n_nose,
                         np.linspace(LOOP_L - BAR_L, LOOP_L + 1, 3)])
    x, z, nx, nz = loop(ss)
    rings = [[V(x[i] + nx[i] * r, y, z[i] + nz[i] * r) for r, y in ((-0.55, 0.72), (0.38, 0.72), (0.38, -0.72), (-0.55, -0.72))]
             for i in range(len(ss))]
    m.grid(np.swapaxes(np.array(rings), 0, 1), "chain", out=("dir", V(0, 0, 0)), density=(0.5, 1.1))
    # the sum of the directions of a closed loop says nothing: turn it by hand
    p = m.patches[-1]
    g = p.grid
    n = np.cross(g[2, 0] - g[1, 0], g[1, 1] - g[1, 0])
    if n @ V(0, 0, 1) < 0:
        p.grid = g[:, ::-1]
    for i in range(TEETH + HIDDEN if detail else 0):
        t = tooth(i, 1)
        spike(m, t[:3], t[3], loop_dir(i), "tooth%d" % i)


def spike(m, base, tip, up, bone="saw"):
    """A pyramid without its floor."""
    k = len(base)
    q = m.cap(base, "tooth", up, bone, density=2.2, share="tooth")
    t = np.vstack([base, tip])
    c = np.mean(base, axis=0) * 0.6 + np.asarray(tip) * 0.4
    tri = []
    for i in range(k):
        f = [k, i, (i + 1) % k]
        n = np.cross(t[f[1]] - t[f[0]], t[f[2]] - t[f[0]])
        tri.append(f if n @ (t[f].mean(0) - c) > 0 else f[::-1])
    q.grid, q.tri = t[None], (np.array(tri), np.array([[0.05, 0.95], [0.5, 0.95], [0.95, 0.95], [0.5, 0.95]][:k] + [[0.5, 0.05]]))


def loop_dir(i):
    _, _, nx, nz = loop(-0.5 + (i - HIDDEN + 1) * PITCH)
    return V(float(nx), 0, float(nz))


# ---------------------------------------------------------------- engine and housing

def housing(m, detail):
    # eight-sided crankcase, narrow at the bar, with a shoulder
    def ring(x, w, h, c, dz=0.0):
        return [V(x, y, z + dz) for y, z in ((w, h - c), (w, -h + c), (w - c, -h), (-w + c, -h), (-w, -h + c), (-w, h - c), (-w + c, h), (w - c, h), (w, h - c))]
    rings = [ring(1.6, 1.0, 2.0, 0.5), ring(0.6, 2.3, 3.4, 0.8), ring(-0.8, 2.9, 3.7, 0.9), ring(-9.0, 2.9, 3.6, 0.9, -0.1),
             ring(-11.2, 2.3, 2.7, 0.8, -0.1)]
    m.grid(rings, "iron", density=0.95)
    m.patches[-1].lids = [0]
    m.cap(rings[-1][:-1], "iron", V(-1, 0, 0), density=0.9)
    # bumper spikes beside the bar, to dig in with
    for side in (1, -1):
        for z in (1.7, -2.0):
            a = V(1.0, 1.75 * side, z)
            b = [a + V(-0.6, 0.55, 0.6), a + V(-0.6, 0.55, -0.6), a + V(-0.6, -0.55, -0.6), a + V(-0.6, -0.55, 0.6)]
            spike(m, b, a + V(3.0, 0.1 * side, 0.55), V(1, 0, 0))
    # clutch cover with the emblem, on the side the player sees
    prof = [(0, 3.0), (0.9, 3.0), (1.35, 2.45)] if detail else [(0, 3.0), (1.1, 2.7)]
    m.lathe(V(-4.6, 2.8, -0.2), V(0, 1, 0), prof, "bronze", 12 if detail else 8, cap="emblem", smooth=False)
    m.lathe(V(-4.6, -2.8, -0.2), V(0, -1, 0), [(0, 2.8), (0.8, 2.3)], "iron", 8, cap="iron", density=0.5, smooth=False)


def engine(m, detail):
    sides = 8 if detail else 6
    fins = 4 if detail else 2
    for side in (1, -1):
        axis = unit(V(-0.10, 0.52 * side, 1))
        base = V(-4.9, 1.0 * side, 2.7)
        prof = []
        step = 3.4 / fins
        for i in range(fins):
            prof += [(0.45 + i * step, 2.15), (0.45 + (i + 0.55) * step, 1.5)]
        prof += [(4.1, 1.75), (4.9, 1.6)]
        m.lathe(base, axis, prof, "fins", sides, share="cylinder", cap="head", smooth=False, density=1.1, side=V(1, 0, 0))
        # exhaust stack: out of the cylinder, back and up, flared, glowing inside
        p0 = base + axis * 2.9 + V(-1.4, 1.0 * side, 0)
        path = [p0, p0 + V(-1.5, 0.9 * side, -0.1), p0 + V(-3.0, 1.2 * side, 0.3), p0 + V(-4.4, 1.2 * side + 0.5, 1.4), p0 + V(-5.3, 1.2 * side + 1.8, 3.0)]
        r = [0.74, 0.74, 0.76, 0.82, 0.98]
        if not detail:
            path, r = path[::2], r[::2]
        m.tube(path, r, "pipe", 8 if detail else 5, share="pipe", density=1.7)
        t = unit(path[-1] - path[-2])
        p = path[-1] - t * 0.35
        u = unit(np.cross(t, V(0, 1, 0))); w = np.cross(t, u)
        k = 8 if detail else 5
        m.cap([p + 0.90 * (np.cos(a) * u + np.sin(a) * w) for a in np.arange(k) * 2 * np.pi / k], "glow", t, share="glow", density=1.6)
    # carburettor and fuel tank between and behind the cylinders
    m.tube([V(-7.3, 0, 3.0), V(-7.3, 0, 5.3)], [1.25, 1.05], "bronze", 5, ends=(False, "iron"), density=0.9, smooth=False)
    m.tube([V(-8.0, 0, 3.4), V(-9.0, 0, 4.0), V(-11.4, 0, 3.6), V(-12.2, 0, 2.6)], [1.1, 1.7, 1.6, 0.8], "tank", 8 if detail else 6, flat=0.8,
           ends=(True, True), density=0.9)


def handles(m, detail):
    s = 6 if detail else 5
    # front handle: a hoop over the engine's front
    hoop = [V(-1.6, 3.0, -1.9), V(-1.9, 4.8, 0.2), V(-2.0, 5.1, 3.2), V(-1.7, 3.9, 6.0), V(-1.3, 1.3, 7.3), V(-1.3, -1.6, 7.2), V(-1.5, -4.0, 5.4),
            V(-1.7, -4.5, 1.8), V(-1.6, -3.0, -1.4)]
    if not detail:
        hoop = hoop[::2]
    m.tube(hoop, 0.62, "leather", s, density=0.9)
    rear = [V(-10.6, 0, 1.9), V(-13.4, 0, 2.6), V(-16.4, 0, 1.4), V(-17.4, 0, -1.2), V(-15.4, 0, -3.0), V(-10.8, 0, -2.4)]
    if not detail:
        rear = rear[:1] + rear[2:4] + rear[5:]
    m.tube(rear, 0.78, "leather", 5, density=0.8)


CORD0 = V(-4.6, 4.0, 2.4)


def cord(m):
    """The starter: a short grip on a rope that is only seen when it is pulled."""
    m.tube([CORD0 + V(0, 0.1, 0), CORD0 + V(-0.05, 0.6, 0.1)], 0.16, "rope", 3, bone="cord", density=1.0)
    m.tube([CORD0 + V(-1.1, 0.75, 0), CORD0 + V(1.1, 0.75, 0)], 0.42, "bronze", 5, bone="grip", ends=(True, True), density=1.0)


# ---------------------------------------------------------------- hands

def hand(m, at, axis, back, arm, bone, share, mirror=1, arm_len=13.0, fine=True):
    """A gauntlet closed around a bar. axis: along the bar; back: from the bar to the back of the hand; arm: to the elbow."""
    y = unit(axis) * mirror
    x = -unit(np.asarray(back) - y * (np.asarray(back) @ y))
    z = np.cross(x, y) * mirror
    P = lambda a, b, c: np.asarray(at) + x * a + y * b + z * c
    for i in range(4):
        w = (i - 1.5) * 1.12
        k = 1 - 0.06 * abs(i - 1.3)
        path = [P(-1.35, w, 1.15), P(0.2, w, 1.75 * k), P(1.55 * k, w, 0.85), P(1.45 * k, w, -0.75)]
        thick = [0.66, 0.64, 0.58, 0.45]
        if not fine:
            path, thick = path[:3], thick[:3]
        m.tube(path, thick, "glove", 4, bone, share=share + "finger", up=y, turn=np.pi / 4, ends=(False, True), density=1.2)
        if not fine:
            continue
        # a stud on every knuckle
        c = P(-0.75, w, 1.95)
        spike(m, [c + x * .5, c + y * .5 - x * .3, c - y * .5 - x * .3], c + z * 0.75, z, bone)
    m.tube([P(-1.6, 1.9, 0.1), P(-0.4, 2.55, -1.0), P(0.9, 2.0, -1.55), P(1.7, 1.2, -1.2)], [0.75, 0.68, 0.6, 0.42], "glove", 4, bone, up=z,
           turn=np.pi / 4, ends=(False, True), share=share + "thumb", density=1.1)
    a = unit(arm)
    palm, wrist = P(-1.0, 0, 0.35), P(-2.2, 0, 0.1) + a * 2.6
    side = unit(y - a * (y @ a)); up = np.cross(a, side)
    def ring(c, w, h, k=8 if fine else 6):
        t = np.arange(k + 1) * 2 * np.pi / k + np.pi / k
        return c + np.cos(t)[:, None] * side * w + np.sin(t)[:, None] * up * h
    m.grid([ring(palm + a * 0.1, 2.35, 1.35), ring(palm + a * 1.5, 2.2, 1.3), ring(wrist, 1.45, 1.2)], "plate", bone, share=share + "back", density=1.1,
           smooth=True, wrap=True)
    m.grid([ring(wrist - a * 0.5, 1.55, 1.35), ring(wrist + a * 0.4, 1.9, 1.7), ring(wrist + a * 4.6, 2.75, 2.45), ring(wrist + a * 4.7, 2.3, 2.0)],
           "cuff", bone, share=share + "cuff", density=1.0, smooth=True, wrap=True)
    m.grid([ring(wrist + a * 4.4, 2.1, 1.9), ring(wrist + a * arm_len, 2.7, 2.5)], "sleeve", bone, share=share + "sleeve", density=0.6, smooth=True, wrap=True)


def build(detail=True, hands=True):
    m = Mesh()
    bar(m, detail)
    housing(m, detail)
    engine(m, detail)
    handles(m, detail)
    if hands:
        cord(m)
    return m
