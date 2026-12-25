#!/usr/bin/env python3
"""Somebody who wants to break a Quake server on 127.0.0.1.
   hostile.py PORT SECONDS KIND...
garbage: random datagrams, and control messages with nonsense in them.
crowd: as soon as the server has a player, connections that never say anything take all other places. One of them asks again and again. When
the server has given it the place of another one, which was silent for five seconds, this says "now somebody may come": he will get one in the
same way. After ten seconds of silence they all lose their places.
player: connects properly, comes into the game and then sends commands that he may not use, broken messages and floods of talk, up to
one message with thousands of the same command, before he is in the game or later. kicks: he also tries to throw others out.
Prints what the server answered; ends with 0 unless the server stopped answering."""
import random
import socket
import struct
import sys
import time

port, seconds, kinds = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3:]
begun = time.monotonic()
end = begun + seconds
r = random.Random(1)
server = ("127.0.0.1", port)


def udp():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.settimeout(0.5)
    return s


def control(body):
    return struct.pack(">I", 0x80000000 | (len(body) + 4)) + body


def noise(n):
    return bytes(r.randrange(256) for _ in range(n))


LINES = [b"quit", b"map e1m1", b"changelevel lqdm2", b"restart", b"ban 127.0.0.1", b"ban", b"god", b"noclip", b"fly",
         b"notarget", b"give h 99999", b"give 9", b"give", b"setpos 0 0 0", b"setpos nan inf 1e39", b"sv_gravity 0", b"exec config.cfg", b"save x", b"load x",
         b"stuffcmds", b"name", b"name \"\"", b"name \"\n\x1b[31m\x07red\"", b"name " + b"x" * 900, b"name \"\xff\xfe\x80\x01\"", b"name ;quit", b"color", b"color 99999 -7",
         b"color nan", b"say", b"say \"", b"say \x1b]0;title\x07 \xff\xfe", b"say " + b"y" * 1900, b"say_team " + b"z" * 1900, b"tell", b"tell bot0", b"tell x " + b"w" * 1900,
         b"spawn", b"spawn 5", b"begin", b"prespawn", b"prespawn 77", b"status", b"ping", b"kill", b"pause", b"pause", b"%s%n%d", b"saysay", b"kickx", b"", b" ", b"\"",
         b"//", b";", b"kill;quit", b"rcon x", b"download maps/start.bsp"]
if "kicks" in kinds:
    LINES += [b"kick bot0", b"kick # 1"]


class Player:
    """As much of the protocol as it takes to come into the game."""

    def __init__(self, s):
        self.s, self.seq, self.unseq, self.heard = s, 0, 0, time.monotonic()
        self.to = server

    def reliable(self, body):
        self.s.sendto(struct.pack(">HHI", 0x0009, len(body) + 8, self.seq) + body, self.to)
        self.seq += 1

    def loose(self, body):
        self.s.sendto(struct.pack(">HHI", 0x0010, len(body) + 8, self.unseq) + body, self.to)
        self.unseq += 1

    def listen(self, how_long):
        until = time.monotonic() + how_long
        while time.monotonic() < until:
            self.s.settimeout(max(0.001, until - time.monotonic()))
            try:
                d = self.s.recv(70000)
            except OSError:
                return
            self.heard = time.monotonic()
            if len(d) >= 8 and d[1] & 1:
                self.s.sendto(struct.pack(">HHI", 0x0002, 8, struct.unpack(">I", d[4:8])[0]), self.to)


def join():
    s = udp()
    for _ in range(6):
        s.sendto(control(b"\x01QUAKE\0\x03"), server)
        try:
            d = s.recv(2000)
        except OSError:
            continue
        if len(d) >= 9 and d[4] == 0x81:
            p = Player(s)
            p.to = ("127.0.0.1", struct.unpack("<i", d[5:9])[0])
            return p
        print("refused:", d[5:60])
        time.sleep(0.3)
    return None


def accepted(s):
    """Asks for a place. There is no answer if the server has just taken one away from somebody who is silent."""
    s.sendto(control(b"\x01QUAKE\0\x03"), server)
    try:
        return s.recv(2000)[4] == 0x81
    except OSError:
        return False


