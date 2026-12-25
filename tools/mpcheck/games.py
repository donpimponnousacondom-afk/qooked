"""The network games that tools/mpcheck.sh plays."""
import itertools
import os
import re

import spoil
from play import Game
from stranger import Stranger


def expect(**wanted):
    """Checks console texts: server=[...], c0=[...]. A text that begins with "no " must not be there."""
    def run(folder, logs, server):
        bad = []
        for who, texts in wanted.items():
            log = logs["server" if who == "server" else "client" + who[1:]]
            for t in texts:
                if t.startswith("no "):
                    if re.search(t[3:], log, re.M):
                        bad.append(f"{who}: '{t[3:]}' should not be in the log")
                elif not re.search(t, log, re.M):
                    bad.append(f"{who}: '{t}' is not in the log")
        return bad
    return run


# When a server changes the map for the first time. Everybody has said something by then (see play.bot), and it has arrived, even if a busy
# machine stopped the programs meanwhile. What somebody says during a change may get lost.
FIRST = 6.0


def tour(players, maps, stay=2.0, first=FIRST, long=None):
    """A server that goes through these maps. It stays for so many seconds in each, counted from the moment when everybody is in, and for ten
    in `long`."""
    script, t = [], first
    for m in maps:
        script += [(t, f"changelevel {m}"), (t, f"players {players} {m}")]
        t += 10 if m == long else stay
    return script + [(t, "quit")]


def slow():
    """A server with five frames a second. Its clock goes on by 0.1 in each, the most that a frame may take, so it says the same times in every
    map. Every second map ends after a few frames, one more each time. In one of them the players have heard a single message by then, and the
    first one of the next map has the same time. It belongs into the reports all the same."""
    way, script, t = itertools.cycle(LQDM), [], FIRST
    for n in range(1, 10):
        script.append((t, f"changelevel {next(way)}"))
        t += 0.2 * n
        m = next(way)
        script += [(t, f"changelevel {m}"), (t, f"players 2 {m}")]
        t += 1.0
    return dict(bots=False, seconds=60, patience=4.0, args={"server": ["-fps", "5"]}, extra={"server": script + [(t, "quit")]})


def hurry(players, maps, gaps):
    """A server that goes on to the next map after so many seconds, while the players are still on their way into the one before. Every time
    it says something right before."""
    way, script, t = itertools.cycle(maps), [], FIRST
    for n, gap in enumerate(gaps):
        script += [(t, f"say number {n}"), (t, f"changelevel {next(way)}")]
        t += gap
        m = next(way)
        script += [(t, f"changelevel {m}"), (t, f"players {players} {m}")]
        t += 1.0
    return script + [(t, "quit")]


def numbers(count):
    """Whether every player heard so many numbers from the server, each of them once and in order."""
    def run(folder, logs, server):
        heard = {who: re.findall(r"<\w+> number (\d+)$", log, re.M) for who, log in logs.items() if who != "server"}
        return [f"{who} heard the numbers {' '.join(x)} of the server, wanted 0 to {count - 1}" for who, x in heard.items() if x != [str(i) for i in range(count)]]
    return run


LQDM = [f"lqdm{i}" for i in range(2, 14)]
CAMPAIGN = ["lq_e0m1", "lq_e1m1", "lq_e2m5", "lq_e2m4", "lq_e1m4", "lq_e4m5", "start"]
# An exit that somebody happens to walk into would change the map between two planned changes: here it kills him.
COOP = "coop 1;deathmatch 0;noexit 1"
# From the moment of the change until the slowest is in the game.
GAPS = [0, 0.02, 0.04, 0.06, 0.08, 0.1, 0.12, 0.14, 0.16, 0.18, 0.2, 0.23, 0.26, 0.3]


def both(name, **how):
    """The same game with a server of each kind, because both have to give the same answers."""
    return {f"{name}-{kind}": Game(kind, **how) for kind in "qc"}


