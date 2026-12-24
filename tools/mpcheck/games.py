"""The network games that tools/mpcheck.sh plays."""
from play import Game

GAMES = {
    # server and players of every kind, in every protocol
    "mix-qq-999": Game("q", "qq", protocol=999),
    "mix-qc-999": Game("q", "ccqq", protocol=999),
    "mix-qc-666": Game("q", "ccqq", protocol=666),
    "mix-qc-15": Game("q", "ccqq", protocol=15),
    "mix-cq-999": Game("c", "qqcc", protocol=999),
    "mix-cq-666": Game("c", "qqcc", protocol=666),
    "mix-cq-15": Game("c", "qqcc", protocol=15),
}
