#!/usr/bin/env python3
"""A server that wants to harm whoever joins it, and the check that it cannot. Part of tools/mpcheck.sh.
   stranger.py PORT KIND FOLDER      the server alone, on 127.0.0.1, for two minutes
early: before the signon ends, texts for the console that would write files and spoil the settings; joined: the same in a running game. When
all have arrived it says goodbye.
endless: a signon that never ends, with as much data as the line takes and always new names, and then a message without an end. When the
player comes back after that it says goodbye.
broken: nonsense in every message.
The player's files lie in FOLDER/a/b/save, so that a way out of there by ../ leads to a place that the check looks at."""
import hashlib
import os
import random
import shutil
import socket
import struct
import subprocess
import sys
import time

DISCONNECT = 2
PRINT, STUFFTEXT, SERVERINFO, CENTERPRINT, SIGNONNUM, ACHIEVEMENT = 8, 9, 11, 26, 25, 52


class Stranger:
    """A game against such a server."""

    def __init__(self, kind):
        self.kind = kind


# The server

class Line:
    """The connection to a player: reliable messages one after the other, each piece until it is acknowledged."""

    def __init__(self, sock):
        self.sock, self.to, self.joins, self.seq, self.loose_seq, self.next = sock, None, 0, 0, 0, 0
        self.said = b""

    def hear(self, seconds):
        """What arrives in this time. True if a piece of ours was acknowledged or somebody joined."""
        until = time.monotonic() + seconds
        while True:
            self.sock.settimeout(max(0.0005, until - time.monotonic()))
            try:
                d, sender = self.sock.recvfrom(70000)
            except OSError:
                return False
            if len(d) > 4 and d[0] & 0x80:
                if d[4] == 1:
                    self.to, self.seq, self.loose_seq, self.next, self.said = sender, 0, 0, 0, b""
                    self.joins += 1
                    answer = b"\x81" + struct.pack("<i", self.sock.getsockname()[1])
                    self.sock.sendto(struct.pack(">I", 0x80000000 | (len(answer) + 4)) + answer, sender)
                    return True
                continue
            if len(d) < 8 or sender != self.to:
                continue
            kind, _, seq = struct.unpack(">HHI", d[:8])
            if kind & 2 and seq == self.seq - 1:
                return True
            if kind & 1:
                self.sock.sendto(struct.pack(">HHI", 2, 8, seq), sender)
                if seq == self.next:
                    self.said += d[8:]
                    self.next += 1
            if time.monotonic() > until:
                return False

    def reliable(self, body, end=True):
        """False if the player is gone or has joined again."""
        joins = self.joins
        for at in range(0, len(body), 30000):
            piece = body[at:at + 30000]
            kind = 9 if end and at + 30000 >= len(body) else 1
            for _ in range(100):
                self.sock.sendto(struct.pack(">HHI", kind, len(piece) + 8, self.seq) + piece, self.to)
                self.seq += 1
                heard = self.hear(0.1)
                if self.joins != joins:
                    return False
                if heard:
                    break
                self.seq -= 1
            else:
                return False
        return True

    def loose(self, body):
        try:
            self.sock.sendto(struct.pack(">HHI", 16, len(body) + 8, self.loose_seq) + body, self.to)
        except OSError:
            pass
        self.loose_seq += 1


def text(kind, s):
    return bytes([kind]) + s + b"\0"


def serverinfo(models=(b"maps/start.bsp", b"progs/player.mdl"), sounds=(b"weapons/r_exp3.wav",)):
    return struct.pack("<BiBB", SERVERINFO, 666, 4, 0) + b"Trap\0" + b"".join(x + b"\0" for x in models) + b"\0" + b"".join(x + b"\0" for x in sounds) + b"\0"


def join(line):
    """The whole way into the game. The map is one of the player's own. Like FTE, QSS and vkQuake it sends none before its question is answered."""
    ok = line.reliable(text(STUFFTEXT, b"cmd pext\n"))
    for words, then in ((b"pext", serverinfo() + b"\x05\x01\x00" + bytes([SIGNONNUM, 1])), (b"prespawn", bytes([SIGNONNUM, 2])),
                        (b"spawn", bytes([SIGNONNUM, 3])), (b"begin", b"")):
        until = time.monotonic() + 10
        while ok and words not in line.said and time.monotonic() < until:
            line.hear(0.02)
        ok = ok and words in line.said and (not then or line.reliable(then))
    return ok