# Times are seconds since everybody came in. bot0 and bot1 have the same trousers, so they are a team.
TALK = {
    0: [(3.0, "say hello from zero"), (3.2, "say_team secret from zero"), (5.0, "name Zero Cool"), (5.1, "color 4 5"),
        (6.0, 'say "quoted; text"'), (6.5, "pause"), (7.5, "pause"), (8.5, 'name "a name that is much too long for the list"'), (9.5, "god")],
    1: [(3.4, "say one speaks"), (4.0, "ping"), (4.4, "status"), (8.0, "tell bot2 only for two"), (9.0, "kill")],
    2: [(3.6, "say_team two is alone"), (4.2, "tell bot1 only for one"), (4.8, "color 13"), (9.5, "impulse 9"), (9.6, "give h 200")],
}
# Bronze letters arrive as #. Talk begins with a character that makes it beep, `tell` repeats the name, both as in C.
TALK_HEARD = expect(
    server=["bot0 entered the game", "bot0: hello from zero", "one speaks", "bot0 renamed to Zero Cool"],
    c0=["bot0: hello from zero", "bot0: secret from zero", "bot1: one speaks", "no only for", "no two is alone", "quoted; text",
        "Zero Cool paused the game", "bot1 committed suicide"],
    c1=["bot0: hello from zero", "bot0: secret from zero", "bot2: .*only for one", "no only for two", "^Client ping times", r"^ +\d+ (bot0|Zero Cool)",
        r"^players: +3 active \(3 max\)", "bot1 committed suicide"],
    c2=["bot0: hello from zero", "no secret from zero", "bot1: .*only for two", "no only for one", "two is alone", "unpaused the game"])

# Over a line that loses something a message may have to be sent three times, a second apart, and others wait behind it. The way into the
# game is a dozen messages; with the losses of --join it takes up to 13 seconds.
LOSS = dict(lag=7, patience=15, gap=2.0)

GAMES = {
    # server and players of every kind, in every protocol
    "mix-qq-999": Game("q", "qq", protocol=999),
    "mix-qc-999": Game("q", "ccqq", protocol=999),
    "mix-qc-666": Game("q", "ccqq", protocol=666),
    "mix-qc-15": Game("q", "ccqq", protocol=15),
    "mix-cq-999": Game("c", "qqcc", protocol=999),
    "mix-cq-666": Game("c", "qqcc", protocol=666),
    "mix-cq-15": Game("c", "qqcc", protocol=15),
    # a player at the server
    "listen-q": Game("q", "qcq", listen=True, spoil=(spoil.HOST,)),
    "listen-c": Game("c", "qcq", listen=True),
    # all places taken
    "full-q": Game("q", "qqqqqqqqcccccccc"[:15], map="lqdm5", slots=16, seconds=15),
    "full-c": Game("c", "qqqqqqqqqqqqccc", map="lqdm5", slots=16, seconds=15, protocol=666),
    # every deathmatch map and the large maps of the campaign, everybody stays connected
    "maps-dm-q": Game("q", "qqc", map="lqdm1", seconds=60, extra={"server": tour(3, LQDM)}),
    "maps-dm-c": Game("c", "qqc", map="lqdm1", seconds=60, extra={"server": tour(3, LQDM)}),
    # What spoil.py does to the reports of this game needs one long map.
    "maps-coop-q": Game("q", "qqc", map="start", cvars=COOP, seconds=60, extra={"server": tour(3, CAMPAIGN, 3.6, long="lq_e2m4")}, rounds=8, in_turn=2,
                        spoil=(spoil.FAULTS, spoil.HARMLESS)),
    "maps-coop-666": Game("q", "qqc", map="start", cvars=COOP + ";skill 3", protocol=666, seconds=60, extra={"server": tour(3, CAMPAIGN, 3.6)}),
    "maps-coop-c": Game("c", "qqc", map="start", cvars=COOP, protocol=666, seconds=60, extra={"server": tour(3, CAMPAIGN, 3.6)}),
    # The map changes again while players are on their way into it. A server of QuakeSpasm throws its own kind out of the game then, if
    # they are still loading ("CL_KeepaliveMessage: received a message"), so there only Qooked plays.
    "twice-q": Game("q", "qqc", map="start", cvars=COOP, seconds=60, extra={"server": hurry(3, ["lq_e4m1", "lq_e0m1", "start"], GAPS)}, expect=numbers(len(GAPS))),
    "twice-c": Game("c", "qqq", map="start", cvars=COOP, seconds=60, extra={"server": hurry(3, ["lq_e4m1", "lq_e0m1", "start"], GAPS)}, expect=numbers(len(GAPS))),
    "twice-slow-q": Game("q", "qc", **slow()),
    "twice-slow-c": Game("c", "qq", **slow()),
    # rules
    "rules-team1": Game("q", "qqqq", cvars="teamplay 1"),
    "rules-team2": Game("q", "qqcc", cvars="teamplay 2"),
    "rules-time": Game("q", "qqc", cvars="timelimit 0.1;samelevel 0", seconds=20, rounds=2),
    "rules-time-c": Game("c", "qqc", cvars="timelimit 0.1;samelevel 0", seconds=20, rounds=2),
    # Here is only one place to come in, and whoever comes kills the one who stands there. After that somebody has to press a button.
    "rules-frags": Game("q", "qqcqq", map="lq_e2m1", cvars="fraglimit 1;samelevel 1", seconds=20, bots=False, rounds=2,
                        extra={i: [(1 + t / 2, "-attack" if t % 2 else "+attack") for t in range(40)] for i in range(5)},
                        expect=expect(c0=[r"bot\d was telefragged by bot\d"])),
    # `map` sends everybody away.
    "rules-restart": Game("q", "qqc", seconds=20, rounds=4, extra={"server": [(6, "restart"), (10, "restart"), (14, "map lqdm3"), (14, "players 3 lqdm3")]}
                          | {i: [(12, "gone"), (12, "connect @")] for i in range(3)}),
    # bad lines. If the first message about the map overtakes the word that lets a player in, it has to come again, a second later.
    "line-delay": Game("q", "qqc", relay="--delay 50 --jitter 10", smooth=True, gap=2.0, patience=4.0),
    "line-loss": Game("q", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, **LOSS),
    "line-loss-c": Game("c", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, **LOSS),
    "line-cut": Game("q", "qqc", relay="--delay 10 --cut 6 9", seconds=18, lag=6, gap=5.0, patience=6.0),
    # a fast screen, and the 20 messages a second of a real dedicated server
    "line-fast": Game("q", "qqc", smooth=True, fps=200, args={"server": ["-fps", "72"]}, extra={i: [(0, "host_maxfps 250")] for i in range(3)}),
    "line-tick": Game("q", "qqc", smooth=True, fps=144, args={"server": ["-fps", "20"]}, extra={i: [(0, "host_maxfps 200")] for i in range(3)},
                      relay="--delay 30 --jitter 10 --loss 2", **LOSS),
    "line-tick-c": Game("c", "qqc", smooth=True, fps=144, args={"server": ["-fps", "20"]}, extra={i: [(0, "host_maxfps 200")] for i in range(3)},
                        relay="--delay 30 --jitter 10 --loss 2", **LOSS),
    "line-none": Game("q", "qqc", smooth=True),
}
# The map changes while messages get lost, those of the signon too. Before that the first words of all need more time.
GAMES |= both("line-maps", players="qqc", map="start", cvars=COOP, seconds=60, relay="--delay 20 --jitter 20 --loss 10 --dup 5",
              extra={"server": tour(3, ["lq_e1m1", "lq_e0m1", "start"], 3, 10)}, **LOSS)
