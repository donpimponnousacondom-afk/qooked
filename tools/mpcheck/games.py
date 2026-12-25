"""The network games that tools/mpcheck.sh plays."""
import os
import re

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


def tour(maps, every, first=5.0):
    return [(first + i * every, f"changelevel {m}") for i, m in enumerate(maps)]


LQDM = [f"lqdm{i}" for i in range(2, 14)]
CAMPAIGN = ["lq_e0m1", "lq_e1m1", "lq_e2m5", "lq_e2m4", "lq_e1m4", "lq_e4m5", "start"]


def both(name, **how):
    """The same game with a server of each kind, because both have to give the same answers."""
    return {f"{name}-{kind}": Game(kind, **how) for kind in "qc"}


# Times are seconds since the player's program began. bot0 and bot1 have the same trousers, so they are a team.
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
    c1=["bot0: hello from zero", "bot0: secret from zero", "bot2: .*only for one", "no only for two", "^Client ping times", r"^ +\d+ bot0",
        r"^players: +3 active \(3 max\)", "bot1 committed suicide"],
    c2=["bot0: hello from zero", "no secret from zero", "bot1: .*only for two", "no only for one", "two is alone", "unpaused the game"])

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
    "listen-q": Game("q", "qcq", listen=True),
    "listen-c": Game("c", "qcq", listen=True),
    # all places taken
    "full-q": Game("q", "qqqqqqqqcccccccc"[:15], map="lqdm5", slots=16, seconds=15),
    "full-c": Game("c", "qqqqqqqqqqqqccc", map="lqdm5", slots=16, seconds=15, protocol=666),
    # every deathmatch map and the large maps of the campaign, everybody stays connected
    "maps-dm-q": Game("q", "qqc", map="lqdm1", seconds=35, extra={"server": tour(LQDM, 2.4)}),
    "maps-dm-c": Game("c", "qqc", map="lqdm1", seconds=35, extra={"server": tour(LQDM, 2.4)}),
    "maps-coop-q": Game("q", "qqc", map="start", cvars="coop 1;deathmatch 0", seconds=35, extra={"server": tour(CAMPAIGN, 4)}),
    "maps-coop-666": Game("q", "qqc", map="start", cvars="coop 1;deathmatch 0;skill 3", protocol=666, seconds=35, extra={"server": tour(CAMPAIGN, 4)}),
    "maps-coop-c": Game("c", "qqc", map="start", cvars="coop 1;deathmatch 0", protocol=666, seconds=35, extra={"server": tour(CAMPAIGN, 4)}),
    # rules
    "rules-team1": Game("q", "qqqq", cvars="teamplay 1"),
    "rules-team2": Game("q", "qqcc", cvars="teamplay 2"),
    "rules-time": Game("q", "qqc", cvars="timelimit 0.1;samelevel 0", seconds=20),
    "rules-time-c": Game("c", "qqc", cvars="timelimit 0.1;samelevel 0", seconds=20),
    "rules-frags": Game("q", "qqcqq", cvars="fraglimit 1", seconds=20),
    "rules-restart": Game("q", "qqc", seconds=20, extra={"server": [(6, "restart"), (10, "restart"), (14, "map lqdm3")]}),
    # bad lines
    "line-delay": Game("q", "qqc", relay="--delay 50 --jitter 10", smooth=True),
    "line-loss": Game("q", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, lag=7),
    "line-loss-c": Game("c", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, lag=7),
    "line-cut": Game("q", "qqc", relay="--delay 10 --cut 6 9", seconds=18, lag=6),
    # a fast screen, and the 20 messages a second of a real dedicated server
    "line-fast": Game("q", "qqc", smooth=True, fps=200, args={"server": ["-fps", "72"]}, extra={i: [(0, "host_maxfps 250")] for i in range(3)}),
    "line-tick": Game("q", "qqc", smooth=True, fps=144, args={"server": ["-fps", "20"]}, extra={i: [(0, "host_maxfps 200")] for i in range(3)},
                      relay="--delay 30 --jitter 10 --loss 2"),
    "line-tick-c": Game("c", "qqc", smooth=True, fps=144, args={"server": ["-fps", "20"]}, extra={i: [(0, "host_maxfps 200")] for i in range(3)},
                        relay="--delay 30 --jitter 10 --loss 2"),
    "line-none": Game("q", "qqc", smooth=True),
}
# What a player needs to come in gets lost by plan (relay.py says why the two servers have different plans): everybody asks again, and is in.
AGAIN, TWICE = "^still trying", r"^still trying(.|\n)*^still trying"
GAMES["join-q"] = Game("q", "qcqc", relay="--delay 20 --join request answer both requests", expect=expect(c0=[AGAIN], c1=[AGAIN], c2=[TWICE], c3=[TWICE]), lag=7)
GAMES["join-c"] = Game("c", "qcqc", relay="--delay 20 --join request answer requests request", expect=expect(c0=[AGAIN], c1=[AGAIN], c2=[TWICE], c3=[AGAIN]), lag=7)
GAMES |= both("talk", players="qcq", spread=0.7, bots=False, cvars="teamplay 1", extra=TALK, expect=TALK_HEARD)
GAMES |= both("talk15", players="qcq", spread=0.7, bots=False, cvars="teamplay 1", protocol=15, extra=TALK, expect=TALK_HEARD)
# One comes late, one leaves and returns, one dies without a goodbye, one stops for longer than the server waits, one for less.
GAMES |= both("leave", players="qqcqcq", slots=8, cvars="net_messagetimeout 3", late=0.7, seconds=18,
              extra={1: [(5, "disconnect"), (8, "connect @")], 2: [(5, "disconnect"), (8, "connect @")], 3: [(6, "die")], 4: [(6, "die")], 5: [(5, "hang 1.5")]},
              expect=expect(server=["bot3 removed", "bot4 removed"], c0=["bot3 left the server", "bot4 left the server"], c5=["no [Dd]isconnected"]))
