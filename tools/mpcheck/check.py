"""Compares what the players of a network game saw with what its server knew. The reports are described in app/src/mp.blood."""
import bisect
import collections
import math
import re
import struct


def f32(word):
    return struct.unpack(">f", bytes.fromhex(word))[0]


# Whoever does not get his message confirmed sends it again after so many seconds.
RESEND = 1.0


class Stop:
    """A turn of a program that took long. The messages of that turn came before the program stood still or after that, nobody can tell. So
    the stop began at `since` or later, and it was over `idle` seconds after `until` or earlier."""

    def __init__(self, since, idle, computed):
        self.since, self.until = since, math.inf    # the last message before that turn, and the first one after its begin
        self.idle, self.computed = idle, computed   # for how many seconds the machine stopped it, and how many it needed itself

    def touches(self, a, b):
        return self.since <= b and a < self.until + self.idle


def excused(stops, a, b):
    """How many of the seconds from `a` to `b` a program could not hear because the machine stopped it. When it computes, that is its own
    fault."""
    return sum(min(x.idle, x.until + x.idle - a) for x in stops if x.touches(a, b))


def delay(stops):
    """How much later something arrives at the worst because of these stops: what comes meanwhile can get lost, and then it comes again."""
    return sum(x.idle + RESEND for x in stops)


def settled(t, lag, stops):
    """What was sent before this time has arrived at `t`. `lag`: how long that takes if the program does not stand still."""
    since = t - lag
    for x in reversed(stops):
        if x.touches(since - RESEND, t):
            since -= delay([x])
    return since


class Epoch:
    """One map from its start to the next."""

    def __init__(self, t, protocol, maxclients, name):
        self.t, self.protocol, self.maxclients, self.name = t, protocol, maxclients, name
        self.states = {}                                # time: {slot: [numbers], place, angles}
        self.pauses = set()                             # times at which the clock stood still
        self.told = collections.defaultdict(list)       # slot: [(time, text)]
        self.own, self.ents, self.sounds = [], [], []
        self.shown = []                                 # (time of the screen, time of the last message, {entity: place}), for every frame
        self.there = []                                 # (time, slot, whether he is in the game already)
        self.said = []                                  # (time, line on the console)
        self.says = []                                  # (time, what the script let him say)
        self.stops = []                                 # when the machine stopped the program
        self.early = []                                 # those in the map before that may still be felt in this one
        self.left = None                                # how many seconds after his last message he went, if he did
        self.end = t                                    # the last time in the report

    def held_up(self, a, b):
        """The stops that may have held up something between these times at the beginning of the map."""
        return self.early + [x for x in self.stops if x.touches(a, b)]

    def afterwards(self):
        """The stops that may still be felt when the map is over: what got lost at its end comes again in the next one."""
        return [x for x in self.stops if x.touches(self.end - RESEND, self.end)] + (self.early if self.end - self.t < RESEND else [])


