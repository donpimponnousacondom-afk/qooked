#!/usr/bin/env python3
"""Finds the first place where two runs of the game differ. The formats are defined in docs/parity.md.

  compare.py C.trace BLOOD.trace [--only SC] [--skip rng_in,rng_out] [--more N]
  compare.py C.calls BLOOD.calls
  compare.py --detail C.detail BLOOD.detail [--eps 0.001] [--more N]

Files may be gzipped. The end code is 0 when nothing differs, 1 when something does, 2 when a file is unusable.
"""
import argparse
import gzip
import itertools
import re
import struct
import sys

FIELDS = {
    "M": "frame map edicts rng_in rng_out",
    "S": "frame sv.time edicts globals entities datagram reliable rng_in rng_out",
    "C": "frame cl.time signon org.x org.y org.z angles.pitch angles.yaw angles.roll visible particles dlights "
         "lightstyles blend stats gun rng",
    "X": "frame function self other time seed",
    "V": "frame start.x start.y start.z mins.x mins.y mins.z maxs.x maxs.y maxs.z end.x end.y end.z type pass fraction "
         "endpos.x endpos.y endpos.z normal.x normal.y normal.z flags entity",
    "P": "frame entity hit",
    "N": "frame kind name entity channel volume attenuation x y z",
}
FLOATS = {"org.x", "org.y", "org.z", "angles.pitch", "angles.yaw", "angles.roll", "volume", "attenuation", "x", "y", "z", "time", "fraction"}
FLOATS |= {n for n in FIELDS["V"].split() if "." in n}
HINT = {
    "rng_in": "a different number of random numbers was drawn before the server ran",
    "rng_out": "the server drew a different number of random numbers",
    "globals": "QuakeC globals differ: compare the detail of this frame",
    "entities": "entity fields differ: compare the detail of this frame",
    "datagram": "length:hash of the unreliable message to client 0 (the bytes are in the detail)",
    "reliable": "length:hash of the reliable message to client 0 (the bytes are in the detail)",
}


def f32(h):
    return struct.unpack(">f", bytes.fromhex(h))[0]


def f64(h):
    return struct.unpack(">d", bytes.fromhex(h))[0]


def lines(path):
    opened = gzip.open(path, "rt", encoding="latin1") if path.endswith(".gz") else open(path, encoding="latin1")
    with opened as f:
        return [line.rstrip("\n") for line in f]


def readable(name, value):
    try:
        if name in FLOATS:
            return f"{value} ({f32(value):.9g})"
        if name.endswith(".time"):
            return f"{value} ({f64(value):.17g})"
    except (ValueError, struct.error):
        pass
    return value


def traces(a, b, only, skip, more):
    a = [x for x in lines(a) if x[:1] in only]
    b = [x for x in lines(b) if x[:1] in only]
    if not a or not b:
        print("a file has no lines of the kinds " + only)
        return 2
    if skip:
        keep = lambda x: [v for v, n in zip(x.split(" ")[1:], FIELDS[x[0]].split()) if n not in skip]
    else:
        keep = None
    shown = 0
    for i, (x, y) in enumerate(itertools.zip_longest(a, b)):
        if x == y or (keep and x and y and x[0] == y[0] and keep(x) == keep(y)):
            continue
        shown += 1
        frame = (x or y).split(" ")[1]
        print(f"frame {frame}, line {i + 1} of the compared lines:")
        if x is None or y is None:
            print(f"  only in the {'second' if x is None else 'first'} file: {(x or y)[:200]}")
        elif x[0] != y[0] or len(x.split(" ")) != len(y.split(" ")):
            print("  first:  " + x[:300] + "\n  second: " + y[:300])
        else:
            for n, p, q in zip(FIELDS[x[0]].split(), x.split(" ")[1:], y.split(" ")[1:]):
                if p != q and n not in skip:
                    print(f"  {x[0]} {n}: {readable(n, p)} != {readable(n, q)}" + (f"   <- {HINT[n]}" if n in HINT else ""))
        if shown >= more:
            break
    if shown:
        return 1
    print(f"the same: {len(a)} lines")
    return 0


