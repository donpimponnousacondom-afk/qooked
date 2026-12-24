"""Compares what the players of a network game saw with what its server knew. The reports are described in app/src/mp.blood."""
import bisect
import collections
import math
import struct


def f32(word):
    return struct.unpack(">f", bytes.fromhex(word))[0]


class Epoch:
    """One map from its start to the next."""

    def __init__(self, t, protocol, maxclients, name):
        self.t, self.protocol, self.maxclients, self.name = t, protocol, maxclients, name
        self.states = {}                                # time: {slot: [numbers], place, angles}
        self.told = collections.defaultdict(list)       # slot: [(time, text)]
        self.own, self.ents, self.sounds = [], [], []


def read(path):
    """The epochs of a report, and the F lines."""
    epochs, frames = [], []
    with open(path, encoding="latin-1") as file:
        for line in file:
            if not line.endswith("\n"):
                break                                   # the program was killed while it wrote
            w = line.rstrip("\n").split(" ")
            kind = w[0]
            if kind == "F":
                frames.append((float(w[1]), float(w[2]), int(w[3]), tuple(f32(x) for x in w[4:7])))
                continue
            t = f32(w[1])
            if kind == "M":
                epochs.append(Epoch(t, int(w[2]), int(w[3]), w[4]))
                continue
            if not epochs:
                continue
            e = epochs[-1]
            if kind == "S":
                n = [int(x) for x in w[2:19]]
                e.states.setdefault(t, {})[n[0]] = (n, tuple(f32(x) for x in w[19:22]), tuple(f32(x) for x in w[22:24]), int(w[24]))
            elif kind == "P":
                e.told[int(w[2])].append((t, " ".join(w[3:])))
            elif kind == "C":
                e.own.append((t, [int(x) for x in w[2:]]))
            elif kind == "E":
                e.ents.append((t, [int(x) for x in w[2:8]], tuple(f32(x) for x in w[8:11]), tuple(f32(x) for x in w[11:13])))
            elif kind == "N":
                e.sounds.append((t, int(w[2]), int(w[3]), tuple(f32(x) for x in w[4:7]), w[7]))
    return epochs, frames


def turn(a, b):
    return abs((a - b + 180.0) % 360.0 - 180.0)


def value_at(history, t):
    i = bisect.bisect_right([x[0] for x in history], t)
    return history[i - 1][1] if i else "-"


class Result:
    def __init__(self):
        self.errors = collections.Counter()
        self.first = {}
        self.messages = self.states = self.others = self.saws = 0
        self.worst_place = 0.0
        self.maps = []

    def error(self, kind, text):
        self.errors[kind] += 1
        self.first.setdefault(kind, text)


OWN = ["health", "armor", "items", "weapon", "ammo", "shells", "nails", "rockets", "cells", "gun"]
LOOK = ["model", "frame", "skin", "effects", "colormap"]


# A reliable message overtakes the clock if the unreliable one of the same frame is lost: he knows a name before "its" time.
AHEAD = 0.25