def read(path):
    """The epochs of a report, and all turns of the program that took long."""
    epochs, stops, fresh = [], [], []
    e = Epoch(0.0, 0, 0, "")                            # before the first map
    with open(path, encoding="latin-1", newline="\n") as file:
        for line in file:
            if not line.endswith("\n"):
                break                                   # the program was killed while it wrote
            w = line.rstrip("\n").split(" ")
            kind = w[0]
            if kind == "F":
                e.shown.append((float(w[1]), e.own[-1][0], {int(w[i]): tuple(f32(x) for x in w[i + 1:i + 4]) for i in range(2, len(w), 4)}))
                continue
            t = f32(w[1])
            if kind == "M":
                early = [x for x in e.afterwards() if x not in fresh]
                e = Epoch(t, int(w[2]), int(w[3]), w[4])
                e.early = early
                # A player writes this line with his first message. Since the last one of the map before he may have been on his way for long.
                fresh = [Stop(-math.inf, x.idle, x.computed) for x in fresh]
                e.stops += fresh
                epochs.append(e)
                continue
            if kind == "H":
                computed = min(int(w[3]), int(w[2])) / 1000
                stops.append(Stop(t, int(w[2]) / 1000 - computed, computed))
                if stops[-1].idle > 0.25:
                    e.stops.append(stops[-1])
                    fresh.append(stops[-1])
            if not epochs:
                continue
            if kind in "SWZPCQ":
                e.end = t
            if kind in "SWC":
                for x in fresh:
                    x.until = t
                fresh = []
            if kind == "S":
                n = [int(x) for x in w[2:19]]
                e.states.setdefault(t, {})[n[0]] = (n, tuple(f32(x) for x in w[19:22]), tuple(f32(x) for x in w[22:24]), int(w[24]))
                e.there.append((t, n[0], True))
            elif kind == "W":
                e.there.append((t, int(w[2]), False))
            elif kind == "Z":
                e.pauses.add(t)
            elif kind == "T":
                e.said.append((t, plain(" ".join(w[2:]))))
            elif kind == "I":
                e.says.append((t, " ".join(w[2:])))
            elif kind == "Q":
                e.left = int(w[2]) / 1000
            elif kind == "P":
                e.told[int(w[2])].append((t, " ".join(w[3:])))
            elif kind == "C":
                e.own.append((t, [int(x) for x in w[2:]]))
            elif kind == "E":
                e.ents.append((t, [int(x) for x in w[2:8]], tuple(f32(x) for x in w[8:11]), tuple(f32(x) for x in w[11:13])))
            elif kind == "N":
                e.sounds.append((t, int(w[2]), int(w[3]), tuple(f32(x) for x in w[4:7]), w[7]))
    return epochs, stops


def plain(line):
    """A line on a console. Talk begins with a character that makes a player beep, and Qooked prints that as #. QuakeSpasm draws a bar
    around a text in the middle of the screen, and what comes next stands right behind it."""
    return line.lstrip("#\1\x1d\x1e\x1f")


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
        self.visits = []        # (number of the map at the server, slot, what he saw there)

    def error(self, kind, text):
        self.errors[kind] += 1
        self.first.setdefault(kind, text)


OWN = ["health", "armor", "items", "weapon", "ammo", "shells", "nails", "rockets", "cells", "gun"]
LOOK = ["model", "frame", "skin", "effects", "colormap"]


# A reliable message overtakes the clock if the unreliable one of the same frame is lost: he knows a name before "its" time.
AHEAD = 0.25


def ours(text, who):
    """Whether a P line is about somebody whose name begins like this."""
    return text != "-" and text.split(" ", 2)[2].startswith(who)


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
        out.visits.append((best, mine.own[0][1][0] - 1, mine))
        if (mine.protocol, mine.maxclients) != (truth.protocol, truth.maxclients):
            out.error("serverinfo", f"{mine.protocol} {mine.maxclients}, server {truth.protocol} {truth.maxclients}")
        narrow = truth.protocol == 15
        step = 0.1005 if truth.protocol == 999 else 0.17
        degrees = 0.02 if truth.protocol == 999 else 0.72
        for before, (t, own) in zip(times[:1] + times, mine.own):
            out.messages += 1
            if t < before:
                out.error("order", f"time {t} after {before}")
            if t in truth.pauses:
                continue        # something may have changed since, and the message does not say when it was sent
            state = truth.states.get(t, {}).get(own[0] - 1)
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
        shown = collections.defaultdict(set)
        for t, n, place, angles in mine.ents:
            shown[t].add(n[0] - 1)
            state = truth.states.get(t, {}).get(n[0] - 1)
            if state is None or t in truth.pauses:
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
        missing(out, truth, mine, shown)
        screen(out, truth, mine)
        # Names, colours and scores: what the client knows was true at the server not long ago. That can end whenever they change there. As
        # long as he has not heard of anybody in a slot, he knows that nobody is there.
        for slot in range(truth.maxclients):
            there = truth.told.get(slot, [])
            here = [(times[0], "-")] + mine.told.get(slot, [])
            for i, (t, text) in enumerate(here):
                until = here[i + 1][0] if i + 1 < len(here) else mine.own[-1][0]
                if text != "-" and not ours(text, who) or i == 0 and until == t:
                    continue
                for when in {t, until - 1e-3} | {u + lag + 1e-3 for u, _ in there}:
                    if when != t and not t < when < until:
                        continue
                    since = settled(when, lag, mine.stops)
                    before = {value_at(there, since)} | {x for u, x in there if since <= u <= when}
                    known = before | {x for u, x in there if when < u <= when + AHEAD}
                    if text == "-" and not all(ours(x, who) for x in known):
                        continue        # a stranger, or nobody
                    if text not in known and not any("unconnected" in x for x in known):
                        # Name, colour and score are three messages: they may arrive one by one. Whoever has just come has zeros at first.
                        zeros = {"0 0 "} if "-" in before else set()
                        parts = [set(z) for z in zip(*[(x.split(" ", 2) + ["", ""])[:3] for x in known | zeros])]
                        got = (text.split(" ", 2) + ["", ""])[:3]
                        if not all(g in p for g, p in zip(got, parts)):
                            out.error("scores", f"time {when} slot {slot}: '{text}', server {sorted(known)}")
        saws(out, truth, mine)
    return out


