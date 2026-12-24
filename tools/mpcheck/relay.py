#!/usr/bin/env python3
"""A bad line between Quake clients and a server on 127.0.0.1, as a UDP relay.
   relay.py PORT SERVER_PORT [--delay MS] [--jitter MS] [--loss PERCENT] [--dup PERCENT] [--seed N] [--cut FROM TO] [--mangle PERCENT]
Players connect to PORT. Delay is for one direction; jitter adds 0..MS to each datagram, which also changes their order.
--cut: nothing passes between these seconds. A server may name another port when it accepts, as QuakeSpasm does: the relay opens a
port of its own for it and changes the message. --mangle: so many datagrams of the game arrive with wrong bytes, but a right header."""
import argparse
import heapq
import random
import selectors
import signal
import socket
import struct
import sys
import time

a = argparse.ArgumentParser()
a.add_argument("port", type=int)
a.add_argument("server", type=int)
for name, kind in (("delay", float), ("jitter", float), ("loss", float), ("dup", float), ("mangle", float), ("seed", int)):
    a.add_argument("--" + name, type=kind, default=0)
a.add_argument("--cut", type=float, nargs=2, default=(0, 0))
a.add_argument("--quiet-connect", action="store_true", help="control messages always pass")
o = a.parse_args()
r = random.Random(o.seed)
sel = selectors.DefaultSelector()
fronts = {}         # port of the server: the socket that players talk to
backs = {}          # address of a player: the socket that talks to the server
wait = []           # (when, number, socket, address, data)
count = dict(passed=0, lost=0, doubled=0, damaged=0)
begun = time.monotonic()


def udp(port=0):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 4 << 20)
    s.bind(("127.0.0.1", port))
    s.setblocking(False)
    return s


def front(port, own=0):
    if port not in fronts:
        fronts[port] = udp(own)
        sel.register(fronts[port], selectors.EVENT_READ, ("front", port))
    return fronts[port]


def send(sock, to, data):
    now = time.monotonic()
    control = data[:1] == b"\x80"
    if o.cut[0] <= now - begun < o.cut[1] or (r.uniform(0, 100) < o.loss and not (control and o.quiet_connect)):
        count["lost"] += 1
        return
    n = 1
    if r.uniform(0, 100) < o.dup:
        n = 2
        count["doubled"] += 1
    for _ in range(n):
        count["passed"] += 1
        heapq.heappush(wait, (now + (o.delay + r.uniform(0, o.jitter)) / 1000, count["passed"], sock, to, data))


def stop(*_):
    print(count)
    sys.exit(0)


def damage(data):
    """Wrong bytes, pieces that are missing, doubled or cut off. The header says the new length, so that the program reads it."""
    if len(data) < 12 or data[0] & 0x80 or data[1] & 2 or r.uniform(0, 100) >= o.mangle:
        return data
    body = bytearray(data[8:])
    for _ in range(r.choice([1, 1, 2, 5])):
        at = r.randrange(len(body))
        way = r.randrange(6)
        if way < 2:
            body[at] = r.randrange(256)
        elif way == 2:
            body[at] ^= 1 << r.randrange(8)
        elif way == 3:
            body[at:at + r.randrange(1, 9)] = bytes(r.randrange(256) for _ in range(r.randrange(9)))
        elif way == 4:
            body[at:at] = body[at:at + r.randrange(1, 40)]
        elif len(body) > 1:
            del body[max(at, 1):]
    body = body[:1024] or b"\0"
    count["damaged"] += 1
    return data[:2] + struct.pack(">H", len(body) + 8) + data[4:8] + bytes(body)


signal.signal(signal.SIGTERM, stop)
front(o.server, o.port)
while True:
    pause = 1.0 if not wait else max(0, wait[0][0] - time.monotonic())
    for key, _ in sel.select(pause):
        side, who = key.data
        for _ in range(200):
            try:
                data, peer = key.fileobj.recvfrom(70000)
            except OSError:
                break
            if side == "front":
                if peer not in backs:
                    backs[peer] = udp()
                    sel.register(backs[peer], selectors.EVENT_READ, ("back", peer))
                send(backs[peer], ("127.0.0.1", who), damage(data))
            else:
                if len(data) >= 9 and data[0] == 0x80 and data[4] == 0x81:
                    port = struct.unpack("<i", data[5:9])[0]
                    data = data[:5] + struct.pack("<i", front(port).getsockname()[1]) + data[9:]
                if peer[1] in fronts:
                    send(fronts[peer[1]], who, damage(data))
    now = time.monotonic()
    while wait and wait[0][0] <= now:
        _, _, sock, to, data = heapq.heappop(wait)
        try:
            sock.sendto(data, to)
        except OSError:
            pass