# What a player needs to come in gets lost by plan (relay.py says why the two servers have different plans): everybody asks again, and is in.
AGAIN, TWICE = "^still trying", r"^still trying(.|\n)*^still trying"
GAMES["join-q"] = Game("q", "qcqc", relay="--delay 20 --join request answer both requests", expect=expect(c0=[AGAIN], c1=[AGAIN], c2=[TWICE], c3=[TWICE]), **LOSS)
GAMES["join-c"] = Game("c", "qcqc", relay="--delay 20 --join request answer requests request", expect=expect(c0=[AGAIN], c1=[AGAIN], c2=[TWICE], c3=[AGAIN]), **LOSS)
# Somebody walks through an exit, which takes everybody along at once, and in the next map through one with a table of results. He walks
# when his program must have heard into which direction `setpos` has turned him. Before that bot2 stands in front of a gate, and a text comes
# up in the middle of his screen. QuakeSpasm draws a bar around it on the console, and what bot0 says next stands right behind that.
GAMES |= both("exit", players="qqc", map="start", cvars="coop 1;deathmatch 0", seconds=60, bots=False,
              extra={"server": [(8, "players 3 lq_e1m1"), (15, "players 3 lq_e1m2"), (17, "quit")],
                     0: [(1, "setpos 304 -860 -20 0 270 0"), (1.2, "noclip"), (5, "say tick 1"), (5.5, "say tick 2"), (6, "+forward"),
                         (8, "players 3 lq_e1m1"), (8.1, "-forward"), (11, "setpos -192 944 476"), (14, "+attack"), (15, "players 3 lq_e1m2"), (15.1, "-attack")],
                     1: [(5.6, "+left"), (6.6, "+jump")],
                     2: [(1, "setpos 832 -816 0 0 270 0"), (5.6, "+right"), (6.6, "+forward")]},
              expect=expect(c1=["bot0 exited the level"], c2=[r"\x1f\x01?bot0: tick \d", "bot0 exited the level"]))