def missing(out, truth, mine, shown):
    """Every message shows the player himself and whoever touches him: no wall fits between their boxes."""
    for t, own in mine.own:
        states = truth.states.get(t, {})
        if own[0] - 1 not in states or t in truth.pauses:
            continue
        here = states[own[0] - 1][1]
        for slot, (n, place, *_) in states.items():
            if n[12] and slot not in shown[t] and all(abs(a - b) < far for a, b, far in zip(here, place, (34, 34, 58))):
                out.error("missing", f"time {t} player {own[0]}: entity {n[0] + 1} at {place} is not in the message, he is at {here}")


def screen(out, truth, mine):
    """A frame shows everybody who was in the last message, somewhere on his way there from the message before, and nobody else."""
    sent = collections.defaultdict(dict)
    for t, n, place, _ in mine.ents:
        if n[1]:
            sent[t][n[0]] = place
    times = sorted(truth.states)
    now, room = 0.0, {}
    for _, t, players in mine.shown:
        if t in truth.pauses:
            continue
        if t != now:
            # A frame may read several messages, and only the last one is in the report. The server says where he was in the others, but not
            # if he was just coming in: he moves already then, and nobody can tell.
            between = [truth.states[u] for u in times[bisect.bisect_right(times, now):bisect.bisect_left(times, t)]]
            room = {}
            for ent, place in sent[t].items():
                way = [place, sent[now].get(ent, place)] + [states[ent - 1][1] for states in between if ent - 1 in states]
                room[ent] = [(min(x) - 1, max(x) + 1) for x in zip(*way)] if all(ent - 1 in states for states in between) else None
            now = t
        for ent in players.keys() - room.keys():
            out.error("shown too long", f"time {t}: entity {ent} at {players[ent]}, but the last message does not have him")
        for ent in room.keys() - players.keys():
            out.error("not shown", f"time {t}: entity {ent}, but the last message has him at {sent[t][ent]}")
        for ent in room.keys() & players.keys():
            if room[ent] and not all(a <= x <= b for x, (a, b) in zip(players[ent], room[ent])):
                out.error("shown elsewhere", f"time {t}: entity {ent} at {players[ent]}, the last message has him at {sent[t][ent]}")


class Stay:
    """One player in one map, as the server saw it."""

    def __init__(self, epoch, slot):
        self.epoch, self.slot = epoch, slot
        self.waits, self.plays = [], []         # when he was connected and not in the game yet, and when he was in it
        self.name = "?"


def stays(server):
    out = []
    for k, e in enumerate(server):
        last = {}
        left = {slot: [t for t, x in told if x == "-"] for slot, told in e.told.items()}
        for t, slot, plays in e.there:
            s = last.get(slot)
            new = s is None or s.plays and not plays
            while left.get(slot) and left[slot][0] <= t:
                left[slot].pop(0)
                new = True
            if new:
                s = last[slot] = Stay(k, slot)
                out.append(s)
            (s.plays if plays else s.waits).append(t)
        for s in out:
            if s.epoch == k:
                s.name = value_at(e.told[s.slot], (s.plays or s.waits)[-1]).split(" ", 2)[-1]
    return out


