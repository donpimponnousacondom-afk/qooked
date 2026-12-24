#!/usr/bin/env python3
"""Plays every script and every map of tools/parity/golden with Qooked and compares each frame with what the C program did.

    blood build qooked.headless.main --release -o build/headless
    tools/parity/check.py build/headless [-basedir FOLDER] [--jobs N] [--only NAME]

Prints one line per play, one for all maps, and ends with 1 if anything differs. docs/parity.md explains the traces.
"""
import argparse
import concurrent.futures
import gzip
import os
import struct
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
GOLD = os.path.join(HERE, "golden")
# C keeps the height of the eye for climbing stairs from the time before the map, so there the view rises 12 units in the first frames, and here
# it is up at once. In these frames of a map the eye may be higher than in C, by at most so much; everything else has to be the same.
KNOWN = {"lqdm11": (range(3, 14), 12.0)}
VIEW = "frame time signon x y z pitch yaw roll visible particles dlights styles blend stats gun seed".split()


def play(program, base, args, trace, extra=()):
    done = subprocess.run([program, "-basedir", base, "--parity", "--quiet", "--trace", trace, *args, *extra],
                          capture_output=True, text=True, timeout=240)
    if done.returncode != 0 or not os.path.exists(trace):
        return None, f"exit code {done.returncode} {(done.stdout + done.stderr)[-400:]}"
    with open(trace) as f:
        return f.read().splitlines(), ""


def split(lines, kinds):
    return [plain(l) for l in lines if l[:1] in kinds]


def plain(line):
    """The field `gun` ends with the number of static entities that C's renderer walked past; the port keeps those elsewhere."""
    if not line.startswith("C "):
        return line
    w = line.split(" ")
    w[16] = w[16].rsplit(":", 1)[0]
    return " ".join(w)


def compare(name, mine, gold):
    """What differs: (text for the table, whether all is the same)."""
    words, same = [], True
    for title, kinds in (("server", "MS"), ("sounds", "N")):
        a, b = split(mine, kinds), split(gold, kinds)
        wrong = sum(x != y for x, y in zip(a, b)) + abs(len(a) - len(b))
        same &= wrong == 0
        words.append(f"{title} {len(b) - wrong}/{len(b)}")
    a, b = split(mine, "C"), split(gold, "C")
    fields = {}
    for x, y in zip(a, b):
        if x != y:
            for i, (p, q) in enumerate(zip(x.split()[1:], y.split()[1:])):
                if p != q:
                    fields[VIEW[i]] = fields.get(VIEW[i], 0) + 1
    wrong = sum(x != y for x, y in zip(a, b)) + abs(len(a) - len(b))
    same &= wrong == 0
    words.append(f"view {len(b) - wrong}/{len(b)}" + (f" {fields}" if fields else ""))
    return f"{name:10} " + "  ".join(words), same


def height(hexes):
    return struct.unpack(">f", bytes.fromhex(hexes))[0]


def forgive(name, mine, gold):
    """The lines of C's view, with the height of our eye in those that KNOWN allows to differ."""
    frames, most = KNOWN.get(name, ((), 0.0))
    z = VIEW.index("z") + 1
    out = []
    for m, g in zip(mine, gold):
        a, b = m.split(" "), g.split(" ")
        if int(b[1]) in frames and 0.0 < height(a[z]) - height(b[z]) <= most:
            b[z] = a[z]
        out.append(" ".join(b))
    return out + gold[len(mine):]


def one_play(o, name):
    with open(os.path.join(GOLD, "plays", name, "args.txt")) as f:
        words = f.read().split()
    args = []
    for key, value in zip(words[::2], words[1::2]):
        if key != "-detail":
            args += ["-" + key, value]
    with tempfile.TemporaryDirectory(dir=o.scratch) as d:
        args += ["--script", os.path.join(HERE, "scripts", name + ".txt"), "--save-dir", os.path.join(d, "game")]
        os.mkdir(os.path.join(d, "game"))
        mine, why = play(o.program, o.basedir, args, os.path.join(d, "trace.txt"))
    if mine is None:
        return f"{name:10} did not run: {why}", False
    with gzip.open(os.path.join(GOLD, "plays", name, "trace.txt.gz"), "rt") as f:
        return compare(name, mine, f.read().splitlines())


def one_map(o, line):
    name = line.split()[0]
    with tempfile.TemporaryDirectory(dir=o.scratch) as d:
        mine, why = play(o.program, o.basedir, ["--map", name, "--frames", "200"], os.path.join(d, "trace.txt"))
    if mine is None:
        return name, f"did not run: {why}"
    with gzip.open(os.path.join(GOLD, "maps", name + ".trace.txt.gz"), "rt") as f:
        gold = f.read().splitlines()
    wrong = [t for t, k in (("server", "MS"), ("sounds", "N")) if split(mine, k) != split(gold, k)]
    view = split(mine, "C")
    return name, ", ".join(wrong + ["view"] * (view != forgive(name, view, split(gold, "C"))))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("program")
    p.add_argument("-basedir", default=None)
    p.add_argument("--jobs", type=int, default=6)
    p.add_argument("--only", default="")
    o = p.parse_args()
    with open(os.path.join(GOLD, "maps", "table.txt")) as f:
        names = os.listdir(os.path.join(GOLD, "plays")) + [l for l in f if not l.startswith("#")]
    if not any(o.only in n for n in names):
        p.error(f"no play and no map has {o.only!r} in its name")
    o.program = os.path.abspath(o.program)
    root = os.path.dirname(os.path.dirname(HERE))
    o.basedir = o.basedir or os.path.join(os.path.dirname(os.path.realpath(os.path.join(root, "data"))), "full")
    o.scratch = os.path.join(root, "build")
    os.makedirs(o.scratch, exist_ok=True)
    good = True
    with concurrent.futures.ThreadPoolExecutor(o.jobs) as pool:
        plays = [n for n in sorted(os.listdir(os.path.join(GOLD, "plays"))) if o.only in n]
        for text, same in pool.map(lambda n: one_play(o, n), plays):
            print(text)
            good &= same
        with open(os.path.join(GOLD, "maps", "table.txt")) as f:
            maps = [l for l in f if not l.startswith("#") and o.only in l]
        wrong = [(n, w) for n, w in pool.map(lambda l: one_map(o, l), maps) if w]
    print(f"maps       {len(maps) - len(wrong)}/{len(maps)} the same (the eye starts higher on purpose: {', '.join(KNOWN)})" + "".join(f"\n  {n}: {w}" for n, w in wrong))
    sys.exit(0 if good and not wrong else 1)


if __name__ == "__main__":
    main()
