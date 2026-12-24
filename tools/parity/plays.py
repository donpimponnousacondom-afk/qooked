#!/usr/bin/env python3
"""Writes the scripts of player input in tools/parity/scripts. The result is committed; run this only to change them.

A play is a random walk with a fixed seed: run, turn, jump, shoot, change weapons. Now and then the player is put down at a
place where a player may stand (deathmatch starts and teleporter exits of the map), so that a run sees more than one room.
"""
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))


class Play:
    def __init__(self, name, seed, note):
        self.name, self.r, self.lines, self.held = name, random.Random(seed), ["# " + note], set()
        self.yaw = 0.0
        self.pitch = 0.0

    def at(self, frame, text):
        self.lines.append(f"{frame} {text}")

    def hold(self, frame, key, on):
        if on != (key in self.held):
            (self.held.add if on else self.held.discard)(key)
            self.at(frame, ("+" if on else "-") + key)

    def release(self, frame):
        for key in sorted(self.held):
            self.at(frame, "-" + key)
        self.held.clear()

    def put(self, frame, x, y, z, yaw=0):
        self.at(frame, f"setpos {x} {y} {z} 0 {yaw} 0")
        self.at(frame, "noclip 0")
        self.yaw, self.pitch = yaw, 0.0

    def walk(self, start, end, shoot=0.4, weapons=(), jump=0.15, swim=False):
        f, r = start, self.r
        while f < end:
            self.hold(f, "forward", r.random() < 0.85)
            self.hold(f, "back", r.random() < 0.08)
            self.hold(f, "moveleft", r.random() < 0.15)
            self.hold(f, "moveright", r.random() < 0.15)
            self.hold(f, "speed", r.random() < 0.3)
            self.hold(f, "attack", r.random() < shoot)
            self.hold(f, "jump", r.random() < (0.5 if swim else jump))
            if swim:
                self.hold(f, "movedown", r.random() < 0.3)
            if weapons and r.random() < 0.35:
                self.at(f, f"impulse {r.choice(weapons)}")
            self.yaw = (self.yaw + r.uniform(-1, 1) * r.choice((10, 60, 180))) % 360
            self.pitch = max(-60, min(70, self.pitch * 0.5 + r.uniform(-25, 25)))
            self.at(f, f"viewangles {self.pitch:.3f} {self.yaw:.3f} 0")
            f += r.randint(8, 40)
        self.release(end)

    def write(self):
        with open(os.path.join(HERE, "scripts", self.name + ".txt"), "w") as out:
            out.write("\n".join(self.lines) + "\n")


def main():
    p = Play("walk", 1, "-map start -frames 2200: through the hub, teleporters, then the exit to lq_e1m1")
    p.walk(20, 500)
    p.put(500, 16, -576, -20, 270)
    p.walk(501, 900)
    p.put(900, -1152, -672, 10, 90)
    p.walk(901, 1300, shoot=0.1)
    p.at(1300, "changelevel lq_e1m1")
    p.yaw = 80
    p.walk(1320, 2100)
    p.write()

    p = Play("fight", 2, "-map lq_e1m1 -skill 2 -frames 3000: every weapon, soldiers and dogs, quad damage")
    p.yaw = 80
    p.at(10, "impulse 9")
    p.walk(20, 500, 0.7, (1, 2, 3, 4, 5))
    p.at(500, "give h 250")
    p.put(500, -1024, -200, 124, 270)
    p.walk(501, 1000, 0.7, (2, 3, 6, 7, 8))
    p.at(1000, "impulse 255")
    p.at(1000, "give h 250")
    p.at(1000, "give a 200")
    p.put(1000, 304, -600, 108, 180)
    p.walk(1001, 1700, 0.8, (2, 3, 5, 7, 8))
    p.at(1700, "god")
    p.at(1700, "notarget")
    p.put(1700, 0, 1160, 284, 0)
    p.walk(1701, 2300, 0.8, (1, 4, 6, 7, 8))
    p.at(2300, "notarget")
    p.at(2300, "fly")
    p.walk(2301, 2700, 0.5, (2, 7))
    p.at(2700, "fly")
    p.walk(2701, 2980, 0.5, (2, 7))
    p.write()

    p = Play("swim", 3, "-map lq_e1m3 -frames 3400: swims, drowns a little, climbs out; then lava in lq_e1m7, dies, starts again")
    p.put(10, 2672, -192, -260, 90)
    p.walk(11, 500, 0.3, (1, 2), swim=True)
    p.at(500, "+movedown")
    p.at(1600, "-movedown")
    p.walk(1600, 2000, 0.3, (1, 2), swim=True)
    p.at(2000, "map lq_e1m7")
    p.walk(2020, 2300, 0.3, (1, 2))
    p.put(2300, 544, -224, -920, 0)
    p.walk(2301, 2700, 0, (), swim=True)
    p.at(2750, "+attack")
    p.at(2760, "-attack")
    p.at(2800, "+jump")
    p.at(2805, "-jump")
    p.walk(2850, 3380, 0.5, (1, 2))
    p.write()

    p = Play("die", 4, "-map lq_e1m1 -skill 3 -frames 2600: killed by soldiers, gibbed by a rocket, the kill command")
    p.put(10, -1024, -200, 124, 270)
    p.at(700, "impulse 9")
    p.at(701, "impulse 7")
    p.at(720, "viewangles 80 0 0")
    p.at(721, "+attack")
    p.at(1000, "-attack")
    p.at(1100, "+attack")
    p.at(1110, "-attack")
    p.yaw = 80
    p.walk(1150, 1600, 0.5, (1, 2))
    p.at(1650, "kill")
    p.at(1800, "+jump")
    p.at(1810, "-jump")
    p.walk(1850, 2500, 0.6, (1, 2))
    p.write()

    p = Play("bsp2", 5, "-map lq_e2m4 -skill 2 -frames 2200: the one BSP2 map, all weapons")
    p.at(10, "impulse 9")
    p.at(10, "god")
    p.walk(20, 1100, 0.6, (1, 2, 3, 4, 5, 6, 7, 8))
    p.at(1100, "noclip")
    p.walk(1101, 1500, 0.6, (5, 6, 7))
    p.at(1500, "noclip")
    p.walk(1501, 2180, 0.7, (2, 3, 6, 7, 8))
    p.write()

    p = Play("saveload", 6, "-map lq_e1m1 -frames 1500: saves at 500, loads at 900")
    p.at(10, "impulse 9")
    p.walk(20, 495, 0.6, (2, 3, 6, 7))
    p.at(500, "save parity")
    p.walk(505, 895, 0.6, (2, 3, 6, 7))
    p.at(900, "load parity")
    p.walk(920, 1480, 0.6, (2, 3, 6, 7))
    p.write()

    for n, (level, seed) in enumerate((("lq_e1m1", 11), ("lq_e1m3", 12), ("start", 13)), 1):
        p = Play(f"demo{n}", seed, f"records a demo on {level}; -protocol {(666, 15, 999)[n - 1]} -frames 1300")
        p.at(0, f"record parity{n} {level}")
        p.at(10, "impulse 9")
        p.walk(20, 1200, 0.6, (1, 2, 3, 4, 5, 6, 7, 8))
        p.at(1250, "stop")
        p.write()


main()