def missed(visits, epoch):
    """How the program of a player stood still who has seen nothing of this map of the server. `visits`: (number of a map, what he saw there),
    in order. His report has it on the way into the next map that he saw, or at the end of the one before."""
    after = [mine for k, mine in visits if k > epoch]
    before = [mine for k, mine in visits if k < epoch]
    return after[0].held_up(-math.inf, -math.inf) if after else before[-1].afterwards() if before else []


def absent(server, stays, results, gap, patience, names=None):
    """Whom the server sent to a map and who did not come, or did not hear of it any more. `results`: what `compare` said about each player.
    `gap`: how many seconds of the game somebody may miss whom the server counts in. `patience`: how many he may need to come into a map.
    What a busy machine did to his program or to the server does not count. `names`: look only at these players."""
    bad = []
    visits = collections.defaultdict(list)      # slot: (number of the map, what he saw there)
    for r in results:
        for epoch, slot, mine in r.visits:
            visits[slot].append((epoch, mine))
    for x in visits.values():
        x.sort(key=lambda visit: visit[0])
    for s in stays:
        if names is not None and s.name not in names:
            continue
        where = f"slot {s.slot} ({s.name}) in {server[s.epoch].name}"
        his = [mine for k, mine in visits[s.slot] if k == s.epoch]
        asleep = [] if his else missed(visits[s.slot], s.epoch)
        begin, end = (s.waits + s.plays)[0], (s.plays or s.waits[-1:])[0]
        waited = end - begin
        # While the server stands still its clock does too, so only what gets lost counts.
        late = delay(asleep + [x for mine in his for x in mine.held_up(begin, end)]) + RESEND * len(server[s.epoch].held_up(begin, end))
        if waited > patience + late:
            bad.append(f"{where}: {'came into the game only after' if s.plays else 'did not come into the game in'} {waited:.1f} seconds")
        if not s.plays:
            continue
        times = sorted(t for mine in his for t, _ in mine.own if s.plays[0] <= t <= s.plays[-1])
        marks = [s.plays[0]] + times + [s.plays[-1]]
        for a, b in zip(marks, marks[1:]):
            silent, still = b - a, sum(x.idle for x in asleep) + sum(excused(mine.stops, a, b) for mine in his)
            for mine in his:
                if b == marks[-1] and mine.left is not None and mine.own[-1][0] == a:
                    # He went. If his goodbye got lost, the server counted him in for longer.
                    silent, still = min(silent, mine.left), still + excused(server[s.epoch].stops, a, b)
            if silent > gap + still:
                bad.append(f"{where}: the server counted him in and he heard nothing from {a:.2f} to {b:.2f}")
    return bad


def lost(server, result, gap, patience):
    """A player hears of a map until it ends or he goes, and he comes along into the next one. Returns the first time when it was otherwise,
    or None. `absent` would not see that if the server has forgotten him."""
    for k, _, mine in result.visits:
        here, last = server[k], mine.own[-1][0]
        silent = here.end - last
        if mine.left is not None:
            silent = min(silent, mine.left)
        if silent > gap + excused(mine.stops, last, last + silent) + excused(here.stops, last, last + silent):
            return f"heard nothing of {here.name} after {last:.2f}, and it went on until {here.end:.2f}"
    if result.visits and mine.left is None:
        for e in server[k + 1:]:
            if e.end - e.t > patience:
                return f"did not come along into {e.name}"


# What the players of play.py say. Every line comes once.
TALK = re.compile(r"(bot\d+|host): tick (\d+)")


def talk(log):
    """The lines of talk on the console of a player."""
    return [x for x in map(plain, log.split("\n")) if TALK.fullmatch(x)]


def flooded(epoch, t):
    """Whether so much was said lately that the server left out talk for somebody whose line was full. It does that from 32000 letters on."""
    return sum(len(line) for u, line in epoch.said if t - 3 < u <= t) > 32000


