#!/usr/bin/env python3
"""A bad line between Quake clients and a server on 127.0.0.1, as a UDP relay.
   relay.py PORT SERVER_PORT [--delay MS] [--jitter MS] [--loss PERCENT] [--dup PERCENT] [--seed N] [--cut FROM TO] [--mangle PERCENT]
            [--join PLAN ...]
Players connect to PORT. A server may name another port when it accepts them, as QuakeSpasm does: the relay opens a port of its own for it
and changes the message.
--delay: for one direction. --jitter: adds 0..MS to each datagram, which also changes their order.
--loss: so much of the game, in bursts. What is said again after a second is never lost more than twice in a row. What connects a player is
  never lost by chance, because he asks three times and then gives up.
--join: loses that by plan, see PLANS. The first plan is for the first player who appears, and so on.
--cut: nothing passes between these seconds.
--mangle: so many datagrams of the game arrive with wrong bytes, but a right header."""
import argparse
import collections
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
# Which requests of a player get lost, and which answers of the server. He repeats his request after 2.5 seconds and gives up when there is
# no answer to the third. Our server answers every request. QuakeSpasm's server does not, if it accepted him more than 2 seconds ago: it
# closes that connection, and only the next request opens another. So "both" is for our server only, with the other one he would not get in.
PLANS = {"none": ((), ()), "request": ((1,), ()), "answer": ((), (1,)), "requests": ((1, 2), ()), "both": ((1,), (1,))}
# Then each side sends three messages until he is in the game, the signon and the answers to it. Of each of them the last piece gets lost once,
# or what confirms it, in turn and the other way round for the next player. Our server cuts a long message into pieces, and of such a one
# the first piece gets lost as well.
SIGNON = 3
a.add_argument("--join", nargs="+", choices=PLANS, default=())
o = a.parse_args()
r = random.Random(o.seed)
sel = selectors.DefaultSelector()
fronts = {}         # port of the server: the socket that players talk to
backs = {}          # address of a player: the socket that talks to the server
wait = []           # (when, number, socket, address, data)
count = dict(passed=0, lost=0, doubled=0, damaged=0, planned=0)
still = 0.0         # for how many seconds a busy machine stopped this program
begun = time.monotonic()
# Of every PERIOD seconds a line that loses something is bad for BURST. What is said three times, a second apart, meets that twice at most.
PERIOD, BURST = 0.8, 0.35
asked = collections.Counter()       # (player, from him): how many datagrams of connecting
pieces = collections.defaultdict(list)      # (player, from him): (number of the message, first piece, last piece) for each piece
gone = set()        # what the plan has lost already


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


def control(data):
    return data[:1] >= b"\x80"


def planned(player, his, data):
    """Whether the plan of this player loses this datagram. `his`: it is from him, not to him."""
    number = list(backs).index(player)
    if number >= len(o.join) or len(data) < 8:
        return False
    if control(data):
        if data[4] != (1 if his else 0x81):
            return False
        asked[player, his] += 1
        return asked[player, his] in PLANS[o.join[number]][0 if his else 1]
    message, confirms, ends = data[1] & 1, data[1] & 2, data[1] & 8
    if not message and not confirms:
        return False
    sequence, sender = struct.unpack(">I", data[4:8])[0], his if message else not his
    sent = pieces[player, sender]
    if message and sequence == len(sent):
        sent.append((sent[-1][0] + sent[-1][2] if sent else 0, not sent or sent[-1][2], bool(ends)))
    this = player, sender, sequence
    if this not in wanted(player, sender) or this in gone or bool(message) != ((sequence + sender + number) % 2 == 0):
        return False
    gone.add(this)
    return True


def wanted(player, sender):
    """The pieces of the signon that have to get lost."""
    return {(player, sender, i) for i, (n, begins, ends) in enumerate(pieces[player, sender]) if n < SIGNON and (begins or ends)}


def send(sock, to, data, player, his):
    now = time.monotonic()
    if planned(player, his, data):
        count["planned"] += 1
        return
    unlucky = not control(data) and (now - begun) % PERIOD < BURST and r.uniform(0, 100) < o.loss * PERIOD / BURST
    if unlucky or o.cut[0] <= now - begun < o.cut[1]:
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
    print(f"stood still for {still:.2f} seconds")
    left = len(o.join) - min(len(o.join), len(backs))
    for player, plan in zip(backs, o.join):
        for his in True, False:
            left += sum(n > asked[player, his] for n in PLANS[plan][0 if his else 1])
            left += max(0, SIGNON - sum(ends for _, _, ends in pieces[player, his])) + len(wanted(player, his) - gone)
    if left:
        print("the plan was to lose", left, "more")
    sys.exit(left != 0)


def damage(data):
    """Wrong bytes, pieces that are missing, doubled or cut off. The header says the new length, so that the program reads it."""
    if len(data) < 12 or control(data) or data[1] & 2 or r.uniform(0, 100) >= o.mangle:
        return data
    body = bytearray(data[8:])
    for _ in range(r.choice([1, 1, 2, 5])):
        if not body:
            break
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
print("ready", flush=True)
while True:
    before = time.monotonic()
    pause = min(0.05, max(0, wait[0][0] - before)) if wait else 0.05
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
                    print("player", len(backs), flush=True)
                send(backs[peer], ("127.0.0.1", who), damage(data), peer, True)
            else:
                if len(data) >= 9 and control(data) and data[4] == 0x81:
                    port = struct.unpack("<i", data[5:9])[0]
                    data = data[:5] + struct.pack("<i", front(port).getsockname()[1]) + data[9:]
                if peer[1] in fronts:
                    send(fronts[peer[1]], who, damage(data), who, False)
    now = time.monotonic()
    while wait and wait[0][0] <= now:
        _, _, sock, to, data = heapq.heappop(wait)
        try:
            sock.sendto(data, to)
        except OSError:
            pass
    late = time.monotonic() - before - pause
    if late > 0.25:
        still += late
