"""Where the chainsaw is in the player's view, and how it moves: poses for progs/v_saw.mdl."""
import numpy as np

import saw_mesh as sm
from saw_mesh import V, unit


def rot(axis, deg):
    a = np.radians(deg)
    x, y, z = unit(axis)
    K = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + np.sin(a) * K + (1 - np.cos(a)) * K @ K


# Placement in the view: x forward, y left, z up, the eye at 0 0 0.
SCALE = 1.0
YAW, PITCH, ROLL = 30.0, 17.5, 27.0         # to the left, nose up, top to the right
ROOT = V(23.0, -5.0, -7.4)                  # where the bar's root sits


def turn(yaw=0.0, pitch=0.0, roll=0.0):
    return rot(V(0, 0, 1), YAW + yaw) @ rot(V(0, 1, 0), -(PITCH + pitch)) @ rot(V(1, 0, 0), ROLL + roll)


seen = lambda *a: turn().T @ V(*a)          # a direction in the player's view, told in saw space

LEFT = dict(at=V(-1.98, 5.0, 2.0), axis=V(0.1, 0.2, 1.0), back=seen(-0.9, 0.55, 0.35), arm=seen(-0.62, 0.42, -0.85), bone="lhand", share="hand", mirror=1)
RIGHT = dict(at=V(-13.6, 0.0, 2.5), axis=V(1.0, 0, -0.25), back=V(0, -0.75, 0.9), arm=seen(-0.6, -0.55, -0.6), bone="rhand", share="rhand", fine=False)
ARM = 15.0


def place(p, shift=V(0, 0, 0), yaw=0.0, pitch=0.0, roll=0.0):
    """Saw space to view space, with a small extra movement on top."""
    return (p * SCALE) @ turn(yaw, pitch, roll).T + ROOT + shift


def build(detail=True, hands=True):
    m = sm.build(detail, hands)
    if hands:
        sm.hand(m, **LEFT)
        sm.hand(m, **RIGHT)
    return m


