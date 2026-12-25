#!/usr/bin/env python3
"""Runs network games between Qooked and QuakeSpasm on 127.0.0.1 and compares what every player saw with the server.
Use it through tools/mpcheck.sh; `play.py --list` names the games."""
import argparse
import contextlib
import copy
import os
import random
import re
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import check  # noqa: E402
import spoil  # noqa: E402
import stranger  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
PROGRAMS = {"q": os.environ.get("MP", ROOT + "/build/mpcheck/mp"), "c": os.environ.get("MPREF", ROOT + "/build/mpcheck/mpref")}
STOPS = float(os.environ.get("STOPS", 0))
# For how many seconds a program of ours may stand still: after five QuakeSpasm's server gives up waiting for a player. And for how many it may
# compute without a break. QuakeSpasm itself does that while it connects, and on a busy machine it looks as if it stood still.
STILL, BUSY = 5, 3


def bot(seed, begin, end, fight=True, saw=False):
    """A player who runs around, shoots at whoever he sees and talks."""
    r = random.Random(seed)
    t = begin
    lines = [(t, "+forward"), (t, "aim 1" if fight else "aim 0"), (t + 0.1, "say tick 1")]
    if saw:
        lines += [(t + 0.5, "impulse 1"), (t + 1, "+attack")]
        for _ in range(int(end - begin) // 2):
            u = r.uniform(begin + 2, end)
            # "impulse 1" with the saw in the hands takes the axe, so back to it by way of the shotgun.
            lines += [(u, r.choice(["impulse 1", "impulse 2", "-attack", "-attack"])), (u + 0.9, "impulse 2"), (u + 1, "impulse 1"), (u + 1.1, "+attack")]
        for _ in range(int(end - begin) // 5):
            u = r.uniform(begin, end)
            lines += [(u, "+moveleft"), (u + 0.6, "-moveleft"), (u + 0.8, "+jump"), (u + 1, "-jump")]
        return sorted(lines)
    held = {"+forward"}
    n = 0
    while t < end:
        t += r.uniform(0.15, 0.6)
        pick = r.choice(["+forward", "+back", "+moveleft", "+moveright", "+jump", "+attack", "+attack", "+left", "+right", "weapon", "say", "aim"])
        if pick == "weapon":
            lines.append((t, f"impulse {r.choice([1, 2, 3, 4, 5, 6, 7, 8, 10])}"))
        elif pick == "say":
            n += 1
            if n % 3 == 0:
                lines.append((t, f"say tick {n // 3 + 1}"))
        elif pick == "aim":
            if fight:
                lines.append((t, f"aim {r.choice([0, 1, 1, 1])}"))
        elif pick in held:
            held.discard(pick)
            lines.append((t, "-" + pick[1:]))
        else:
            held.add(pick)
            lines.append((t, pick))
            if pick in ("+left", "+right"):
                lines.append((t + r.uniform(0.1, 0.4), "-" + pick[1:]))
                held.discard(pick)
    return sorted(lines)


class Game:
    """`server`: q or c. `players`: one letter for each, q or c. `extra`: {who: [(seconds, command)]}, who is "server" or a number; @ is the
    address; "absent", "unchecked", "refused" and "lost" are lists of players, the last of those whom the server throws out. The seconds of a
    script count from the moment when everybody is in the game, those of the absent and the unchecked from the start of their program. In
    every map that a line "players N MAP" of the server's script names everybody has to arrive. `in_turn`: so many players come one after the
    other, each when the one before is in the game. `gap`, `patience`: see check.absent. `lag`: see check.compare. `rounds`: so many maps at
    least. `smooth`: print how evenly players move on the screen. `spoil`: the faults that the comparison has to find in the reports of this
    game, and the changes that it has to accept, see spoil.py."""

    def __init__(self, server, players, map="lqdm1", protocol=999, seconds=12, listen=False, cvars="", extra=None, speed=1.0, fps=72,
                 late=0.0, lag=2.0, bots=True, slots=None, smooth=False, relay=None, spread=0.05, expect=None, args=None, check=True, hostile=None, direct=(), saw=False,
                 in_turn=0, gap=1.0, patience=2.0, rounds=1, spoil=()):
        self.__dict__.update(locals())
        self.extra = extra or {}
        self.args = args or {}
        self.slots = slots or max(len(players) + (1 if listen else 0), 2)
        self.checked = [i for i in range(len(players)) if check and i not in self.extra.get("unchecked", [])]
        self.regular = [i for i in self.checked if i not in self.extra.get("absent", [])]
        self.lost = [f"client{i}" for i in self.extra.get("lost", [])]
        self.coming = len(self.regular) + (1 if listen else 0)
        self.script = [(0.1, f"players {self.coming} {map}")] + self.extra.get("server", [])
        # Whose script ends with "quit" ends the game for all.
        self.once = any(c == "quit" for _, c in self.script)


LOCKS = []


def ports():
    """A port for each game, with nine more behind it. Somebody else may test on this machine at the same time. The games use UDP, so a TCP
    socket on the first port says that it is taken."""
    for port in range(27100, 32000, 10):
        lock = socket.socket()
        try:
            lock.bind(("127.0.0.1", port))
            for p in (port, port + 5):
                with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
                    s.bind(("127.0.0.1", p))
        except OSError:
            lock.close()
            continue
        LOCKS.append(lock)
        yield port
    raise OSError("no port is free for one of the games")


def wait_for(path, texts, seconds):
    """Whether one of the texts turns up in a log in this time."""
    until = time.monotonic() + seconds
    while time.monotonic() < until:
        if os.path.exists(path):
            with open(path, "rb") as f:
                log = f.read()
            if any(x in log for x in texts):
                return True
        time.sleep(0.05)
    return False


@contextlib.contextmanager
def disturbed(programs):
    """Inside the block one of these programs after the other stands still for up to STOPS seconds, as on a very busy machine. The list may
    grow meanwhile."""
    end = threading.Event()

    def disturb():
        while not end.wait(random.uniform(0, 3)):
            p = random.choice(programs)
            p.send_signal(signal.SIGSTOP)
            end.wait(random.uniform(0.1, STOPS))
            p.send_signal(signal.SIGCONT)

    thread = threading.Thread(target=disturb if STOPS else end.wait)
    thread.start()
    try:
        yield
    finally:
        end.set()
        thread.join()


def play(name, g, keep, port):
    folder = os.path.join(keep, name)
    # What an earlier run left would hide what this one does.
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(folder)
    data = os.environ["DATA"]
    if g.saw:       # our game program, in a folder beside id1; QuakeSpasm can play it too
        base = f"{folder}/base"
        os.makedirs(base)
        os.symlink(data + "/id1", base + "/id1")
        shutil.copytree(ROOT + "/assets/qooked", base + "/qooked", ignore=shutil.ignore_patterns("shaders", "music"))
        data = base
    started, programs = [], []

    def start(who, kind, seconds, words, script):
        path = f"{folder}/{who}"
        with open(path + ".script", "w") as f:
            f.writelines(f"{t:.3f} {c}\n" for t, c in sorted(script, key=lambda x: x[0]))
        os.makedirs(path + ".save", exist_ok=True)
        line = [PROGRAMS[kind], "-basedir", data, "-report", path + ".report", "-script", path + ".script", "-speed", str(g.speed),
                "-savedir", path + ".save", "-time", str(seconds)]
        if "-fps" not in words:
            line += ["-fps", str(g.fps)]
        if g.saw:
            line += ["-game", "qooked"]
        t = time.monotonic()    # the program cannot have looked at its clock yet
        p = subprocess.Popen(line + words, stdin=subprocess.DEVNULL, stdout=open(path + ".log", "wb"), stderr=subprocess.STDOUT)
        ends = g.once or any(c == "die" for _, c in script)
        started.append((who, p, t, 0 if ends else seconds / g.speed))
        programs.append(p)

    def helper(file, *words):
        p = subprocess.Popen([sys.executable, "-I", f"{HERE}/{file}.py", *map(str, words)], stdout=open(f"{folder}/{file}.log", "wb"), stderr=subprocess.STDOUT)
        programs.append(p)
        return p

    total = g.seconds + 8 * g.speed
    words = ["-listen" if g.listen else "-dedicated", str(g.slots), "-port", str(port)] + g.args.get("server", [])
    first = [f"sv_protocol {g.protocol}"] + [x.strip() for x in g.cvars.split(";") if x.strip()] + [f"map {g.map}"]
    script = list(g.script)
    if g.server == "c":
        script += [(0.0, x) for x in first]             # C cuts its command line after 256 characters
    else:
        words += [w for x in first for w in ("+" + x).split()]
    if g.listen and g.bots:
        script += [(0.0, "name host")] + bot(name + "server", 3 * g.speed, g.seconds)
    start("server", g.server, total, words, script)
    problems = []
    with disturbed(programs):
        # Players come when the server answers; loading takes a second or two.
        wait_for(f"{folder}/server.log", [b"entered", b"Quake Initialized", b"Qooked Initialized"], 20)
        time.sleep(0.5)
        relay = foe = None
        target = port
        if g.relay:
            target = port + 5
            relay = helper("relay", target, port, *g.relay.split())
            wait_for(f"{folder}/relay.log", [b"ready"], 20)
        if g.hostile:
            foe = helper("hostile", port, g.seconds / g.speed, *g.hostile.split())
        begun = time.monotonic()
        for i, kind in enumerate(g.players):
            to = port if i in g.direct else target
            wait = g.late * i + g.spread * i
            script = [(0.0, f"name bot{i}"), (0.0, f"color {i % 14} {(i // 2) % 14}"), (0.05, f"connect 127.0.0.1:{to}")]
            if i in g.regular:      # from here on the clocks of all scripts say the same
                script.append((0.1, f"players {g.coming} {g.map}"))
            if g.bots:
                script += bot(f"{name}{i}", 1.5 * g.speed, g.seconds, saw=g.saw)
            script += [(t, c.replace("@", f"127.0.0.1:{to}").replace("PORT", str(to))) for t, c in g.extra.get(i, [])]
            time.sleep(max(0, begun + wait - time.monotonic()))
            if 0 < i <= g.in_turn:
                wait_for(f"{folder}/server.log", [f"bot{i - 1} entered the game".encode()], 20)
            elif i and "--join" in (g.relay or ""):     # the first plan is for the first who asks
                wait_for(f"{folder}/relay.log", [b"player %d\n" % i], 20)
            elif i and g.hostile == "crowd":
                wait_for(f"{folder}/hostile.log", [b"now somebody may come"], 20)
            last = g.seconds + 2 * g.speed - (0 if i in g.regular else wait * g.speed)
            start(f"client{i}", kind, last, ["-seed", str(i + 1)] + (["-once"] if g.once else []) + g.args.get(i, []), script)
        # The scripts wait for others for 30 seconds at most.
        until, running = time.monotonic() + total / g.speed + 55, list(started)
        while running:
            for x in list(running):
                who, p, t, least = x
                code = p.poll()
                if code is None and time.monotonic() > until:
                    p.kill()
                    p.wait()
                    code = "hang"
                if code is None:
                    continue
                running.remove(x)
                if code != 0:
                    problems.append(f"{who} ended with {code}")
                elif time.monotonic() - t < least:
                    problems.append(f"{who} ended after {time.monotonic() - t:.1f} seconds, wanted {least:.1f}")
            time.sleep(0.05)
        if foe and foe.wait(30) != 0:
            problems.append("hostile.py failed")
    if relay:
        if relay.poll() is not None:
            problems.append("the relay ended by itself")
        relay.terminate()
        if relay.wait() == 1:
            problems.append("the relay did not lose what it had to")
    return folder, problems


def inside(few, many):
    """Whether all these are among the others, in the same order."""
    rest = iter(many)
    return all(x in rest for x in few)


def travels(g, server, stays):
    """What is wrong with the maps that the server ran."""
    everybody = [e.name for k, e in enumerate(server) if len({s.slot for s in stays if s.epoch == k and s.plays}) >= g.coming]
    stops = [c.split()[2] for _, c in g.script if c.startswith("players ")]
    if not inside(stops, everybody):
        yield f"not everybody was in every map, wanted {stops}, got {everybody}"
    asked = [g.map] + [c.split()[-1] for _, c in g.script if c.startswith(("changelevel ", "players "))]
    ran = [e.name for k, e in enumerate(server) if not k or e.name != server[k - 1].name]
    if len(stops) > 1 and not inside(ran, asked):
        yield f"nobody asked for one of the maps {ran}, wanted {asked}"
    if len(server) < g.rounds:
        yield f"{len(server)} maps, wanted {g.rounds}"
    went = sum(e.there[-1][0] - e.there[0][0] for e in server if e.there)
    if went < 0.3 * g.seconds and not g.once:
        yield f"the clock of the server went on for only {went:.1f} of {g.seconds} seconds"


def judge(name, g, folder, problems):
    lines = []
    logs = {}
    refused = [f"client{i}" for i in g.extra.get("refused", [])]    # a server that sends them away is an error to them
    problems = [p for p in problems if not any(p == f"{who} ended with 1" for who in refused)]
    for who in ["server"] + [f"client{i}" for i in range(len(g.players))]:
        logs[who] = open(f"{folder}/{who}.log", encoding="latin-1").read()
        for bad in ("Host_Error", "Packet overflow", "ERROR:", "trap", "QUAKE ERROR", "Illegible", "Bad server message"):
            if bad not in ("trap", "QUAKE ERROR") and who in refused:
                continue
            if bad in logs[who] and "config.cfg" not in logs[who].split(bad)[1][:120]:
                problems.append(f"{who}: {logs[who][logs[who].index(bad):][:160].splitlines()[0]}")
    server, still = [], {}
    if os.path.exists(f"{folder}/server.report"):
        server, still["server"] = check.read(f"{folder}/server.report")
    else:
        problems.append(f"the server ended before it wrote a report: {logs['server'][-200:]!r}")
    # When a busy machine stopped the relay, everything came later to everybody.
    late = re.search(r"stood still for ([\d.]+)", open(f"{folder}/relay.log").read()) if g.relay else None
    lag, gap, patience = ((x + (float(late[1]) if late else 0)) * g.speed for x in (g.lag, g.gap, g.patience))
    kills = 0
    stays = check.stays(server)
    results = []
    for i, kind in enumerate(g.players):
        who = f"client{i}"
        if not os.path.exists(f"{folder}/{who}.report"):
            problems.append(f"{who} ({kind}) ended before it wrote a report: {logs[who][-200:]!r}")
            continue
        mine, still[who] = check.read(f"{folder}/{who}.report")
        got = check.compare(server, mine, lag, "bot" if g.hostile else "")
        results.append(got)
        if i in g.checked:
            for k, n in got.errors.items():
                problems.append(f"{who} ({kind}): {n} x {k}, first: {got.first[k]}")
            if got.messages == 0 and i in g.regular:
                problems.append(f"{who} ({kind}) never played")
            if g.saw and not got.saws:
                problems.append(f"{who} ({kind}) heard no saw")
            other = [check.unheard(server, stays, got, check.talk(logs[who]), lag),
                     check.unsaid(server, [(k, m) for k, _, m in got.visits], f"bot{i}", lag)]
            if who not in g.lost:
                other.append(check.lost(server, got, gap, patience))
            problems += [f"{who} ({kind}) {x}" for x in other if x]
        deaths = len(re.findall(r"^bot\d+ (?!entered|left|renamed)", logs[who], re.M))
        kills = max(kills, deaths)
        lines.append(f"    {who} {kind}: {got.messages} messages, {got.others} views of players, worst place {got.worst_place:.3f}, maps {got.maps}"
                     + (f", {got.saws} sounds of saws" if g.saw else ""))
        if g.smooth and mine and mine[-1].own:
            for ent, (n, share, mean, worst) in sorted(check.smoothness(mine[-1]).items(), key=str):
                lines.append(f"      shown {ent}: {n} moving frames, {100 * share:.2f} % jump, mean miss {mean:.2f}, worst {worst:.1f}")
    if g.checked:
        # With strangers in the game only the names tell who is ours.
        ours = {f"bot{i}" for i in g.checked}
        names = ours if g.hostile or g.listen or len(g.checked) < len(g.players) else None
        problems += check.absent(server, stays, results, gap, patience, names)
        if g.listen:
            problems += [f"the player at the server {x}" for x in [check.unsaid(server, enumerate(server), "host", lag)] if x]
        said = {m[1] for m in (check.TALK.fullmatch(line) for e in server for _, line in e.said) if m}
        if g.bots and not ours <= said:
            problems.append(f"not a word from {sorted(ours - said)}")
        problems += travels(g, server, stays)
    if g.expect:
        problems += g.expect(folder, logs, server) or []
    longest = {}
    for who, stops in still.items():
        longest[who] = max((x.idle for x in stops), default=0)
        computed = max((x.computed for x in stops), default=0)
        if "c" == (g.server if who == "server" else g.players[int(who[6:])]):
            continue
        if longest[who] > STILL and who not in g.lost:
            problems.append(f"{who} stood still for {longest[who]:.1f} seconds")
        if computed > BUSY:
            problems.append(f"{who} computed for {computed:.1f} seconds without a break")
    if g.spoil and not problems:
        same = copy.copy(g)
        same.spoil = ()
        problems += spoil.unnoticed(folder, lambda spoiled: judge(name, same, spoiled, []), *g.spoil)
    for x in lines[:4] + (["    ..."] if len(lines) > 4 else []) if len(lines) > 8 and not problems else lines:
        print(x)
    lazy = max(longest, key=longest.get, default="nobody")
    print(f"{'BAD ' if problems else 'good'} {name}: server {g.server}{' listening' if g.listen else ''}, players {g.players}, protocol {g.protocol}, "
          f"{g.map}, {kills} deaths, longest standstill {longest.get(lazy, 0):.1f} s ({lazy})")
    for p in problems:
        print("     !", p)
    sys.stdout.flush()
    return not problems


def lasts(g):
    """About how many seconds a game takes, with the start of its programs and the end."""
    if isinstance(g, stranger.Stranger):
        return 12
    return min([t for t, c in g.script if c == "quit"], default=g.seconds) / g.speed + 10


def part(chosen, k, n):
    """Part k of n, for as many computers. The longest games come first, each into the part that has the least to do so far, so all parts take
    about the same time, and every game is in one of them. The longest also begin first, so that none runs alone in the end."""
    parts = [[] for _ in range(n)]
    for name in sorted(chosen, key=lambda x: -lasts(chosen[x])):
        min(parts, key=lambda p: sum(lasts(chosen[x]) for x in p)).append(name)
    return {name: chosen[name] for name in parts[k - 1]}


def main():
    import games
    a = argparse.ArgumentParser()
    a.add_argument("names", nargs="*", help="groups or games (default: all)")
    a.add_argument("--list", action="store_true")
    a.add_argument("--part", metavar="K/N", default="1/1", help="only part K of N")
    a.add_argument("--keep", help="folder for reports and logs")
    a.add_argument("--jobs", type=int, default=3)
    o = a.parse_args()
    for x in o.names:
        if not any(n == x or n.startswith(x + "-") for n in games.GAMES):
            print("no such game:", x)
            return 2
    # A name that is also the beginning of others means only the game that is called so.
    chosen = {n: g for n, g in games.GAMES.items() if not o.names or any(n == x or x not in games.GAMES and n.startswith(x + "-") for x in o.names)}
    k, n = map(int, o.part.split("/"))
    if not 1 <= k <= n:
        a.error(f"there is no part {o.part}")
    chosen = part(chosen, k, n)
    if o.list:
        print("\n".join(chosen))
        return 0
    keep = o.keep or tempfile.mkdtemp(prefix="mpcheck.")
    ok = True
    with ThreadPoolExecutor(o.jobs) as pool:
        running = []
        for (n, g), port in zip(chosen.items(), ports()):
            if isinstance(g, stranger.Stranger):
                running.append((n, g, stranger.judge, pool.submit(stranger.play, n, g, keep, port, PROGRAMS["q"], disturbed)))
            else:
                running.append((n, g, judge, pool.submit(play, n, g, keep, port)))
        for n, g, says, f in running:
            try:
                good = says(n, g, *f.result())
            except Exception:       # the other games still get their results
                traceback.print_exc(file=sys.stdout)
                print(f"BAD  {n}: a fault in these scripts")
                good = False
            ok = good and ok
    print("all good" if ok else f"something is wrong; reports in {keep}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