GAMES |= both("talk", players="qcq", bots=False, cvars="teamplay 1", extra=TALK, expect=TALK_HEARD)
GAMES |= both("talk15", players="qcq", bots=False, cvars="teamplay 1", protocol=15, extra=TALK, expect=TALK_HEARD)
# One comes late, one leaves and returns, one dies without a goodbye, one stops for less than the server waits, and in the next game two for
# longer.
GAMES |= both("leave", players="qqcqcq", slots=8, cvars="net_messagetimeout 6", late=0.7, seconds=18,
              extra={1: [(5, "disconnect"), (8, "connect @")], 2: [(5, "disconnect"), (8, "connect @")], 3: [(6, "die")], 4: [(6, "die")], 5: [(5, "hang 2.5")]},
              expect=expect(server=["bot3 removed", "bot4 removed"], c0=["bot3 left the server", "bot4 left the server"], c5=["no [Dd]isconnected"]))
GAMES |= both("hang", players="qqc", slots=4, cvars="net_messagetimeout 4", seconds=17, bots=False,
              extra={1: [(5, "hang 8")], 2: [(5, "hang 8")], "lost": [1, 2]},
              expect=expect(server=["bot1 removed", "bot2 removed"], c0=["bot1 left the server"]))
# Two places, four want in; the fourth comes when one has left. The server would notice that without a goodbye too, five seconds later.
GAMES |= both("crowd", players="qqqcq", slots=2, seconds=20, spread=1, in_turn=2, bots=False, cvars="net_messagetimeout 5",
              extra={1: [(7, "disconnect")], 4: [(12, "connect @"), (12, "players 2 lqdm1")], "absent": [2, 3, 4], "refused": [2, 3, 4]},
              expect=expect(c0=["bot4 joined the server"], c2=["Server is full"], c3=["Server is full"], c4=["Server is full"]))
# QuakeSpasm's server cannot say why to somebody who has not confirmed its last message, for example the one about the kick before his.
GAMES |= both("kick", players="qqqc", slots=4, seconds=19, in_turn=4, bots=False,
              extra={"server": [(7, "kick bot1"), (11, "kick # 3 go away"), (15, "kick BOT3 bye")], 0: [(5, "kick bot3")], "lost": [1, 2, 3]},
              expect=expect(c1=["Kicked by"], c2=["Kicked by .*: go away"], c3=["no Kicked by bot0", "Kicked by .*: bye"], c0=["bot1 left the server", "bot2 left the server"]))
GAMES |= both("ban", players="qcqc", slots=6, seconds=20, bots=False,
              extra={"server": [(3, "ban 127.0.0.1"), (3.1, "ban"), (12, "ban off"), (12.1, "ban")], 1: [(7, "disconnect"), (7.5, "connect @"), (16, "connect @")],
                     2: [(7, "disconnect"), (7.5, "connect @"), (16, "connect @")], "refused": [1, 2]},
              expect=expect(server=["Banning 127.0.0.1", "Banning not active"], c1=["You have been banned"], c2=["You have been banned"]))
# Damaged messages may throw a player out, never harm the program or somebody else. bot0 has a good line.
SEED = int(os.environ.get("SEED", 0))     # other damage
RETURN = [(3 + 0.8 * i, "connect @") for i in range(20)]
GAMES |= {f"foes-mangle{i}": Game("q", "qqqq", slots=6, seconds=20, protocol=p, relay=f"--mangle {m} --seed {SEED + i}", direct=(0,), cvars="net_messagetimeout 4",
                                  extra={1: RETURN, 2: RETURN, 3: RETURN, "refused": [1, 2, 3], "unchecked": [1, 2, 3]})
          for i, (p, m) in enumerate([(999, 0.3), (999, 5), (666, 1), (15, 1), (15, 10)])}
GAMES["foes-garbage"] = Game("q", "qqc", slots=8, seconds=20, hostile="garbage")
GAMES["foes-player"] = Game("q", "qqc", slots=8, seconds=20, hostile="player kicks", cvars="pausable 0")
# Silent connections take all other places, and then bot1 comes. He gets one of them when he asks again.
GAMES["foes-crowd"] = Game("q", "qq", slots=8, seconds=16, hostile="crowd", expect=expect(c1=[AGAIN]))
# With pauses: they stop the clock while some players still turn, so nobody turns here. A new start ends a pause, and later there are none.
# In a cooperative game everybody may kick everybody, so this attacker does not try.
GAMES["foes-coop"] = Game("q", "qqc", slots=8, map="start", seconds=20, rounds=4, hostile="player garbage", cvars="coop 1;deathmatch 0", bots=False,
                          extra={"server": [(4, "restart"), (8, "restart"), (11.9, "pausable 0"), (12, "restart")]})
