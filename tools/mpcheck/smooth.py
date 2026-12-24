#!/usr/bin/env python3
"""How evenly every client of the "line" games showed the players, one beside the other:  smooth.py FOLDER [game ...]
For each player: moving frames, share of jumps, mean and largest distance from an even motion in units."""
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import check  # noqa: E402

folder = sys.argv[1]
for game in sys.argv[2:] or sorted(x for x in os.listdir(folder) if x.startswith("line-")):
    for i in range(16):
        path = f"{folder}/{game}/client{i}.report"
        if not os.path.exists(path):
            break
        maps, frames = check.read(path)
        if not frames or not maps or not maps[-1].own:
            continue
        kind = "q" if "Qooked Initialized" in open(f"{folder}/{game}/client{i}.log", encoding="latin-1").read() else "c"
        shown = check.smoothness(frames, maps[-1].own[-1][1][0])
        print(f"{game:14} client{i} {kind}  " + "  ".join(f"{e}: {n} {100 * s:.1f}% {a:.2f} {w:.0f}" for e, (n, s, a, w) in sorted(shown.items(), key=str)))