def players():
    """How many the server has. It tells its address, its name and the map first."""
    s = udp()
    s.sendto(control(b"\x02QUAKE\0\x03"), server)
    try:
        return s.recv(2000)[5:].split(b"\0", 3)[3][0]
    except OSError:
        return 0


def player():
    p = join()
    while p is None and time.monotonic() < end - 1:
        time.sleep(0.5)
        p = join()
    if p is None:
        return
    began = time.monotonic()
    p.listen(0.5)
    global manner
    manner = (manner + 1) % 6
    for line in (b"prespawn", b"name \"foe\"", b"color 3 4", b"spawn ", b"begin"):
        p.reliable((b"\x04" + line + b"\0") * (4000 if manner == 5 and line == b"spawn " else 1))
        p.listen(0.25)
    life = r.uniform(1.5, 4)
    while time.monotonic() - began < life and time.monotonic() < end and time.monotonic() - p.heard < 2:
        if manner == 0:         # commands he may not use
            p.reliable(b"\x04" + r.choice(LINES) + b"\0")
        elif manner == 1:       # a flood of talk and commands
            p.reliable(b"".join(b"\x04" + r.choice([b"say flood " + noise(20).replace(b"\0", b"a"), b"status", b"ping", b"kill", b"name foe%d" % r.randrange(99)]) + b"\0" for _ in range(12)))
        elif manner == 2:       # movement with nonsense numbers
            p.loose(b"\x03" + noise(4) + noise(6 + 6 + 2) if r.random() < 0.5 else b"\x03" + struct.pack("<f", r.choice([float("nan"), float("inf"), -1e38])) + noise(14))
        elif manner > 3:        # as much of one command as a message holds
            line = b"\x04" + r.choice([b"kill", b"say x", b"say " + b"y" * 1000, b"pause", b"name foe", b"color 1", b"spawn"]) + b"\0"
            p.reliable(line * (60000 // len(line)))
        else:                   # no message at all
            (p.loose if r.random() < 0.7 else p.reliable)(noise(r.choice([1, 3, 20, 400, 1024])))
        p.listen(0.02)
    if r.random() < 0.3:
        p.loose(b"\x02")
    print("player", manner, "lived", round(time.monotonic() - began, 1))


def garbage(s):
    for _ in range(40):
        way = r.randrange(7)
        if way == 0:
            d = noise(r.choice([0, 1, 3, 4, 7, 8, 9, 40, 1400, 9000]))
        elif way == 1:
            d = control(noise(r.choice([0, 1, 2, 9, 100])))
        elif way == 2:
            d = control(bytes([r.choice([1, 2, 3, 4])]) + noise(r.randrange(12)))
        elif way == 3:
            d = control(r.choice([b"\x01QUAKE", b"\x01QUAKE\0", b"\x01QUAKE\0\x02", b"\x02QUAKE\0", b"\x03\xff", b"\x03\x10", b"\x03", b"\x04" + b"a" * 3000, b"\x04\0", b"\x04sv_gravity"]))
        elif way == 4:
            d = struct.pack(">I", r.randrange(1 << 32)) + noise(r.randrange(30))
        elif way == 5:
            d = struct.pack(">HHI", r.choice([1, 2, 8, 9, 16, 0xffff]), r.choice([0, 7, 8, 9, 60000]), r.choice([0, 1, 0xffffffff])) + noise(r.randrange(30))
        else:
            d = control(b"\x81" + noise(4))
        s.sendto(d, server)


silent, full = [], False
manner = -1
g = udp()
while time.monotonic() < end:
    if "garbage" in kinds:
        garbage(g)
    if "crowd" in kinds and not full:
        if silent and accepted(silent[-1]):
            print("now somebody may come", flush=True)
            full = True
        elif not silent and players():
            silent = [udp() for _ in range(40)]
            for s in silent:
                s.sendto(control(b"\x01QUAKE\0\x03"), server)
    if "player" in kinds:
        player()
    else:
        time.sleep(0.02)
# It has to answer still.
s = udp()
for _ in range(10):
    s.sendto(control(b"\x02QUAKE\0\x03"), server)
    try:
        print("the server says", s.recv(2000)[5:])
        sys.exit(0)
    except OSError:
        pass
print("the server is silent")
sys.exit(1)