# The port does not write these lines of the view. The hashes of the trace cover them, all but the static entities.
ONLY_C = re.compile(r"(static|style|dlight)\d+|blend|items|intermission|onground|inwater")


def detail(path):
    """{(section, key): value}; particles have no order, so they are sorted."""
    out, section, count = {}, "", {}
    for x in lines(path):
        if x.startswith("== "):
            section = " ".join(x.split(" ")[1:3])
            out[(section, "header")] = x.split(" visible ")[0]  # only C counts the entities, both list them
        elif x.startswith(("datagram ", "reliable ")):
            if x[9:]:  # C writes a line without a message, too
                out[(section, x[:8])] = x[9:]
        elif " = " in x:
            key, value = x.split(" = ", 1)
            if key == "particle":
                # As in the hash: C has two types that fall alike, the port one. And only fire and explosions (3 to 5) use the ramp, in the
                # others C leaves the number of an older particle.
                value = re.sub(r" type 2$", " type 1", value)
                if value[-1] not in "345":
                    value = re.sub(r" ramp \w+", "", value)
                out.setdefault((section, key), []).append(value)
            else:
                out[(section, key)] = value
    for k, v in out.items():
        if isinstance(v, list):
            out[k] = "\n".join(sorted(v))
    return out


HEX = re.compile(r"\b[0-9a-f]{8}\b")


def decoded(s):
    return HEX.sub(lambda m: f"{f32(m.group()):.9g}", s) if s is not None else "(zero or missing)"


def close(p, q, eps):
    a, b = HEX.findall(p), HEX.findall(q)
    return len(a) == len(b) and HEX.sub("", p) == HEX.sub("", q) and all(abs(f32(x) - f32(y)) <= eps for x, y in zip(a, b))


def details(a, b, eps, more):
    a, b = detail(a), detail(b)
    if not a or not b:
        print("a file is empty")
        return 2
    if not any(ONLY_C.fullmatch(k[1]) for k in b):
        a = {k: v for k, v in a.items() if not ONLY_C.fullmatch(k[1])}
    keys = list(a) + [k for k in b if k not in a]
    shown = 0
    for k in keys:
        p, q = a.get(k), b.get(k)
        if p == q or (eps and p and q and k[1] not in ("datagram", "reliable") and close(p, q, eps)):
            continue
        shown += 1
        if shown > more:
            continue
        print(f"{k[0]}  {k[1]}")
        if k[1] in ("datagram", "reliable") and p is not None and q is not None:
            at = next((i for i in range(0, min(len(p), len(q)), 2) if p[i:i + 2] != q[i:i + 2]), min(len(p), len(q))) // 2
            print(f"  {len(p) // 2} and {len(q) // 2} bytes, first difference at byte {at}")
            print(f"  first:  ..{p[max(0, at * 2 - 16):at * 2]} | {p[at * 2:at * 2 + 40]}")
            print(f"  second: ..{q[max(0, at * 2 - 16):at * 2]} | {q[at * 2:at * 2 + 40]}")
        elif k[1] == "particle":
            p, q = set((p or "").split("\n")), set((q or "").split("\n"))
            print(f"  {len(p - q)} only in the first, {len(q - p)} only in the second file")
        else:
            print(f"  first:  {decoded(p)[:300]}\n  second: {decoded(q)[:300]}")
    print(f"{shown} differences" if shown else f"the same: {len(a)} values")
    return 1 if shown else 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("first")
    p.add_argument("second")
    p.add_argument("--detail", action="store_true")
    p.add_argument("--only", default="MSCNXVP", help="kinds of lines to compare, for example MS for the server alone")
    p.add_argument("--skip", default="", help="fields to ignore, with commas between")
    p.add_argument("--eps", type=float, default=0, help="with --detail: floats this close count as equal")
    p.add_argument("--more", type=int, default=None, help="how many differences to show")
    o = p.parse_args()
    try:
        if o.detail:
            return details(o.first, o.second, o.eps, o.more or 40)
        return traces(o.first, o.second, o.only, set(filter(None, o.skip.split(","))), o.more or 1)
    except (OSError, EOFError, KeyError) as e:
        print(f"compare.py: {type(e).__name__} {e}", file=sys.stderr)
        return 2


sys.exit(main())
