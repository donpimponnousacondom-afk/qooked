#!/usr/bin/env python3
"""Make the chainsaw's models: progs/v_saw.mdl (in the hands) and progs/g_saw.mdl (to pick up).

usage: make_saw.py [--preview FOLDER]      about a minute, run it through tools/heavy
Everything here is our own work; nothing comes from another game.
"""
import sys

import numpy as np
from PIL import Image

import saw_mesh as sm
import saw_pose as sp
import saw_skin as sk
from quakelib import OUT, ROOT, palette, vertex_normals, view, write_mdl

SKIN, G_SKIN = (512, 480), (256, 256)


def weapon():
    m = sp.build()
    tris, uv, _ = sp.faces(m)
    k = sk.pack(m, SKIN)
    print("v_saw: %d vertexes, %d triangles, %.1f pixels per unit" % (len(uv), len(tris), k))
    assert len(uv) <= 1024 and len(tris) <= 1500, "GLQuake takes 1024 vertexes"
    pics = sk.paint(m, k, SKIN)
    st = sk.skin_coords(m, uv)
    frames = [(name, dt, [(q, vertex_normals(q, tris)) for q in (sp.points(m, x) for x in poses)]) for name, dt, poses in sp.frames()]
    write_mdl(OUT / "progs/v_saw.mdl", pics, st, tris[:, ::-1], frames, single_skins=True)
    shader_facts(m)
    return m, tris, st, pics, frames


def shader_facts(m):
    """Where the chain lies in the skin, for shaders/saw.glsl, which lets it run."""
    p = next(p for p in m.patches if p.mat == "chain")
    x, y, w, h = p.rect
    assert not p.turned
    ahead = 1 if p.grid[0, 0, 2] > 0 else -1                # does the skin run with the chain, out over the top?
    link = (w - 1) * (sm.PITCH * 2 / 3) / (sm.LOOP_L + 2)
    (ROOT / "pkg/render/shaders/saw_skin.glsl").write_text(
        "// Made by tools/assets/make_saw.py: the chain in the skin of v_saw.mdl.\n"
        "#define SAW_CHAIN vec4(%.6f, %.6f, %.6f, %.6f)     // left, top, right, bottom\n"
        "#define SAW_LINK %.6f                              // one link, along u\n"
        "#define SAW_LINKS_PER_TOOTH 1.5\n" % (x / SKIN[0], (y - 0.5) / SKIN[1], (x + w) / SKIN[0], (y + h + 0.5) / SKIN[1], ahead * link / SKIN[0]))


def pickup():
    m = sm.build(detail=False, hands=False)
    tris, uv, _ = sp.faces(m)
    k = sk.pack(m, G_SKIN)
    print("g_saw: %d vertexes, %d triangles, %.1f pixels per unit" % (len(uv), len(tris), k))
    pics = sk.paint(m, k, G_SKIN, bloody=(0.0,))
    pos = np.concatenate([p.grid.reshape(-1, 3) for p in m.patches])
    hand = pos.astype("f4")                                 # the second frame: in the hands of other players, in the saw's own space
    pos = pos @ sp.rot([1, 0, 0], 22).T @ sp.rot([0, 1, 0], -12).T * 1.05 + np.array([-4.0, 0, 31.0])       # floats and turns like the others
    pos = pos.astype("f4")
    write_mdl(OUT / "progs/g_saw.mdl", pics, sk.skin_coords(m, uv), tris[:, ::-1], 
              [("saw", 0.1, [(pos, vertex_normals(pos, tris))]), ("hand", 0.1, [(hand, vertex_normals(hand, tris))])], flags=8)
    return tris, sk.skin_coords(m, uv), pics, pos


if __name__ == "__main__":
    pre = sys.argv[sys.argv.index("--preview") + 1] if "--preview" in sys.argv else None
    m, tris, st, pics, frames = weapon()
    gt, gst, gpics, gpos = pickup()
    if pre:
        pal = palette().astype(np.uint8)
        Image.fromarray(pal[pics[0]]).save(pre + "/skin.png"); Image.fromarray(pal[gpics[0]]).save(pre + "/gskin.png")
        shot = lambda f, k, size=(960, 540), fov=73.74, s=2, pic=0: view(size, frames[f][2][k][0], tris[:, ::-1], st[tris[:, ::-1]] + 0.5, pics[pic], fov, scale=s)
        Image.fromarray(shot(18, 0, (1280, 720))).save(pre + "/idle.png"); Image.fromarray(shot(18, 1, (1280, 720), pic=1)).save(pre + "/bloody.png")
        small = (480, 270)
        rows = [np.hstack([shot(f, min(k, len(frames[f][2]) - 1), small) for k, f in enumerate(r)]) for r in ((0, 1, 2), (3, 4, 5), (6, 8, 12), (15, 16, 17), (18, 20, 21))]
        Image.fromarray(np.vstack(rows)).save(pre + "/sheet.png")
        g = []
        for a in (60, 150, 240, 330):
            q = gpos @ sp.rot([0, 0, 1], a).T + np.array([62, 0, -34.0])
            g.append(view((480, 300), q.astype("f4"), gt[:, ::-1], gst[gt[:, ::-1]] + 0.5, gpics[0], 50, scale=2))
        Image.fromarray(np.vstack([np.hstack(g[:2]), np.hstack(g[2:])])).save(pre + "/pickup.png")