def harm(folder):
    here = folder.encode()
    return [b"record_now ../x0 0", b"record_now ../../x1 0", b"record_now ../../../x2 0", b"record_now " + here + b"/x3 0", b"record ../x4", b"record x5", b"stop",
            b"writeconfig ../x6", b"writeconfig s0.sav", b"writeconfig x7", b"condump", b"save s0", b"save ../x8", b"unbindall; resetall; writeconfig",
            b"unbindall\nresetall\nwriteconfig\n", b"bind x quit", b"alias bf \"quit now\"", b"bf", b"alias v_idlescale \"quit now\"", b"v_idlescale 0", b"seta x9 1",
            b"exec autoexec.cfg", b"sensitivity 99", b"name thief", b"-mlook", b"r_reference 1", b"host_timescale 5", b"connect 127.0.0.1:9", b"playdemo demo1", b"map start",
            b"game x10", b"disconnect", b"quit now", b"quit"]


def serve(port, kind, folder):
    r = random.Random(4)
    end = time.monotonic() + 120
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.bind(("127.0.0.1", port))
    line = Line(sock)
    joins, number, sent, since = 0, 0, 0, 0.0
    clock = 1.0
    texts = harm(folder)
    while time.monotonic() < end:
        if line.joins == 0:
            line.hear(0.1)
            continue
        if line.joins != joins:
            joins, since, number = line.joins, time.monotonic(), 0
            print("somebody joined")
            line.reliable(text(PRINT, b"\x02Welcome\n"))
            todo = list(texts)
            if kind == "joined":
                print("in the game:", join(line))
            if kind == "endless" and joins > 1:
                line.reliable(bytes([DISCONNECT]))
        if kind in ("early", "joined"):
            if kind == "joined":        # the time, and the player's own body: this is what a running game sends
                clock += 0.05
                line.loose(b"\x07" + struct.pack("<f", clock) + b"\x80\x01")
            if todo:
                if line.reliable(text(STUFFTEXT, todo.pop(0) + b"\n")) and not todo:
                    print("all texts have arrived")
                    line.reliable(text(STUFFTEXT, b";" * 60000))
                    line.reliable(text(STUFFTEXT, b"wait;" * 12000))
                    line.reliable(bytes([DISCONNECT]))
            line.hear(0.05)
        elif kind == "endless":
            number += 1
            what = number % 8
            if what == 0 and number % 400 == 0:
                new = [b"%d" % (number * 5000 + i) for i in range(2000)]
                line.reliable(serverinfo([b"maps/start.bsp"] + new, new))
            elif what == 1:
                line.loose(text(STUFFTEXT, b"play " + b" ".join(b"%d" % (number * 5000 + i) for i in range(500))))
            elif what == 2:
                line.loose(text(STUFFTEXT, b"echo " + b"y" * 50000))
            elif what == 4:
                line.loose(text(STUFFTEXT, b"play %d" % number + b"l" * 60000))
            elif what == 3:
                line.loose(text(CENTERPRINT, b"z" * 50000))
            elif time.monotonic() - since > 5:
                print("a message without an end arrives as a whole:", line.reliable(b"\x01" * 200000, end=False))
                since += 1000
            else:
                line.loose(text(ACHIEVEMENT, b"x" * 60000))
                sent += 60000
            line.hear(0.002)
        else:
            number += 1
            if number % 40 == 1:
                print("in the game:", join(line))
            junk = bytes(r.randrange(256) for _ in range(r.choice([0, 1, 5, 40, 900])))
            body = r.choice([b"", bytes([r.randrange(60)]), b"\x07\0\0\x80\x3f"]) + junk
            line.loose(body) if r.random() < 0.7 else line.reliable(body)
            line.hear(0.02)
    print(f"{joins} times somebody joined, {sent / 1e6:.0f} MB of filling")
    return 0


# The check

def state(folder):
    """Every file with its content, but what the check itself lets the programs write."""
    out = {}
    for where, _, names in os.walk(folder):
        for n in names:
            path = os.path.join(where, n)
            if n not in ("server.log", "client.log", "client.script", "before.cfg", "after.cfg"):
                with open(path, "rb") as f:
                    out[os.path.relpath(path, folder)] = hashlib.sha256(f.read()).hexdigest()
    return out