GAMES |= both("hang", players="qqc", slots=4, cvars="net_messagetimeout 3", seconds=16, bots=False, lag=9,
              extra={1: [(5, "hang 6")], 2: [(5, "hang 6")]},
              expect=expect(server=["bot1 removed", "bot2 removed"], c0=["bot1 left the server"]))
# Two places, four want in; the fourth comes when one has left.
GAMES |= both("crowd", players="qqqcq", slots=2, seconds=16, spread=1, bots=False,
              extra={1: [(7, "disconnect")], 4: [(8, "connect @")], "absent": [2, 3, 4], "refused": [2, 3, 4]},
              expect=expect(c0=["bot4 joined the server"], c2=["Server is full"], c3=["Server is full"], c4=["Server is full"]))
GAMES |= both("kick", players="qqqc", slots=4, seconds=14, spread=0.7, bots=False,
              extra={"server": [(8, "kick bot1"), (9, "kick # 3 go away"), (10, "kick BOT3 bye")], 0: [(5, "kick bot3")]},
              expect=expect(c1=["Kicked by"], c2=["Kicked by .*: go away"], c3=["no Kicked by bot0", "Kicked by .*: bye"], c0=["bot1 left the server", "bot2 left the server"]))
GAMES |= both("ban", players="qcqc", slots=6, seconds=18, bots=False,
              extra={"server": [(4, "ban 127.0.0.1"), (4.1, "ban"), (11, "ban off"), (11.1, "ban")], 1: [(6, "disconnect"), (6.5, "connect @"), (13, "connect @")],
                     2: [(6, "disconnect"), (6.5, "connect @"), (13, "connect @")], "refused": [1, 2]},
              expect=expect(server=["Banning 127.0.0.1", "Banning not active"], c1=["You have been banned"], c2=["You have been banned"]))
# Damaged messages may throw a player out, never harm the program or somebody else. bot0 has a good line.
SEED = int(os.environ.get("SEED", 0))     # other damage
RETURN = [(3 + 0.8 * i, "connect @") for i in range(20)]
GAMES |= {f"foes-mangle{i}": Game("q", "qqqq", slots=6, seconds=20, protocol=p, relay=f"--mangle {m} --seed {SEED + i}", direct=(0,), cvars="net_messagetimeout 4",
                                  extra={1: RETURN, 2: RETURN, 3: RETURN, "refused": [1, 2, 3], "unchecked": [1, 2, 3]})
          for i, (p, m) in enumerate([(999, 0.3), (999, 5), (666, 1), (15, 1), (15, 10)])}
GAMES |= {f"foes-{k}": Game("q", "qqc", slots=8, seconds=20, hostile=k, cvars=c) for k, c in
          [("garbage", ""), ("player", "pausable 0")]}
# With pauses: they stop the clock while some players still turn, so nobody turns here.
GAMES["foes-crowd"] = Game("q", "qq", slots=8, seconds=22, late=10, hostile="crowd")
GAMES["foes-coop"] = Game("q", "qqc", slots=8, map="start", seconds=20, hostile="player garbage", cvars="coop 1;deathmatch 0", bots=False)
# A server that wants to harm the player who joins it.
GAMES |= {f"stranger-{k}": Stranger(k) for k in ("early", "joined", "endless", "broken")}
# The chainsaw of Qooked: who is killed by it, who hears it and where, and that it falls silent.
SAWED = "bot. (was cut down to size by|was sent home in several parcels by|went to pieces over|asked bot. for|is now bot.'s)"
GAMES |= both("saw", players="qqcq", map="lqdm1", saw=True, seconds=25, expect=expect(c0=[SAWED], c2=[SAWED]))
GAMES["saw-loss"] = Game("q", "qqqq", map="lqdm1", saw=True, seconds=60, lag=7, relay="--delay 20 --loss 10 --join request answer both requests",
                         expect=expect(c0=[SAWED, AGAIN], c1=[AGAIN], c2=[TWICE], c3=[TWICE]))
# Questions of other machines: test (players), test2 (rules), slist. QuakeSpasm's slist needs a network, there is none in a sandbox.
ASKED = [r"^bot0\n  frags: +-?\d+  colors:0 0  time:0\n +127\.0\.0\.1:\d+", r"^sv_gravity +800", r"^fraglimit +7", r"^sv_maxspeed +320"]
GAMES |= both("ask", players="qc", slots=5, spread=1, bots=False, cvars="hostname Queried;fraglimit 7",
              extra={0: [(4, "test @"), (7, "test2 @"), (10, "port PORT"), (10.1, "slist")], 1: [(4, "test @"), (7, "test2 @")]},
              seconds=14, expect=expect(c0=ASKED + [r"^Queried +lqdm1 +2/ 5"], c1=ASKED))
