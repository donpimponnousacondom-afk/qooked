"""Does the comparison still bite? This puts one fault after the other into copies of the reports of a good game, as a broken program would
have written them, and the judge has to name each. A rule that never finds anything looks just like a game without faults. It also makes
changes that do no harm, and there he has to find nothing."""
import bisect
import contextlib
import io
import os
import re
import shutil
import struct
import types

import check

SERVER, CLIENTS, FIRST = r"server\.report", r"client\d\.report", r"client0\.report"
# A report is handled as a list of (number of the map, time, words). Frames of the screen have the time of the message before.


def parse(lines):
    out, k, t = [], -1, 0.0
    for line in lines:
        w = line.split(" ")
        k += w[0] == "M"
        if len(w) > 1 and w[0] not in "FH":
            t = check.f32(w[1])
        out.append((k, t, w))
    return out


def hexed(number):
    return struct.pack(">f", number).hex()


def every(kinds, change):
    """Changes the words of every line of these kinds. None instead of words takes the line away."""
    def run(lines, at):
        new = [(k, t, change(w) if w[0] in kinds else w) for k, t, w in lines]
        return [x for x in new if x[2] is not None]
    return run


def larger(column, number):
    """One number of the line gets larger. If it is written as the bits of a f32, `number` is no whole one either."""
    def run(w):
        new = hexed(check.f32(w[column]) + number) if isinstance(number, float) else str(int(w[column]) + number)
        return w[:column] + [new] + w[column + 1:]
    return run


def without(leaves):
    """Leaves out lines. `leaves` gets the spot, the number of the map, the time and the words."""
    return lambda lines, at: [x for x in lines if not leaves(at, *x)]


def slot0(w):
    """A line of the server about the first player."""
    return w[0] in "SW" and w[2] == "0"


def deaf(lines, at, a, b):
    """A player hears nothing between these times of the longest map. Afterwards he hears how the scores are by then."""
    inside = [x for x in lines if x[0] == at.map and a < x[1] < b and x[2][0] not in "MHI"]
    scores = {w[2]: w for _, _, w in inside if w[0] == "P"}
    i = next(i for i, x in enumerate(lines) if x[0] == at.map and x[1] >= b and x[2][0] in "PC")
    t = lines[i][1]
    gone = {id(x) for x in inside}
    return [x for x in lines[:i] if id(x) not in gone] + [(at.map, t, ["P", hexed(t)] + w[2:]) for w in scores.values()] + lines[i:]


def silence(seconds, *stop, after=0.5):
    """A player hears nothing for so many seconds. `stop`: his program says for how many milliseconds it stood still, and for how many of them
    it computed. That was after it had read the last message, but the line stands in front of it, with the time of the one before."""
    def run(lines, at):
        times = [t for k, t, w in lines if k == at.map and w[0] == "C"]
        n = bisect.bisect_left(times, at.first + after)
        lines = deaf(lines, at, times[n], min(times[n] + seconds, at.last - 0.1))
        if stop:
            i = next(i for i, x in enumerate(lines) if x[0] == at.map and x[1] == times[n])
            lines.insert(i, (at.map, times[n - 1], ["H", hexed(times[n - 1]), *map(str, stop)]))
        return lines
    return run


def both(first, second):
    return lambda lines, at: second(first(lines, at), at)


def late(counted, heard, stop=(), before="C"):
    """The server counts client0 in only when it has waited for him for so many seconds in the longest map, and he hears something only after
    so many. `stop`: how his program stood still. It says so before the last message of the map before, or before the new map (M)."""
    def server(lines, at):
        return [(k, t, ["W"] + w[1:3] if slot0(w) and k == at.map and t < at.begin + counted else w) for k, t, w in lines]

    def player(lines, at):
        lines = deaf(lines, at, -1.0, at.begin + heard)
        i = next(i for i, x in enumerate(lines) if x[0] == at.map)
        if stop:
            i = next(j for j in range(i, 0, -1) if lines[j][2][0] == before)
            k, t, _ = lines[i - 1]
            lines.insert(i, (k, t, ["H", hexed(t), *map(str, stop)]))
        return lines
    return {SERVER: server, FIRST: player}


def brief(lines, at):
    """The longest map is over after five seconds. If a program stood still in the rest of it, that was on the way into the next one."""
    return [(k, t, w) for k, t, w in lines if k != at.map or t < at.begin + 5 or w[0] in "MHIT"]


def asleep(lines, at):
    """A player hears nothing of the longest map, because the machine stopped his program for two and a half seconds."""
    i = next(i for i, x in enumerate(lines) if x[0] > at.map)
    t = next(t for k, t, _ in reversed(lines[:i]) if k < at.map)
    return [x for x in lines[:i] if x[0] != at.map or x[2][0] in "HI"] + [(at.map, t, ["H", hexed(t), "2500", "0"])] + lines[i:]


