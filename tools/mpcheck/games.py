"""The network games that tools/mpcheck.sh plays."""
import re

from play import Game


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
    "line-loss": Game("q", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, lag=6),
    "line-loss-c": Game("c", "qqc", relay="--delay 30 --jitter 30 --loss 10 --dup 5", smooth=True, seconds=20, lag=6),
    "line-cut": Game("q", "qqc", relay="--delay 10 --cut 6 9", seconds=18, lag=6),
    "line-none": Game("q", "qqc", smooth=True),
}