# A server that wants to harm the player who joins it.
GAMES |= {f"stranger-{k}": Stranger(k) for k in ("early", "joined", "endless", "broken")}
# The chainsaw of Qooked: who is killed by it, who hears it and where, and that it falls silent.
GAMES |= both("saw", players="qqcq", map="lqdm1", saw=True, seconds=25)
GAMES["saw-loss"] = Game("q", "qqqq", map="lqdm1", saw=True, seconds=40, relay="--delay 20 --loss 10 --join request answer both requests",
                         expect=expect(c0=[AGAIN], c1=[AGAIN], c2=[TWICE], c3=[TWICE]), **LOSS)
# bot0 saws, and bot1 walks into it again and again. In the end bot0 dies with the saw in his hands. He says only once that he wants the
# saw. With 20 messages a second of each player none gets lost while a busy machine stops the server. bot2 and bot3 are inside each other:
# after `setpos` a player goes through everything until he says `noclip`.
SAWED = "bot1 (was cut down to size by|was sent home in several parcels by|went to pieces over|asked bot0 for|is now bot0's)"
GAMES |= both("saw-duel", players="qqcq", map="start", saw=True, seconds=20, in_turn=3, bots=False, cvars="coop 1;deathmatch 0;noexit 1",
              fps=20, args={"server": ["-fps", "72"]},
              extra={0: [(1, "setpos -1152 -672 10 0 0 0"), (1.2, "noclip"), (1.4, "aim 1"), (1.5, "impulse 1"), (4, "+attack"), (12, "kill")],
                     1: [(1, "setpos -1100 -672 10 0 180 0"), (1.2, "noclip"), (4, "+forward")],
                     2: [(1, "setpos -1088 -864 40 0 0 0")], 3: [(1, "setpos -1072 -864 40 0 180 0")]},
              expect=expect(**{f"c{i}": [SAWED, "bot0 committed suicide"] for i in range(4)}), spoil=(spoil.SAWS,))


def told(folder, logs, server):
    """A player of ULTRAQOOKED records what he gets: in front of the track of each map stands the line of the mode. No console says anything
    of it. QuakeSpasm reads a comment."""
    bad = []
    demo = open(f"{folder}/client0.save/told.dem", "rb").read()
    maps = demo.count(b"\x09//ultraqooked 1\n\0\x20")     # svc_stufftext, then svc_cdtrack
    if maps != 2:
        bad.append(f"client0: {maps} maps of ULTRAQOOKED in the recording instead of 2")
    for who, log in logs.items():
        # Before he joins, LibreQuake's settings name commands that QuakeSpasm does not have.
        said = re.search("Unknown command.*|.*ultraqooked.*|^//.*", log.split("Connection accepted")[-1], re.M)
        if said:
            bad.append(f"{who}: {said[0]}")
    return bad


GAMES["mode"] = Game("q", "qccq", cvars="ultraqooked 1", expect=told,
                     extra={"server": tour(4, ["lqdm2"], 4, 7), 0: [(4, "record told"), (7.5, "players 4 lqdm2"), (9, "stop")]})
# Questions of other machines: test (players), test2 (rules), slist. Qooked waits two seconds for each answer and only one and a half for those
# to slist, so they ask again. QuakeSpasm's slist needs a network, there is none in a sandbox.
ASKED = [r"^bot0\n  frags: +-?\d+  colors:0 0  time:0\n +127\.0\.0\.1:\d+", r"^sv_gravity +800", r"^fraglimit +7", r"^sv_maxspeed +320"]
ASK = [(t, x) for t in (3, 5.5, 8) for x in ("test @", "test2 @")]
GAMES |= both("ask", players="qc", slots=5, bots=False, cvars="hostname Queried;fraglimit 7",
              extra={0: ASK + [(10, "port PORT"), (10.1, "slist"), (12.5, "slist"), (15, "slist")], 1: ASK},
              seconds=17, expect=expect(c0=ASKED + [r"^Queried +lqdm1 +2/ 5"], c1=ASKED))