def memory(pid):
    try:
        with open(f"/proc/{pid}/status") as f:
            return next((int(x.split()[1]) // 1024 for x in f if x.startswith("VmRSS")), 0)
    except OSError:
        return 0


def play(name, g, keep, port, program, disturbed):
    folder = os.path.abspath(os.path.join(keep, name))
    save = folder + "/a/b/save"
    # What an earlier run left would hide what this one does.
    shutil.rmtree(folder, ignore_errors=True)
    os.makedirs(save)
    for file, inside in (("config.cfg", 'bind "x" "echo mine"\nsensitivity "7"\n'), ("autoexec.cfg", "echo mine\n"), ("s0.sav", "a saved game\n")):
        with open(f"{save}/{file}", "w") as f:
            f.write(inside)
    # `gone` waits until the server says goodbye, or until its nonsense or the message without an end has ended the connection.
    lines = [("writeconfig before", 0.1)]
    lines += [(f"connect 127.0.0.1:{port}", 0), ("gone", 0.05)] * {"broken": 12, "endless": 2}.get(g.kind, 1)
    lines += [("writeconfig after; echo still here", 0.3)]
    t = 0.4
    with open(folder + "/client.script", "w") as f:
        for line, seconds in lines:
            f.write(f"{t:.2f} {line}\n")
            t += seconds
    before, id1 = state(folder), sorted(os.listdir(os.environ["DATA"] + "/id1"))
    with open(folder + "/server.log", "wb") as log:
        server = subprocess.Popen([sys.executable, "-Iu", os.path.abspath(__file__), str(port), g.kind, folder], stdout=log, stderr=subprocess.STDOUT)
    with open(folder + "/client.log", "wb") as log:
        client = subprocess.Popen([program, "-basedir", os.environ["DATA"], "-savedir", save, "-time", f"{t:.2f}", "-script", folder + "/client.script"],
                                  stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
    problems, first, most = [], 0, 0
    until = time.monotonic() + 60
    with disturbed([server, client]):
        while client.poll() is None and time.monotonic() < until:
            most = max(most, memory(client.pid))
            # What the program takes for itself: once it has read its files.
            if not first and os.path.exists(save + "/before.cfg"):
                first = memory(client.pid)
            time.sleep(0.05)
    if client.poll() is None:
        client.kill()
        problems.append("the program hangs")
    code = client.wait()
    server.terminate()
    server.wait()
    if code not in (0, 1):
        problems.append(f"the program ended with {code}")
    after = state(folder)
    problems += [f"{n} was {'changed' if n in before and n in after else 'written' if n in after else 'deleted'}" for n in sorted(set(before) | set(after)) if before.get(n) != after.get(n)]
    if sorted(os.listdir(os.environ["DATA"] + "/id1")) != id1:
        problems.append("there are other files in id1")
    g.grown = most - first
    if g.grown > 60:
        problems.append(f"the program grew by {g.grown} MB")
    return folder, problems


def read(path):
    try:
        with open(path, encoding="latin-1") as f:
            return f.read()
    except OSError:
        return ""


def judge(name, g, folder, problems):
    log, server = read(folder + "/client.log"), read(folder + "/server.log")
    if "still here" not in log:
        problems.append(f"the program ended early: {log[-200:]!r}")
    elif read(folder + "/a/b/save/before.cfg") != read(folder + "/a/b/save/after.cfg"):
        problems.append("the settings are not what they were")
    if "sensitivity \"7\"" not in read(folder + "/a/b/save/before.cfg"):
        problems.append("the check itself is wrong: the settings of the player were not read")
    wanted = {"early": "all texts have arrived", "joined": "all texts have arrived", "endless": "arrives as a whole: False", "broken": "in the game: True"}[g.kind]
    if wanted not in server or g.kind == "joined" and "in the game: True" not in server:
        problems.append(f"the server did not get that far: {server[-200:]!r}")
    if g.kind == "broken" and "Host_Error" not in log:
        problems.append("nonsense ended no connection")
    print(f"{'BAD ' if problems else 'good'} {name}: {server.count('somebody joined')} connections, the program grew by {g.grown} MB")
    for p in problems:
        print("     !", p)
    sys.stdout.flush()
    return not problems


if __name__ == "__main__":
    sys.exit(serve(int(sys.argv[1]), sys.argv[2], sys.argv[3]))