def unheard(server, stays, result, chat, lag):
    """Reliable messages arrive once and in order. So what a player heard of the others' talk (`chat`) is what they said while the server
    counted him in. Only what they said shortly before he left or died may be missing. Returns the first difference or None."""
    here = []
    for i, (epoch, slot, mine) in enumerate(result.visits):
        for s in stays:
            if s.epoch == epoch and s.slot == slot and s.plays and s.plays[0] <= mine.own[0][0] <= s.plays[-1]:
                goes_along = i + 1 < len(result.visits) and s.plays[-1] == server[epoch].there[-1][0]
                end = s.plays[-1] if goes_along else settled(min(s.plays[-1], mine.own[-1][0]), lag, mine.stops)
                # Who is just coming in may have missed what was said in the same moment.
                here.append((epoch, s.plays[0], end))
    n = 0
    for epoch, e in enumerate(server):
        for t, line in e.said:
            if not TALK.fullmatch(line):
                continue
            if n < len(chat) and chat[n] == line:
                n += 1
            elif any(epoch == k and a < t <= b for k, a, b in here) and not flooded(e, t):
                return f"did not hear '{line}', said at {t:.2f} in {e.name}" + (f", but '{chat[n]}'" if n < len(chat) else "")
    if n < len(chat):
        return f"heard '{chat[n]}' twice, too late or from nowhere"


def unsaid(server, maps, who, lag):
    """What a player says arrives at the server, once and in order. Only what he said shortly before he left a map may be missing. `maps`:
    (number of the map at the server, what he did there). Returns the first difference or None."""
    heard = [m[2] for e in server for _, line in e.said if (m := TALK.fullmatch(line)) and m[1] == who]
    n = 0
    for k, mine in maps:
        end = settled(min(server[k].end, mine.end), lag, mine.stops)
        for t, text in mine.says:
            m = TALK.fullmatch(f"{who}: {text}")
            if m and heard[n:n + 1] == [m[2]]:
                n += 1
            elif m and t <= end:
                return f"said '{text}' at {t:.2f} in {server[k].name}, and the server did not hear it"
    if n < len(heard):
        return f"said number {heard[n]} once, and the server heard it twice, too late or from nowhere"


SAW = 128
LOOPS = tuple(f"weapons/saw_{x}.wav" for x in ("idle", "rev", "load", "back", "wet"))


def saws(out, truth, mine):
    """The noise of chainsaws: it comes from the player who holds one, and it is over soon after he put it away or died."""
    events = collections.defaultdict(list)
    times = sorted(truth.states)
    heard = [t for t, _ in mine.own]
    for t, ent, channel, place, name in mine.sounds:
        if not 0 < ent <= truth.maxclients:
            continue
        if channel == 1:
            events[ent].append((t, name))
        state = truth.states.get(t, {}).get(ent - 1)
        if "saw" in name and state:
            out.saws += 1
            # Several messages may arrive in one frame. The time is that of the last one, the noise may belong to any of them.
            i = bisect.bisect_left(heard, t)
            since = bisect.bisect_left(times, heard[i - 1] if i else t)
            path = [truth.states[u][ent - 1][1] for u in times[since:bisect.bisect_right(times, t)] if ent - 1 in truth.states[u]]
            if state[3] == 0 and min(math.dist(place, x) for x in path) > 60:
                out.error("sound place", f"time {t} player {ent}: {name} at {place}, he is at {state[1]}")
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


def smoothness(mine):
    """How evenly players move on the screen: for each frame the step that was shown against the step of a steady motion with the
    speed of the last quarter second. Returns the share of frames that jump, the mean and the largest miss in units."""
    paths = collections.defaultdict(list)
    for real, _, players in mine.shown:
        for ent, place in players.items():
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
            result["own" if ent == mine.own[-1][1][0] else ent] = (len(misses), jumps / len(misses), sum(m for m, _ in misses) / len(misses), max(m for m, _ in misses))
    return result