def message(change):
    """Changes the messages of the longest map: a list of the lines that belong to each."""
    def run(lines, at):
        a = next(i for i, x in enumerate(lines) if x[0] == at.map and x[2][0] == "C")
        b = next((i for i, x in enumerate(lines) if x[0] > at.map), len(lines))
        starts = [i for i in range(a, b) if lines[i][2][0] == "C"] + [b]
        blocks = [lines[i:j] for i, j in zip(starts, starts[1:])]
        change(blocks, len(blocks) // 2)
        return lines[:a] + [x for block in blocks for x in block] + lines[b:]
    return run


def swap(blocks, i):
    blocks[i], blocks[i + 1] = blocks[i + 1], blocks[i]


def lose(blocks, i):
    """What the player said and the scores of the next message are among these lines too."""
    blocks[i] = [x for x in blocks[i] if x[2][0] not in "CENF"]


def nudge(blocks, i):
    k, t, w = blocks[i][0]
    blocks[i][0] = k, t, larger(1, 0.004)(w)


def scores_more(lines, at):
    """Half a second after client0 came into the longest map the server counts 50 points more for him. Or a player hears of that."""
    his = [x[0] == at.map and x[2][:1] == ["P"] and x[2][2] == "0" for x in lines]
    i = next(i for i, x in enumerate(lines) if x[0] == at.map and x[1] > at.first + 0.5)
    more, t = larger(3, 50), lines[i][1]
    # Whoever comes into the map only now has not heard of the old number.
    old = [x for x, p in zip(lines[:i], his) if p][-1:]
    return lines[:i] + [(k, t, more(["P", hexed(t)] + w[2:])) for k, _, w in old] + [(k, t, more(w) if p else w) for (k, t, w), p in zip(lines[i:], his[i:])]


def beside(w):
    """All players on the screen stand 40 units beside their places."""
    return [hexed(check.f32(x) + 40) if i % 4 == 3 else x for i, x in enumerate(w)]


def renamed(lines, at):
    """The map after the longest one is another one."""
    return [(k, t, w[:4] + ["lq_e9m9"] if w[0] == "M" and k == at.map + 1 else w) for k, t, w in lines]


def adds(*words):
    """A line at the end."""
    return lambda lines, at: lines + [(lines[-1][0], at.last, list(words))]


def talk(which, change):
    """Changes a line that somebody said: the first (0) or the last (-1) on the console of a player or in the report of the server."""
    def run(lines, at):
        text = [x if isinstance(x, str) else " ".join(x[2][2:]) if x[2][0] == "T" else "" for x in lines]
        i = [i for i, x in enumerate(text) if check.TALK.fullmatch(check.plain(x))][which]
        return lines[:i] + change(lines[i]) + lines[i + 1:]
    return run


NOBODY = "0" * 8
# What is wrong, what the judge has to say, and how it gets into which files. client0 has slot 0. client2 is QuakeSpasm.
FAULTS = [(f"{name} is one too much", f"x {name}", {CLIENTS: every("C", larger(i, 1))}) for i, name in enumerate(check.OWN, 3)]
FAULTS += [(f"the {name} of players is another one", f"x {name}", {CLIENTS: every("E", larger(i, 1))}) for i, name in enumerate(check.LOOK, 3)]
FAULTS += [
    ("players look 3 degrees too far down", "x angles", {CLIENTS: every("E", larger(11, 3.0))}),
    ("players look 3 degrees too far to the left", "x angles", {CLIENTS: every("E", larger(12, 3.0))}),
    ("players stand one unit beside their places", "x place", {CLIENTS: every("E", larger(8, 1.0))}),
    ("a player is not in the messages to himself", "client1 .* x missing", {r"client1\.report": without(lambda at, k, t, w: w[0] == "E" and w[2] == "2")}),
    ("somebody stays on the screen who is not in the messages any more", "client0 .* x shown too long",
     {FIRST: without(lambda at, k, t, w: w[0] == "E" and w[2] == "1" and k == at.map and t > at.middle)}),
    ("a player in the message is not on the screen", "client0 .* x not shown", {FIRST: every("F", lambda w: w[:max(2, len(w) - 4)])}),
    ("players stand beside their places on the screen", "client0 .* x shown elsewhere", {FIRST: every("F", beside)}),
    ("an older message comes after a newer one", "client0 .* x order", {FIRST: message(swap)}),
    ("a message has a time that the server never had", "client0 .* x time", {FIRST: message(nudge)}),
    ("a player is in another map", "client0 .* x map", {FIRST: renamed}),
    ("a player hears of a wrong number of places", "client0 .* x serverinfo", {FIRST: every("M", larger(3, 1))}),
    ("scores are wrong", "x scores", {CLIENTS: every("P", lambda w: w if w[3] == "-" else larger(3, 5)(w))}),
    ("colours are wrong", "x scores", {CLIENTS: every("P", lambda w: w if w[3] == "-" else larger(4, 1)(w))}),
    ("names are wrong", "x scores", {CLIENTS: every("P", lambda w: w if w[3] == "-" else w[:-1] + ["x" + w[-1]])}),
    ("the players do not hear of new points", "x scores", {SERVER: scores_more}),
    ("a player does not hear in a new map who else plays", "client0 .* x scores", {FIRST: without(lambda at, k, t, w: w[0] == "P" and w[2] == "1" and k == at.map)}),
    ("a player hears that somebody has come, but never his name", "client0 .* x scores",
     {FIRST: every("P", lambda w: w if w[2] != "1" or w[3] == "-" else w[:3] + ["0", "0", "unconnected"])}),
    ("a player hears nothing in a map", "heard nothing from", {FIRST: without(lambda at, k, t, w: k == at.map)}),
    ("a player hears nothing for a while", "heard nothing from", {FIRST: silence(1.5)}),
    ("a player hears nothing for a while, and his program stood still only before that", "heard nothing from",
     {FIRST: both(silence(0.5, 1500, 0), silence(1.5, after=2.5))}),
    ("a program computes instead of listening", "heard nothing from", {FIRST: silence(1.5, 1500, 1500)}),
    ("a player comes into a map late", "came into the game only after", late(2.2, 2.2)),
    ("a player never comes into a map", "did not come into the game in",
     {SERVER: lambda lines, at: [(k, t, ["W"] + w[1:3] if slot0(w) and k == at.map else w) for k, t, w in lines]}),
    ("the server forgets a player", "client0 .* heard nothing of",
     {SERVER: without(lambda at, k, t, w: slot0(w) and (k, t) > (at.map, at.middle)), FIRST: without(lambda at, k, t, w: (k, t) > (at.map, at.middle))}),
    ("a player does not go along into the next map", "client0 .* did not come along",
     {SERVER: without(lambda at, k, t, w: slot0(w) and k > at.map), FIRST: without(lambda at, k, t, w: k > at.map)}),
    ("a player hears nothing at all", "client0 .* never played", {FIRST: lambda lines, at: []}),
    ("a line of talk is lost", "client0 .* did not hear '", {r"client0\.log": talk(0, lambda x: [])}),
    ("a player hears what nobody said", "client0 .* did not hear .* but 'bot1: tick 99'", {r"client0\.log": talk(0, lambda x: ["bot1: tick 99", x])}),
    ("a line of talk comes twice", "client0 .* heard .* twice", {r"client0\.log": talk(-1, lambda x: [x, x])}),
    ("the server does not hear what a player says", "client. .* the server did not hear it",
     {SERVER: without(lambda at, k, t, w: w[0] == "T" and check.plain(" ".join(w[2:])) == at.line)}),
    ("the server hears twice what a player says", "client. .* the server heard it twice", {SERVER: talk(-1, lambda x: [x, x])}),
    ("a player says nothing", r"not a word from \['bot0'\]", {SERVER: without(lambda at, k, t, w: w[0] == "T" and "bot0: tick" in " ".join(w))}),
    ("somebody is not in every map", "not everybody was in every map", {SERVER: without(lambda at, k, t, w: slot0(w) and k == at.map + 1)}),
    ("the server runs a map that nobody asked for", "nobody asked for one of the maps", {SERVER: renamed}),
    ("the server runs a map too few", "maps, wanted", {SERVER: lambda lines, at: [x for x in lines if x[0] < lines[-1][0]]}),
    ("a program stops for six seconds", "client0 stood still for 6.0 seconds", {FIRST: adds("H", NOBODY, "6000", "0")}),
    ("a program computes for four seconds", "server computed for 4.0 seconds", {SERVER: adds("H", NOBODY, "4000", "4000")}),
    ("a program complains", "client1: Host_Error", {r"client1\.log": lambda lines, at: lines + ["Host_Error: something"]}),
    ("a player's program writes no report", "client1 .* ended before it wrote a report", {r"client1\.report": lambda lines, at: None}),
    ("the server writes no report", "the server ended before it wrote a report", {SERVER: lambda lines, at: None}),
]
HARMLESS = [
    ("a message is lost", {FIRST: message(lose)}),
    ("a player hears nothing for a moment", {FIRST: silence(0.5)}),
    ("the machine stops a program, and it hears of new points only afterwards",
     {SERVER: scores_more, CLIENTS: scores_more, FIRST: silence(3, 3000, 0, after=0.4)}),
    ("the machine stops a program twice in a row", {FIRST: both(silence(1.5, 1500, 0), silence(1.5, 1500, 0, after=2.0))}),
    ("the machine stops a program, and the word that the map changes gets lost", late(4.2, 4.2, (1500, 0))),
    ("the machine stops a program that has just said it is ready for the map", late(1, 2.5, (1500, 0), "M")),
    ("the machine stops a program, and it misses a map that is over soon", {SERVER: both(brief, late(4.9, 0)[SERVER]), CLIENTS: brief, FIRST: asleep}),
    ("QuakeSpasm draws a bar in front of a line of talk", {r"client2\.log": talk(0, lambda x: ["\x1d" + "\x1e" * 36 + "\x1f" + x])}),
]
# The same for a game with a chainsaw that ends by the clock. In the end bot0 dies with it in his hands. bot2 and bot3 touch.
SAWS = [
    ("a player hears no saw", "client0 .* heard no saw", {FIRST: every("N", lambda w: None if "saw" in w[7] else w)}),
    ("a player does not see whom he touches", "client3 .* x missing", {r"client3\.report": without(lambda at, k, t, w: w[0] == "E" and w[2] == "3")}),
    ("the noise of the saw comes from elsewhere", "x sound place", {CLIENTS: every("N", larger(4, 100.0))}),
    ("the saw goes on when its owner is dead", "x saw goes on", {CLIENTS: every("N", lambda w: w if w[3] != "1" or w[7] in check.LOOPS else None)}),
    ("the clock of the server stands still", "the clock of the server went on for only", {SERVER: without(lambda at, k, t, w: t > at.first + 1)}),
    ("a text that the game wants does not come", "c0: 'bot0 committed suicide' is not in the log",
     {r"client0\.log": lambda lines, at: [x for x in lines if "committed suicide" not in x]}),
]
# And for a game with a player at the server.
HOST = [("the server does not hear what the player at it says", "the player at the server said .* the server did not hear it",
         {SERVER: without(lambda at, k, t, w: w[0] == "T" and check.plain(" ".join(w[2:])) == "host: tick 1")})]


def spot(reports):
    """Where the faults go: the map in which client0 was for longest, one between two others if there are so many, his first and last time there,
    a time in the middle, when the server began to wait for him, and the line of talk that somebody said longest before the end of a map."""
    stay = {}
    for k, t, w in reports["client0.report"]:
        if w[0] == "C":
            stay[k] = stay.get(k, (t, t))[0], t
    k = max(sorted(stay)[1:-1] or stay, key=lambda k: stay[k][1] - stay[k][0])
    first, last = stay[k]
    begin = min(t for j, t, w in reports["server.report"] if j == k and slot0(w))
    said = [(max(u for m, u, _ in lines if m == j) - t, f"bot{name[6]}: {' '.join(w[2:])}")
            for name, lines in reports.items() if name != "server.report" for j, t, w in lines if w[0] == "I" and j >= 0]
    return types.SimpleNamespace(map=k, first=first, last=last, middle=(first + last) / 2, begin=begin, line=max(said, default=(0, None))[1])


def unnoticed(folder, judge, faults, harmless=()):
    """What the judge does not notice, or takes for a fault although it is none. He gets a folder and says whether the game in it was good."""
    copy, bad = folder + ".spoiled", []
    texts = {}
    for name in os.listdir(folder):
        if name.endswith((".report", ".log")):
            with open(f"{folder}/{name}", encoding="latin-1", newline="\n") as f:
                texts[name] = f.read().split("\n")
    # The last line of a file ends with a line break too.
    reports = {name: parse(lines[:-1]) for name, lines in texts.items() if name.endswith(".report")}
    at = spot(reports)

    def verdict(changes, stops):
        """`stops`: with the lines that say when a program stood still. They would excuse some of the faults."""
        shutil.rmtree(copy, ignore_errors=True)
        os.mkdir(copy)
        for name, lines in texts.items():
            now = [x for x in reports[name] if stops or x[2][0] != "H"] if name in reports else lines
            for files, change in changes.items():
                if re.fullmatch(files, name):
                    now = change(now, at)
            if now is not None:
                with open(f"{copy}/{name}", "w", encoding="latin-1", newline="\n") as f:
                    f.write("".join(" ".join(x[2]) + "\n" for x in now) if name in reports else "\n".join(now))
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            good = judge(copy)
        return good, said.getvalue()

    _, before = verdict({}, False)
    for what, words, changes in faults:
        # If the machine stopped a program in this game, the judge may say the same without the fault. Then this game cannot tell.
        if not re.search(words, before) and not re.search(words, verdict(changes, False)[1]):
            bad.append(f"the comparison does not notice it if {what}")
    for what, changes in harmless:
        good, said = verdict(changes, True)
        if not good:
            bad.append(f"the comparison takes it for a fault if {what}: {said[said.index('     !'):][:200]}")
    shutil.rmtree(copy)
    return bad