def compare(server, client, lag=2.0, who=""):
    """`lag`: how much later than the server a client may know scores and names, in seconds of the game.
    `who`: compare only the scores of names that begin like this; an attacker changes his own several times in a frame."""
    out = Result()
    at = 0
    for mine in client:
        times = [t for t, _ in mine.own]
        if not times:
            continue
        # The same map can run again (restart). The one whose times are ours is meant.
        best, score = None, 0
        for i in range(at, len(server)):
            if server[i].name == mine.name:
                hits = sum(t in server[i].states for t in times)
                if hits > score:
                    best, score = i, hits
        if best is None:
            out.error("map", f"no map {mine.name} at the server with the times of this client")
            continue
        at = best
        truth = server[best]
        out.maps.append(mine.name)
        if (mine.protocol, mine.maxclients) != (truth.protocol, truth.maxclients):
            out.error("serverinfo", f"{mine.protocol} {mine.maxclients}, server {truth.protocol} {truth.maxclients}")
        narrow = truth.protocol == 15
        step = 0.1005 if truth.protocol == 999 else 0.17
        degrees = 0.02 if truth.protocol == 999 else 0.72
        early = None
        for t, own in mine.own:
            out.messages += 1
            state = truth.states.get(t, {}).get(own[0] - 1)
            if state is None and t == times[0]:
                early = t       # the clock of the signon: the server counts him as a player from the next message on
                continue
            if state is None:
                out.error("time", f"client says time {t}, player {own[0]}: the server has no such state")
                continue
            out.states += 1
            n = state[0]
            want = [n[2], n[3], n[4], n[5], n[6], n[7], n[8], n[9], n[10], n[11]]
            for name, a, b in zip(OWN, own[1:], want):
                if narrow and name in ("armor", "ammo", "shells", "nails", "rockets", "cells", "gun"):
                    a, b = a & 255, b & 255
                if name == "weapon":
                    a, b = a & 255, b & 255
                if a != b:
                    out.error(name, f"time {t} player {own[0]}: {a}, server {b}")
        for t, n, place, angles in mine.ents:
            state = truth.states.get(t, {}).get(n[0] - 1)
            if state is None or t == early:
                # Somebody who has left stays as a body, or he is about to enter.
                continue
            out.others += 1
            s = state[0]
            for name, a, b in zip(LOOK, n[1:], s[12:17]):
                if name == "model" and narrow:
                    b &= 255
                if a != b and not (name == "frame" and narrow and a == b & 255):
                    out.error(name, f"time {t} entity {n[0]}: {a}, server {b}")
            miss = max(abs(a - b) for a, b in zip(place, state[1]))
            out.worst_place = max(out.worst_place, miss)
            if not miss <= step:
                out.error("place", f"time {t} entity {n[0]}: {place}, server {state[1]}")
            if max(turn(a, b) for a, b in zip(angles, state[2])) > degrees:
                out.error("angles", f"time {t} entity {n[0]}: {angles}, server {state[2]}")
        # Names, colours and scores: what the client knows was true at the server not long ago.
        first = mine.own[0][0]
        for slot in range(truth.maxclients):
            there = truth.told.get(slot, [])
            here = mine.told.get(slot, [])
            for i, (t, text) in enumerate(here):
                if not text.split(" ")[-1].startswith(who):
                    continue
                until = here[i + 1][0] if i + 1 < len(here) else mine.own[-1][0]
                for when in {t, until - 1e-3}:
                    if when < t:
                        continue
                    known = {value_at(there, when)} | {x for u, x in there if when - lag <= u <= when + AHEAD} | {value_at(there, when - lag)}
                    if text == "0 0 unconnected" and any(x != "-" for x in known):
                        continue        # somebody is just coming in and has not said his name
                    if text not in known and not any("unconnected" in x for x in known):
                        # Name, colour and score are three messages: they may arrive one by one.
                        parts = [set(z) for z in zip(*[(x.split(" ", 2) + ["", ""])[:3] for x in known | {"0 0 "}])]
                        got = (text.split(" ", 2) + ["", ""])[:3]
                        if not all(g in p for g, p in zip(got, parts)):
                            out.error("scores", f"time {when} slot {slot}: '{text}', server {sorted(known)}")
        del first
        saws(out, truth, mine)
    return out


SAW = 128
LOOPS = tuple(f"weapons/saw_{x}.wav" for x in ("idle", "rev", "load", "back", "wet"))


def saws(out, truth, mine):
    """The noise of chainsaws: it comes from the player who holds one, and it is over soon after he put it away or died."""
    events = collections.defaultdict(list)
    for t, ent, channel, place, name in mine.sounds:
        if not 0 < ent <= truth.maxclients:
            continue
        if channel == 1:
            events[ent].append((t, name))
        state = truth.states.get(t, {}).get(ent - 1)
        if "saw" in name and state:
            out.saws += 1
            if state[3] == 0 and math.dist(place, state[1]) > 60:
                out.error("sound place", f"time {t} player {ent}: {name} at {place}, he is at {state[1]}")
    times = sorted(truth.states)
    for ent, list_ in events.items():
        for i, (t, name) in enumerate(list_):
            if name not in LOOPS:
                continue
            until = list_[i + 1][0] if i + 1 < len(list_) else mine.own[-1][0]
            since = None
            for u in times[bisect.bisect_left(times, t):bisect.bisect_right(times, until)]:
                state = truth.states[u].get(ent - 1)
                if state is None or (state[0][5] == SAW and state[0][2] > 0):
                    since = None
                elif since is None:
                    since = u
                elif u - since > 4:
                    out.error("saw goes on", f"player {ent}: {name} from {t}, still there at {u}")
                    break


def smoothness(frames, mine):
    """How evenly players move on the screen: for each frame the step that was shown against the step of a steady motion with the
    speed of the last quarter second. Returns the share of frames that jump, the mean and the largest miss in units."""
    paths = collections.defaultdict(list)
    for real, _, ent, place in frames:
        paths[ent].append((real, place))
    result = {}
    for ent, path in paths.items():
        misses = []
        for i in range(20, len(path) - 1):
            back = i
            while back > 0 and path[i][0] - path[back][0] < 0.25:
                back -= 1
            span = path[i][0] - path[back][0]
            if not 0.2 < span < 0.4:
                continue
            speed = [(a - b) / span for a, b in zip(path[i][1], path[back][1])]
            fast = math.hypot(*speed[:2])
            if fast < 100 or fast > 500:
                continue
            dt = path[i + 1][0] - path[i][0]
            if dt > 0.05:
                continue
            step = [a - b for a, b in zip(path[i + 1][1], path[i][1])]
            miss = math.hypot(*(s - v * dt for s, v in zip(step[:2], speed[:2])))
            misses.append((miss, fast * dt))
        if misses:
            jumps = sum(m > 3 * s + 2 for m, s in misses)
            result["own" if ent == mine else ent] = (len(misses), jumps / len(misses), sum(m for m, _ in misses) / len(misses), max(m for m, _ in misses))
    return result