def smooth(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def swing(g, move):
    """Move the left hand and turn the arm with it, so that the elbow stays where it was."""
    at, arm = LEFT["at"], unit(LEFT["arm"]) * ARM
    a, b = unit(arm), unit(arm - move)
    c = np.cross(a, b)
    if np.linalg.norm(c) < 1e-6:
        return g + move
    R = rot(c, np.degrees(np.arccos(np.clip(a @ b, -1, 1))))
    return (g - at) @ R.T + at + move


def deform(m, chain=0.0, pull=0.0, cord=0.0):
    """Saw-space points of all patches. chain: teeth moved on; pull: left hand off the hoop towards the starter; cord: rope drawn out."""
    out = []
    grip0 = sm.CORD0 + V(0, 0.75, 0)
    away = V(-4.5, 2.5, 4.5) * cord                      # the way the rope is pulled
    hand = (grip0 + away - LEFT["at"]) * pull
    for p in m.patches:
        g = p.grid
        if p.bone.startswith("tooth"):
            g = sm.tooth(int(p.bone[5:]), chain)[None]
        elif p.bone == "lhand":
            g = g + hand if not pull else swing(g, hand)
        elif p.bone == "grip":
            g = g + away
        elif p.bone == "cord":
            g = g + away * np.linspace(0, 1, g.shape[0])[:, None, None] if g.shape[0] > 1 else g
        out.append(g)
    return out


def frames():
    """[(name, seconds per pose, [parameters of each pose])]. See the frame list in qc/chainsaw.qc."""
    rnd = np.random.default_rng(7)
    out = []
    # 0: idle. The engine lopes: one tooth creeps round per loop, every fourth pulse kicks.
    n, poses = 12, []
    for i in range(n):
        a = 2 * np.pi * i / n
        kick = (1.0, 0.25, -0.5)[i % 3] * (1.5 if i in (0, 6) else 1)
        poses.append(dict(chain=i / n, shift=V(0, 0.05 * np.sin(4 * a), 0.12 * kick), pitch=0.28 * kick, roll=0.75 * (1 if i % 2 else -1) * abs(kick)))
    out.append(("idle", 0.05, poses))
    # 1 - 6: the left hand goes to the starter, tears at it twice, and the engine jumps awake
    start = [dict(pull=0.55, cord=0.0, roll=6, pitch=-3, shift=V(-1, 0.3, -1.4)), dict(pull=1.0, cord=0.0, roll=11, pitch=-5, shift=V(-1.4, 0.6, -1.9)),
             dict(pull=1.0, cord=1.0, roll=16, pitch=-2, yaw=-4, shift=V(-1.0, 0.0, -1.2)), dict(pull=1.0, cord=0.15, roll=9, pitch=-6, yaw=1, shift=V(-1.2, 0.6, -1.8)),
             dict(pull=1.0, cord=1.15, roll=17, pitch=4, yaw=-5, shift=V(-0.8, -0.2, -0.4)), dict(pull=0.35, cord=0.0, roll=-4, pitch=6, yaw=1, chain=0.4, shift=V(0.4, 0.2, 0.9))]
    for i, q in enumerate(start):
        out.append(("start%d" % (i + 1), 0.1, [q]))
    # 7 - 10: revving, thrust out; 11 - 14: under load, the nose dips and it bucks
    for name, count, push, amp, dip in (("rev", 4, 1.8, 0.16, 0.5), ("cut", 4, 3.4, 0.36, -2.0)):
        for i in range(count):
            poses = []
            for k in range(3):
                j = rnd.uniform(-1, 1, 6)
                wave = np.sin(2 * np.pi * (i + k / 3) / count)
                poses.append(dict(chain=k / 3, shift=V(push + 0.5 * wave * (2 if name == "cut" else 1), amp * j[0] - 0.4, amp * j[1] + 0.7 + 0.5 * wave * (name == "cut")),
                                  yaw=2.2 + 1.8 * amp * j[2], pitch=dip + 2.0 * amp * j[3] + wave * (1.6 if name == "cut" else 0.5), roll=5 * amp * j[4] + (4 * wave if name == "cut" else -3)))
            out.append((name + "%d_" % (i + 1), 1 / 30, poses))
    # 15 - 17: the trigger is let go
    for i, q in enumerate([dict(chain=0.3, shift=V(2.0, -0.4, -0.5), pitch=-3, roll=3, yaw=1.4), dict(chain=0.6, shift=V(0.8, -0.2, -0.9), pitch=-2.5, roll=3, yaw=0.6),
                           dict(chain=0.85, shift=V(0.1, 0, -0.35), pitch=-0.8, roll=-1)]):
        out.append(("down%d" % (i + 1), 0.1, [q]))
    # 18 - 21: for Qooked's own renderer. The saw stands still in them: pkg/cl/src/saw.blood moves it as one piece, as smoothly as the
    # screen allows, and blends these: the chain on its way over two teeth, the left hand half way to the starter, on it, and the rope drawn.
    out.append(("own_chain", 0.1, [dict(chain=k / 3) for k in range(7)]))
    out += [("own_reach", 0.1, [dict(pull=0.5)]), ("own_grip", 0.1, [dict(pull=1.0)]), ("own_drawn", 0.1, [dict(pull=1.0, cord=1.1)])]
    return out


def points(m, q):
    """All vertexes of one pose in view space, patch after patch."""
    q = dict(q)
    d = {k: q.pop(k) for k in ("chain", "pull", "cord") if k in q}
    return np.concatenate([place(g.reshape(-1, 3), **q) for g in deform(m, **d)]).astype("f4")


def faces(m):
    """Triangles (outward counter-clockwise), and for every vertex its place 0..1 in the patch's own rectangle."""
    tris, uv, owner, at = [], [], [], 0
    for k, p in enumerate(m.patches):
        r, c = p.grid.shape[:2]
        if p.tri is not None:
            t, st = p.tri
        else:
            i = np.arange(r * c).reshape(r, c)
            g = p.grid
            su = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=1), axis=2).max(0))])
            sv = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(g, axis=0), axis=2).max(1))])
            su = su / su[-1]
            if p.wrap:
                i = np.column_stack([i, i[:, 0]])
                su = 1 - np.abs(1 - 2 * np.arange(c) / c)
                su = su / su.max()
            a, b, d, e = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
            t = np.concatenate([np.column_stack([a, e, d]), np.column_stack([a, d, b])])
            for row in p.lids:
                o = np.arange(1, c - 1 - (not p.wrap))
                lid = np.column_stack([np.zeros_like(o), o, o + 1]) + row * c
                t = np.concatenate([t, lid if row == 0 else lid[:, ::-1]])
            S, T = np.meshgrid(su, sv / sv[-1])
            st = np.column_stack([S.ravel(), T.ravel()])
        tris.append(np.asarray(t) + at); uv.append(st); owner += [k] * len(t)
        at += r * c
    return np.concatenate(tris).astype(int), np.concatenate(uv), np.array(owner)
