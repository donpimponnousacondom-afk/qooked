#!/usr/bin/env python3
"""Make the voice of the chainsaw, assets/qooked/sound/weapons/saw_*.wav.   usage: make_saw_sounds.py ORIGINALS [--fetch] [--only NAME] [--long FOLDER]

ORIGINALS is a folder with recordings in the public domain (CC0) as NUMBER.wav: clips of the FSD50K collection. --fetch brings those that
are missing, one at a time. Which clip is in which sound, and who made it, is written to saw_SOURCES.tsv next to the sounds. --long also
makes the three long pieces for the trailer, 48 kHz and stereo, and puts them into FOLDER.

How the engine works. In every recording of a running saw the angle of its crank is measured for every moment. So pieces of these
recordings can be put together at any speed, stroke on stroke, and several saws can be locked to each other: they play a tenth slower than
they were, for size. On top come single ignitions cut out of recordings of idling saws, the rattle of real chains, and a synthetic push for
every stroke around 90 Hz. Loops are laid on a circle, so they have no seam. Chance starts from the same number every time: the same
originals give the same files.
"""
import struct
import subprocess
import sys
import time
from fractions import Fraction
from pathlib import Path

import numpy as np
from scipy.io import wavfile
from scipy.signal import resample_poly

from quakelib import OUT

SR = 44100
FOLDER = OUT / "sound/weapons"
rng = np.random.default_rng(1996)

# number: title, who made it
CLIPS = {
    118971: ("Chainsaw Start.wav", "esperri"), 118972: ("Chainsaw.wav", "esperri"),
    169127: ("cutting_tree.wav", "fkurz"), 179718: ("circular_saw_cutting_tin_roofing.flac", "wjoojoo"), 234235: ("Small Bones Breaking.wav", "ProductionNow"),
    234237: ("Eating Juicy Meat.wav", "ProductionNow"), 249811: ("Crunching Bones.wav", "spookymodem"), 273697: ("Jack Hammer breaking up concrete (short burst)", "thomaspettigrew"),
    340623: ("Chainsaw_Rev_Up.wav", "mickyman5000"), 340624: ("Chainsaw_Pull_Start_3.wav", "mickyman5000"), 340628: ("Chainsaw_Single_Rev_to_Idle.wav", "mickyman5000"),
    345994: ("Chainsaw_2.WAV", "ivolipa"), 361030: ("splat2.ogg", "gprosser"), 386097: ("Angle grinder - Fein 230mm - Grind 1 times", "ldezem"),
    386173: ("Chain pulley 750kg - Pulled down 1 short", "ldezem"), 386213: ("Steel - Chain drop", "ldezem"), 390139: ("ChainBike.mp3", "melliug"),
    392055: ("METAL SFX & FOLEY, Long light Screeching metal scrapes on stone.wav", "Alexbuk"), 396463: ("chainsaw_start.wav", "Jedo"),
    396464: ("Chainsaw_cutting trees.wav", "Jedo"), 402557: ("Saw.MP3", "anim4tion564"), 423959: ("Bubbling", "Infernus2"), 431739: ("Chainsaw Cut.wav", "Stefan021"),
    431740: ("8 Chainsaw Pulls.wav", "Stefan021"),
}
EVAL = (169127, 234235, 234237, 396463, 396464)                           # the rest is in the part "dev" of the collection
WHERE = "https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main/clips/%s/%d.wav"
folder = None
used = []                                                                 # the clips of the sound that is being made


def fetch():
    for number in CLIPS:
        path, part = folder / f"{number}.wav", folder / f"{number}.part"
        if not path.exists():
            subprocess.run(["curl", "-fsSL", "--max-time", "90", "-o", part, WHERE % ("eval" if number in EVAL else "dev", number)], check=True)
            part.rename(path)
            time.sleep(1)


# --- Tools -------------------------------------------------------------------------------------------------------------------------------

def use(number):
    if number not in used:
        used.append(number)


def clip(number, start=0.0, end=None, lo=40, hi=16000):
    """A part of an original, in seconds, without rumble below `lo`."""
    use(number)
    rate, x = wavfile.read(folder / f"{number}.wav")
    x = x.astype(float) / 32768
    if x.ndim > 1:
        x = x.mean(1)
    if rate != SR:
        x = resample_poly(x, SR, rate)
    x = band(x - x.mean(), lo, hi)
    return x[int(start * SR):None if end is None else int(end * SR)]


def filtered(x, gain, circle):
    """gain(Hz) gives the gain for every frequency."""
    n = len(x) if circle else len(x) + SR // 4
    return np.fft.irfft(np.fft.rfft(x, n) * gain(np.maximum(np.fft.rfftfreq(n, 1 / SR), 1e-3)), n)[:len(x)]


def band(x, lo, hi, order=4, circle=False):
    return filtered(x, lambda f: 1 / np.sqrt(1 + (lo / f) ** (2 * order)) / np.sqrt(1 + (f / hi) ** (2 * order)), circle)


def bells(x, points, circle=False):
    """Louder or softer around some frequencies: (Hz, width in octaves, dB)."""
    return filtered(x, lambda f: 10 ** (sum(db * np.exp(-0.5 * (np.log2(f / hz) / w) ** 2) for hz, w, db in points) / 20), circle)


def coloured(x, points, much=0.75, circle=False):
    """Bends the colour of a sound towards a smooth curve, given as (Hz, dB of a third of an octave): what whistles goes, the grain stays."""
    n = len(x) if circle else len(x) + SR // 4
    s = np.fft.rfft(x, n)
    f = np.maximum(np.fft.rfftfreq(n, 1 / SR), 1e-3)
    mids = 40 * 2 ** (np.arange(0, 26) / 3)
    have = np.array([10 * np.log10(np.mean(np.abs(s[(f >= m / 1.19) & (f < m * 1.19)]) ** 2) + 1e-15) for m in mids])
    gain = np.interp(np.log2(mids), np.log2([p[0] for p in points]), [p[1] for p in points]) - 10 * np.log10(mids) - have
    gain = np.clip(gain - np.median(gain), -24, 18) * much
    return np.fft.irfft(s * 10 ** (np.interp(np.log2(f), np.log2(mids), gain) / 20), n)[:len(x)]


def pitched(x, r):
    """Played r times as fast."""
    q = Fraction(1 / r).limit_denominator(60)
    return resample_poly(x, q.numerator, q.denominator)


def env(n, *pts):
    ts, vs = zip(*pts)
    return np.interp(np.arange(n) / SR, ts, vs)


def rms(x):
    return np.sqrt(np.mean(x ** 2)) + 1e-12


def loudest(x, seconds=0.05):
    k = min(int(seconds * SR), len(x))
    s = np.cumsum(np.concatenate([[0], x ** 2]))
    return np.sqrt(np.max(s[k:] - s[:-k]) / k) + 1e-12


def unit(x):
    return x / loudest(x)


def smooth(x, seconds, circle=False):
    """A soft average over some time."""
    k = max(1, int(seconds * SR))
    w = np.hanning(2 * k + 1)[1:-1] if k > 1 else np.ones(1)
    h = len(w) // 2
    p = np.pad(x, h, mode="wrap" if circle else "edge")
    n = len(p) + len(w)
    return np.fft.irfft(np.fft.rfft(p, n) * np.fft.rfft(w / w.sum(), n), n)[2 * h:2 * h + len(x)]


def wander(n, seconds):
    """Slow chance: a curve around 0, as often above as below."""
    x = smooth(rng.standard_normal(n), seconds, True)
    return x / rms(x)


def steady(x, seconds=0.12, much=0.8, circle=False):
    """Fills holes and presses swells."""
    e = np.sqrt(np.maximum(smooth(x ** 2, seconds, circle), 1e-12))
    return x * (np.median(e) / np.maximum(e, 0.03 * np.median(e))) ** much


def weave(parts, n, grains, even=0.7, circle=True):
    """`grains` short pieces from random places in the recordings, every one fades into the next: a sound that goes on, or a loop."""
    m = n if circle else int(n * (grains + 2) / grains)
    out = np.zeros(m)
    half = m / grains
    last = None
    for k in range(grains):
        a, b = int(k * half), int((k + 2) * half)
        x = parts[k % len(parts)]
        for _ in range(50):
            i = rng.integers(0, len(x) - (b - a))
            if last is None or abs(i - last) > (b - a) // 2:
                break
        last = i
        g = x[i:i + b - a]
        w = np.sin(np.pi * (np.arange(b - a) + 0.5) / (b - a))              # two neighbours together: sin² + cos² = 1
        np.add.at(out, np.arange(a, b) % m, g * w * (rms(x) / rms(g)) ** even)
    return out[:n] if circle else out[int(half):int(half) + n]


def put(out, at, x, gain=1.0):
    i = int(at * SR)
    k = min(len(x), len(out) - i)
    out[i:i + k] += gain * x[:k]


def ends(x, fade_in=0.002, fade_out=0.02):
    a, b = int(fade_in * SR), int(fade_out * SR)
    x = x.copy()
    x[:a] *= np.sin(np.linspace(0, np.pi / 2, a)) ** 2
    x[-b:] *= np.cos(np.linspace(0, np.pi / 2, b)) ** 2
    return x


def level(x, db, ceiling=0.74):
    """Set the loudness; what sticks out is bent once, not cut."""
    x = x - x.mean()
    gain = 1 / rms(x)
    for _ in range(20):
        y = ceiling * np.tanh(x * gain / ceiling)
        gain *= 10 ** (db / 20) / rms(y)
    return y


# --- The engine -------------------------------------------------------------------------------------------------------------------------

class Take:
    """A piece of a recording of a running engine, with the angle of the crank at every moment."""
    known = {}

    def __init__(self, number, start, end, lo, hi, cut=60):
        self.x = steady(clip(number, start, end, lo=cut), 0.10, 0.6)
        self.x /= rms(self.x)
        hz = np.interp(np.arange(len(self.x)), np.arange(0, len(self.x), 220), self.speed(lo, hi))
        turns = np.cumsum(hz) / SR
        # the fundamental tone tells how far off that is
        lag = smooth(self.x * np.cos(2 * np.pi * turns), 0.022) - 1j * smooth(self.x * np.sin(2 * np.pi * turns), 0.022)
        turns = turns + np.unwrap(np.angle(lag)) / (2 * np.pi)
        self.turns = np.maximum.accumulate(turns + np.arange(len(turns)) * 1e-9)
        self.hz = np.gradient(smooth(self.turns, 0.010)) * SR
        self.fine = resample_poly(self.x, 4, 1)

    def speed(self, lo, hi, hop=220, win=3072, n=1 << 14):
        """Strokes per second, from the row of overtones; the smoothest way through all moments wins."""
        pad = np.pad(self.x, (win // 2, win))
        g = np.geomspace(lo, hi, 160)
        f = np.arange(n // 2 + 1) * SR / n
        score = []
        for i in range(0, len(self.x), hop):
            s = np.abs(np.fft.rfft(pad[i:i + win] * np.hanning(win), n)) ** 0.6
            score.append(sum(0.85 ** h * (np.interp(g * (h + 1), f, s) - 0.5 * np.interp(g * (h + 0.5), f, s)) for h in range(6)))
        score = np.array(score) / np.max(score, axis=1, keepdims=True)
        k = np.arange(len(g))
        cost = 0.02 * np.abs(k[:, None] - k)
        best, back = score[0], []
        for row in score[1:]:
            m = best - cost
            back.append(m.argmax(1))
            best = m[k, back[-1]] + row
        way = [int(best.argmax())]
        for j in back[::-1]:
            way.append(int(j[way[-1]]))
        return g[way[::-1]]


def takes(name):
    """The recordings of full speed, by name. They are measured once."""
    rows = {"woods": [(396464, 11.05, 12.35, 120, 215), (396464, 12.75, 13.55, 120, 215), (396464, 13.70, 14.75, 110, 215), (396464, 15.10, 17.30, 120, 215),
                      (396464, 5.05, 7.60, 100, 215), (396464, 4.10, 4.90, 110, 215), (169127, 6.90, 11.00, 130, 235)],
            "blip": [(396464, 3.80, 4.45, 70, 215), (396464, 10.75, 11.40, 70, 215), (396463, 6.00, 7.70, 80, 215), (396464, 6.90, 8.10, 75, 215)],
            "stihl": [(345994, 5.60, 20.40, 140, 225)],
            "old": [(118972, 7.45, 8.95, 165, 220), (118972, 5.45, 6.90, 165, 220), (118972, 4.45, 5.00, 165, 220)],
            "cut": [(431739, 2.10, 22.30, 115, 165)]}[name]
    for row in rows:
        use(row[0])
        if row not in Take.known:
            Take.known[row] = Take(*row)
    return [Take.known[row] for row in rows]


def turning(rate, circle=False):
    """The angle of the crank after every sample, in turns. On a circle it closes with a whole number of turns."""
    turns = np.cumsum(rate) / SR
    if circle:
        turns = turns * (max(1, round(turns[-1])) / turns[-1])
    else:
        turns = turns - turns[-1] + np.ceil(turns[-1]) + 1                   # it ends at the beginning of a stroke, where a loop begins
    return turns


def run(recordings, turns, circle, slower, hop=0.032):
    """The engine at the given crank angles, out of pieces of recordings that were `slower` times faster than what is wanted."""
    n = len(turns)
    w = int(hop * SR)
    k = np.arange(-2 * w, n + 2 * w)
    if circle:
        angle = turns[k % n] + np.floor_divide(k, n) * round(turns[-1])
    else:
        angle = np.interp(k, np.arange(n), turns)
        angle += np.minimum(k, 0) * (turns[1] - turns[0]) + np.maximum(k - n + 1, 0) * (turns[-1] - turns[-2])
    out = np.zeros(n)
    window = np.sin(np.pi * (np.arange(2 * w) + 0.5) / (2 * w)) ** 2
    count = n // w if circle else n // w + 2
    centres = np.round(np.arange(count) * (n / count if circle else w)).astype(int)
    if circle:
        w = int(np.ceil(n / count))
        window = None
    step = SR // 200
    places = np.array([(i, s) for i, take in enumerate(recordings) for s in range(4 * w, len(take.x) - 4 * w, step)])
    speeds = np.array([recordings[i].hz[s] for i, s in places])
    tired = np.zeros(len(places))
    here = None
    for j, c in enumerate(centres):
        if circle:
            a, b = c - (c - centres[j - 1]) % n, c + (centres[(j + 1) % count] - c) % n
            left, right = np.arange(c - a), np.arange(b - c)
            window = np.concatenate([np.sin(0.5 * np.pi * (left + 0.5) / (c - a)) ** 2, np.cos(0.5 * np.pi * (right + 0.5) / (b - c)) ** 2])
        else:
            a, b = c - w, c + w
        part = angle[a + 2 * int(hop * SR):b + 2 * int(hop * SR)]
        middle = angle[c + 2 * int(hop * SR)]
        want = (part[-1] - part[0]) / len(part) * SR / slower
        cost = np.abs(np.log2(speeds / want)) * 12 + tired + 0.25 * rng.random(len(places))
        best = int(np.argmin(cost))
        if here is not None:                                                # to go on where he is sounds best
            take = recordings[here[0]]
            s = np.interp(here[1] + middle - here[2], take.turns, np.arange(len(take.x)))
            if 3 * w < s < len(take.x) - 3 * w and abs(np.log2(take.hz[int(s)] / want)) * 12 < cost[best] + 1.0:
                best = None
        if best is not None:
            i, s = places[best]
            take = recordings[i]
            s = np.interp(np.floor(take.turns[s]) + middle % 1.0, take.turns, np.arange(len(take.x)))
            here = (i, 0, 0)
        i = here[0]
        there = take.turns[int(s)] + (s % 1) * (take.turns[int(s) + 1] - take.turns[int(s)])
        here = (i, there, middle)
        tired[(places[:, 0] == i) & (np.abs(places[:, 1] - s) < 0.15 * SR)] += 0.25
        lo, hi = int(max(0, s - 5 * w)), int(min(len(take.x), s + 5 * w))
        at = np.interp(there + part - middle, take.turns[lo:hi], np.arange(lo, hi))
        grain = np.interp(at * 4, np.arange(len(take.fine)), take.fine)
        t = np.arange(a, b)
        if circle:
            np.add.at(out, t % n, grain * window)
        else:
            ok = (t >= 0) & (t < n)
            out[t[ok]] += (grain * window)[ok]
    return out


def ignitions(turns, circle, uneven=0.10, second=0.75, miss=0.06, wobble=0.15, jitter=0.02):
    """When the strokes come and how strong each is: every second one weaker, now and then one fails and the next is a bang."""
    n = len(turns)
    last = round(turns[-1]) if circle else int(turns[-1])
    first = 0 if circle else int(np.ceil(turns[0]))
    k = np.arange(first, last)
    fails = rng.random(len(k)) < miss
    strong = np.where(k % 2, second, 1.0) * (1 + wobble * rng.standard_normal(len(k)))
    strong = np.where(fails, 0.12, strong) * np.where(np.roll(fails, 1), 1.45, 1.0)
    where = k + uneven * (k % 2) + jitter * rng.standard_normal(len(k))
    if circle:
        wide = np.concatenate([turns - last, turns, turns + last])
        at = np.interp(where, wide, np.arange(-n, 2 * n))
    else:
        at = np.interp(where, turns, np.arange(n))
    return at, np.maximum(strong, 0.05)


def pops(which="all"):
    """Single ignitions, cut out of recordings of slow engines: a crack and its echo in the exhaust."""
    out = []
    for number, start, end, few in ((340623, 0.0, 0.95, 18), (340628, 1.70, 3.0, 10), (396464, 1.4, 3.7, 14), (396463, 8.2, 15.5, 30)):
        if which == "near" and number > 390000:
            continue
        x = clip(number, start, end, lo=70)
        e = smooth(np.abs(band(x, 350, 9000)), 0.0025)
        found = []
        for i in np.argsort(e)[::-1][::20]:
            if all(abs(i - j) > 0.026 * SR for j in found) and 0.01 * SR < i < len(x) - 0.07 * SR:
                found.append(int(i))
            if len(found) == few:
                break
        for i in sorted(found):
            a = i - int(0.0035 * SR)
            g = x[a:a + int(0.062 * SR)] * env(int(0.062 * SR), (0, 0), (0.0012, 1), (0.007, 1), (0.014, 0.50), (0.026, 0.18), (0.045, 0.04), (0.062, 0))
            out.append(g / loudest(g, 0.01))
    return out


def fired(grains, at, strong, n, circle, tune=0.72):
    """Every stroke with an ignition out of a recording."""
    out = np.zeros(n)
    ready = [[pitched(g, tune * r) for r in (0.94, 1.0, 1.07)] for g in grains]
    last = -1
    for i, a in zip(at, strong):
        j = int(rng.integers(len(ready)))
        if j == last:
            j = (j + 1) % len(ready)
        last = j
        g = ready[j][int(rng.integers(3))] * a
        t = int(i) + np.arange(len(g))
        if circle:
            np.add.at(out, t % n, g)
        else:
            ok = (t >= 0) & (t < n)
            out[t[ok]] += g[ok]
    return out


def push(at, strong, n, circle, hz=88, fall=0.016):
    """Synthetic: the blow of every stroke in the deep, felt more than heard."""
    out = np.zeros(n)
    t = np.arange(int(0.09 * SR)) / SR
    for i, a in zip(at, strong):
        f = hz * (1 + 0.9 * np.exp(-t / 0.006))
        g = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t / fall) * np.minimum(1, t / 0.0012) * a
        k = int(i) + np.arange(len(g))
        if circle:
            np.add.at(out, k % n, g)
        else:
            ok = (k >= 0) & (k < n)
            out[k[ok]] += g[ok]
    return out


def torn(at, strong, n, circle, much, seconds=0.0022):
    """A gain that changes from stroke to stroke."""
    x = np.concatenate([at - n, at, at + n]) if circle else at
    y = np.concatenate([strong] * 3) if circle else strong
    g = np.interp(np.arange(n), x, y)
    j = np.clip(np.searchsorted(x, np.arange(n), "right") - 1, 0, len(x) - 1)
    g = 0.5 * g + 0.5 * y[j]
    return np.maximum(0.05, 1 + much * (smooth(g, seconds, circle) / np.mean(strong) - 1))


def puffs(at, strong, n, circle, floor):
    """The gain of the noise: every ignition blows it up, and it dies away until the next one."""
    x = np.concatenate([at - n, at, at + n]) if circle else np.concatenate([[at[0] - 2000], at, [at[-1] + 2000, at[-1] + 4000]])
    y = np.concatenate([strong] * 3) if circle else np.concatenate([strong[:1], strong, strong[-1:], strong[-1:]])
    x, first = np.unique(np.maximum.accumulate(x), return_index=True)
    y = y[first]
    t = np.arange(n)
    j = np.clip(np.searchsorted(x, t, "right") - 1, 0, len(x) - 2)
    age = np.clip((t - x[j]) / (x[j + 1] - x[j]), 0, 1)
    g = smooth(y[j] * (floor + (1 - floor) * np.exp(-age / 0.28)), 0.0005, circle)
    return g / np.sqrt(np.mean(g ** 2))


def hits():
    """Steel on steel: a chain that is thrown down, and the links of a hoist."""
    drop, hoist = clip(386213, 0.0, 0.40, lo=1300, hi=13000), clip(386173, 0.0, 0.62, lo=1300, hi=13000)
    out = []
    for x, places in ((drop, (0.045, 0.058, 0.070, 0.083, 0.096, 0.121, 0.140, 0.163)), (hoist, (0.027, 0.137, 0.237, 0.335, 0.449))):
        for a in places:
            g = x[int(a * SR):int((a + 0.050) * SR)]
            g = g * env(len(g), (0, 0), (0.0006, 1), (0.006, 1), (0.022, 0.32), (0.050, 0))
            out.append(g / loudest(g, 0.008))
    return out


def chain(at, strong, n, circle, dense=70):
    """The rattle: `dense` blows of steel in a second, thrown about by the strokes, over the whirr of a bicycle's chain."""
    many = int(dense * n / SR)
    where = np.where(rng.random(many) < 0.6, rng.choice(at, many) + rng.exponential(0.006 * SR, many), rng.uniform(0, n, many)) % n
    how = np.exp(0.75 * rng.standard_normal(many)) * np.interp(where, at, strong)
    x = np.zeros(n)
    links = [[pitched(g, r) for r in (0.82, 1.0, 1.22)] for g in hits()]
    for i, a in zip(where, how):
        g = links[int(rng.integers(len(links)))][int(rng.integers(3))] * a
        t = int(i) + np.arange(len(g))
        if circle:
            np.add.at(x, t % n, g)
        else:
            ok = t < n
            x[t[ok]] += g[ok]
    whirr = weave([steady(clip(390139, 1.0, 22.0, lo=2200, hi=7000), 0.05, 0.5)], n, max(4, int(n / SR / 0.09)), circle=circle)
    x = one(x) + 0.35 * one(whirr) * torn(at, strong, n, circle, 0.9, 0.003)
    return one(bells(x, [(1700, 0.5, -6.0), (3300, 0.4, -1.0), (5200, 0.4, 2.0), (7500, 0.5, 4.0)], circle))


def grit(x, much, circle):
    """Distortion that spares the deep. It gives back both parts: the blows below 230 Hz, only a little bent, and the rest, bent hard."""
    low = filtered(x, lambda f: 1 / (1 + (f / 230) ** 4), circle)
    rest = x - low
    r, l = rms(rest), rms(low)
    return 1.8 * l * np.tanh(low / l / 1.8), r * (np.tanh(much * rest / r + 0.2) - np.tanh(0.2)) / np.tanh(much)


def burble(n, much, hz=19.0):
    """At full speed a two-stroke misses strokes in bunches: it growls."""
    return np.exp(0.5 * much * wander(n, 0.35 / hz))


def one(x):
    return x / rms(x)


def roar(turns, circle, power=1.0, bite=0.0, idle=0.0, scream=1.0, rattle=1.0, sputter=0.5, slower=0.90, drive=1.0, pairs=0.66):
    """The whole saw at the given crank angles. power, idle and bite may change with time; bite: something is between its teeth.
    pairs: how strong every second stroke is. That gives a small engine the voice of one of twice the size."""
    n = len(turns)
    power, bite, idle, scream = (np.broadcast_to(np.asarray(v, float), n) for v in (power, bite, idle, scream))
    at, strong = ignitions(turns, circle, second=pairs, miss=0.09, wobble=0.24, jitter=0.05)
    growl = burble(n, 0.8 * sputter)
    out = np.zeros(n)
    if (idle < 1).any():
        body = one(run(takes("woods") + takes("blip"), turns, circle, slower))
        deep = band(run(takes("stihl"), turns, circle, 0.86), 60, 420, 2, circle)
        body = body + 0.25 * one(deep)
        if (bite > 0).any():
            hard = one(run(takes("cut"), turns, circle, 0.88))
            body = body * (1 - 0.35 * bite) + 1.1 * bite * hard
        second = band(run(takes("old"), turns, circle, 0.90), 700, 14000, 3, circle)
        body = body + 0.55 * scream * one(second)
        out += (1 - idle) * one(body)
    crack = fired(pops(), at, strong ** 1.4, n, circle, 0.88)
    out += (0.50 + 0.70 * idle) * one(crack)
    low = push(at, strong ** 1.6, n, circle)
    out += (0.45 + 0.05 * idle) * one(low)
    deep, rest = grit(out, 0.50 * drive, circle)
    rest = rest * puffs(at, strong, n, circle, 1 - 0.70 * sputter)
    links = chain(at, strong, n, circle, 80)
    return (deep * torn(at, strong, n, circle, 0.7 * sputter) + rest + 0.33 * rattle * (1 - 0.55 * idle) * (1 + 0.3 * scream) * links) * growl * power


def nervous(n, much=0.02):
    """No two turns of a real engine last equally long."""
    return 1 + much * wander(n, 0.012) + 0.8 * much * wander(n, 0.045)


def hunting(n, much, slow, seed_waves=5):
    """How the speed breathes, on a circle: a few slow waves with random phases."""
    t = np.arange(n) / n
    x = sum(np.sin(2 * np.pi * (k * t + rng.random())) / k ** 0.5 for k in range(slow, slow + seed_waves))
    return 1 + much * x / np.abs(x).max()


def dips(n, places, circle=True):
    """Moments in which the engine is pressed down: (when, how long, how much)."""
    t = np.arange(n) / SR
    L = n / SR
    x = np.ones(n)
    for when, long, much in places:
        d = (t - when + L / 2) % L - L / 2 if circle else t - when
        x *= 1 - much * np.where(d < 0, np.exp(-(d / (0.35 * long)) ** 2), np.exp(-(d / long) ** 2))
    return x


VOICE = [(105, 0.55, 5.5), (300, 0.35, -2.5), (560, 0.5, 1.0), (1300, 0.6, 3.0), (3100, 0.5, 0.0), (7200, 0.45, 2.0), (12000, 0.6, -5.0)]
FULL = 186                                                                # strokes per second at full speed


def loop_rev():
    """Full speed. It screams, and it is never quite steady."""
    n = int(1.6 * SR)
    turns = turning(FULL * hunting(n, 0.030, 2) * nervous(n) * dips(n, [(0.42, 0.06, 0.08), (0.95, 0.04, 0.05), (1.22, 0.07, 0.12)]), True)
    return bells(roar(turns, True, scream=1.0, sputter=0.55, drive=1.1), VOICE, True), turns


def loop_load():
    """Something between the teeth: a third of its speed gone, uneven, rough; it is pressed down again and again and fights."""
    n = int(1.6 * SR)
    turns = turning(140 * hunting(n, 0.03, 3) * nervous(n, 0.035) * dips(n, [(0.12, 0.09, 0.38), (0.47, 0.06, 0.24), (0.79, 0.12, 0.45), (1.10, 0.05, 0.20), (1.34, 0.08, 0.36)]), True)
    return bells(roar(turns, True, bite=1.0, scream=0.7, rattle=1.3, sputter=0.85, drive=1.5), VOICE + [(700, 0.9, 0.5)], True), turns


def lap(x, n, fade=0.20):
    """A loop out of one straight piece of a recording, closed where it fits best."""
    k = int(fade * SR)
    best = None
    for a in range(k, len(x) - n - 1, SR // 50):
        q = np.dot(x[a - k:a], x[a + n - k:a + n]) / (rms(x[a - k:a]) * rms(x[a + n - k:a + n]) * k) - 0.3 * abs(np.log(rms(x[a - k:a]) / rms(x[a + n - k:a + n])))
        if best is None or q > best[0]:
            best = (q, a)
    a = best[1]
    y = x[a:a + n].copy()
    f = np.linspace(0, 1, k)
    y[-k:] = y[-k:] * np.sqrt(1 - f) + x[a - k:a] * np.sqrt(f)
    return y


def loop_idle():
    """It spits, misses, and wants to go."""
    n = int(2.0 * SR)
    turns = turning(29 * hunting(n, 0.12, 2, 5) * nervous(n, 0.05) * dips(n, [(0.62, 0.10, 0.22), (1.05, 0.06, 0.15), (1.60, 0.12, 0.28)]), True)
    at, strong = ignitions(turns, True, uneven=0.16, second=0.60, miss=0.15, wobble=0.32, jitter=0.09)
    x = one(fired(pops("near"), at, strong ** 1.2, n, True, 0.86)) + 0.60 * one(fired(pops(), at + 0.002 * SR, strong, n, True, 1.02))
    x = x + 0.55 * one(push(at, strong, n, True, 92, 0.012))
    real = lap(steady(clip(396463, 8.2, 15.9, lo=70, hi=14000), 0.25, 0.7), n)  # another one that idles, as it was recorded
    x = 5 * np.tanh(one(x) / 5) + 0.30 * one(real) + 0.24 * chain(at, strong ** 2, n, True, 24)
    return bells(x, [(110, 0.6, 5.5), (370, 0.5, -4.0), (1900, 0.6, 4.5), (3000, 0.5, 2.0), (12000, 0.8, -4)], True), turns


def pour(x, loop, seconds):
    """Let a sound end in the last moments of a loop, so that the loop can take over from its first sample."""
    k = int(seconds * SR)
    f = np.linspace(0, 1, k)
    x = x.copy()
    x[-k:] = x[-k:] * np.sqrt(1 - f) + loop[-k:] * np.sqrt(f)
    return x


def clank(x, at, gain):
    """The clutch grips or lets go, and the chain jumps on its bar."""
    for when, r, a in ((0.0, 1.0, 1.0), (0.052, 1.18, 0.6), (0.085, 0.9, 0.45)):
        put(x, at + when, ends(unit(pitched(clip(386213, 0.040, 0.25, lo=500), r)), 0.0008, 0.05), gain * a * loudest(x))


def onset(L, hz, loop, db, fade, **how):
    """The way from one speed to another, poured into the loop that follows. hz: (seconds, strokes per second)."""
    n = int(L * SR)
    x = bells(roar(turning(env(n, *hz) * nervous(n)), False, **how), VOICE)
    clank(x, 0.02, 0.30)
    x = level(x, db)
    x[:300] *= np.linspace(0, 1, 300)
    return np.concatenate([pour(x, loop, fade), loop]), n


def rope(at, out, first, power=1.0, r=1.0):
    """A pull at the rope: the ratchet grips, the engine is turned over, stroke by stroke. As it was recorded."""
    clack = pitched(clip(340624, 0.0, 0.060, lo=300), r)
    a, b = ((0.045, 0.70), (0.775, 1.44))[first]
    pull = pitched(clip(118971, a, b, lo=50), r)
    put(out, at, ends(unit(clack), 0.001, 0.02), 0.45 * power)
    put(out, at, ends(unit(bells(pull, [(110, 0.6, 5.0), (7000, 0.8, -5.0)])), 0.002, 0.15), 0.85 * power)


BANG = 0.222                                                              # after so many seconds the last pull of clip 431740 fires


def catch(at, out, power=1.0, tail=0.45):
    """The pull that fires: the last one of eight, and its bang."""
    x = clip(431740, 11.60, 11.60 + BANG + tail, lo=50)
    x = bells(x, [(110, 0.7, 6.0), (9000, 0.8, -5.0)])
    x = x * env(len(x), (0, 2.6), (BANG - 0.02, 2.6), (BANG, 1), (BANG + 0.06, 1.4), (BANG + tail, 1.0))
    put(out, at, ends(x / loudest(x, 0.02), 0.002, 0.20), 1.25 * power)


def start(idle):
    """A pull at the rope, a second one that fires; then it roars and falls back."""
    n = int(1.35 * SR)
    out = np.zeros(n)
    rope(0.0, out, 0, 1.30, 1.25)
    catch(0.25, out, 1.30, 0.30)
    hz = env(n, (0, 9), (0.44, 14), (0.50, 40), (0.62, 148), (0.76, 188), (0.86, 172), (1.00, 96), (1.13, 46), (1.25, 30), (1.35, 29))
    idles = env(n, (0, 1), (0.50, 1), (0.58, 0.2), (0.66, 0), (0.98, 0), (1.12, 0.7), (1.22, 1), (1.35, 1))
    power = env(n, (0, 0), (0.45, 0), (0.48, 1.1), (0.58, 1.3), (0.85, 1.3), (1.05, 0.8), (1.15, 0.50), (1.35, 0.45))
    engine = bells(roar(turning(hz * nervous(n, 0.03)), False, power=power, idle=idles, scream=0.9, sputter=0.8, drive=1.2), VOICE)
    out += 1.15 * engine / loudest(engine)
    return pour(level(out, -13.0), idle * 0.6, 0.27)                       # the game plays the idle loop at 0.6


def down(idle):
    """The gas is gone: it falls, spits and idles. At 0.75 s the game starts the idle loop, unless the saw was put away; then it dies."""
    L, tail = 0.75, 0.55
    n = int((L + tail) * SR)
    t = np.arange(n) / SR
    hz = env(n, (0, FULL), (0.07, 160), (0.25, 104), (0.42, 58), (0.60, 35), (L, 30), (1.0, 20), (L + tail, 8)) * nervous(n, 0.03)
    k = int(L * SR)
    turns = turning(hz)
    turns += np.ceil(turns[k]) - turns[k]
    idles = env(n, (0, 0), (0.18, 0.1), (0.38, 0.7), (0.50, 1), (L + tail, 1))
    power = env(n, (0, 1.0), (0.12, 0.90), (0.40, 0.62), (L, 0.60), (0.85, 0.42), (1.1, 0.30), (L + tail, 0.15))
    x = bells(roar(turns, False, power=power, idle=idles, scream=env(n, (0, 0.8), (0.2, 0.2), (1.3, 0)), sputter=0.7), VOICE + [(105, 0.55, -2.0)])
    clank(x, 0.30, 0.35)
    x = level(x, -16.0)
    w = np.exp(-((t - L) / 0.05) ** 2)
    m = np.zeros(n)
    m[k - 4000:k] = idle[-4000:] * 0.6
    m[k:k + 4000] = idle[:4000] * 0.6
    return (x * (1 - w) + m * w) * np.clip((L + tail - t) / 0.12, 0, 1)


def loop_wet():
    """The engine under water: a dull thudding, and bubbles that roll past the ears."""
    n = int(2.0 * SR)
    turns = turning(60 * hunting(n, 0.07, 2), True)
    at, strong = ignitions(turns, True, second=0.65, miss=0.08, wobble=0.25)
    x = fired(pops(), at, strong, n, True, 0.50)
    low = push(at, strong, n, True, 74, 0.022)
    body = run(takes("blip"), turns, True, 0.62)
    x = band(x / rms(x) + 0.9 * low / rms(low) + 0.8 * body / rms(body), 45, 620, 2, True)
    b = weave([steady(pitched(clip(423959, 0.2, 7.4, lo=150, hi=4000), 0.70), 0.05, 0.5)], n, 9)
    c = weave([steady(pitched(clip(423959, 0.2, 7.4, lo=150, hi=5000), 1.05), 0.05, 0.4)], n, 11)
    return np.tanh(0.8 * x / rms(x)) + 0.42 * b / rms(b) + 0.20 * c / rms(c)


# --- What the chain bites into ------------------------------------------------------------------------------------------------------------

def teeth(n, hz=76, deep=0.75, sharp=2.0):
    """The chain comes in bites, never two alike."""
    p = np.cumsum(hz * (1 + 0.06 * wander(n, 0.03))) / SR
    each = rng.uniform(0.45, 1.0, int(p[-1]) + 3)[p.astype(int)]
    return 1 - deep + deep * smooth((0.5 + 0.5 * np.cos(2 * np.pi * p)) ** sharp * each, 0.0012) * 2


def flesh():
    """Tearing without a gap. Every 0.4 s the game starts it again on the same channel, which cuts the last one off: so it is as loud in its
    first moment as in its last, and only what comes after 0.42 s fades."""
    n = int(0.46 * SR)
    t = np.arange(n) / SR
    tear = steady(clip(234237, 5.42, 6.40, lo=150, hi=12000), 0.02, 0.8)
    more = steady(clip(234237, 8.72, 9.45, lo=150, hi=12000), 0.02, 0.8)
    x = one(pitched(tear, 0.78)[:n]) + 0.8 * one(np.pad(pitched(more, 0.95), (0, n))[:n])
    x = coloured(x, [(80, -9), (150, -4), (300, 0), (700, 0), (1200, -4), (2000, -2), (3500, -1), (5000, -6), (8000, -14), (12000, -26)], 0.7)
    x = one(x * teeth(n, 74, 0.72))
    crunch = np.zeros(n)                                                    # bones and gristle, all the time
    bones = [(234235, 1.145, 0.72), (234235, 3.655, 0.80), (234235, 2.755, 0.85), (234235, 3.59, 0.75), (249811, 1.04, 0.70), (249811, 1.17, 0.80), (249811, 3.62, 0.72), (249811, 3.91, 0.78), (249811, 2.82, 0.85)]
    for at in np.arange(0.009, 0.43, 0.026) + rng.uniform(-0.008, 0.008, 17):
        number, a, r = bones[int(rng.integers(len(bones)))]
        put(crunch, at, ends(unit(pitched(clip(number, a, a + 0.050, lo=250), r)), 0.0008, 0.035), float(np.exp(0.5 * rng.standard_normal())))
    x = x + 0.75 * one(crunch)
    splash = pitched(clip(361030, 0.0, 0.45, lo=60), 0.85)
    put(x, 0.0, ends(one(splash), 0.004, 0.2), 0.40)
    x = x + 0.40 * np.sin(2 * np.pi * np.cumsum(np.full(n, 68.0)) / SR) * teeth(n, 37, 0.7)
    x = steady(bells(np.tanh(0.8 * one(x)), [(2800, 0.5, -2.0), (420, 0.6, 1.5)]), 0.045, 0.75)
    return level(x * np.minimum(1, t / 0.003) * np.sin(0.5 * np.pi * np.clip((0.46 - t) / 0.035, 0, 1)), -12.0)


def grind(parts, colour, low, db, bite=0.75, hz=76, drive=1.4):
    """Half a second against something hard. parts: (recording, gain); low: gain of the blow at the start."""
    n = int(0.52 * SR)
    t = np.arange(n) / SR
    x = np.zeros(n)
    for part, gain in parts:
        x += gain * unit(np.pad(part, (0, n))[:n])
    x = coloured(x * teeth(n, hz, bite), colour, 0.6)
    x = unit(x) + low * np.sin(2 * np.pi * np.cumsum(82 + 90 * np.exp(-t / 0.03)) / SR) * (0.35 + 0.65 * np.exp(-t / 0.10)) * teeth(n, 38, 0.6)
    x = np.tanh(drive * x) * np.minimum(t / 0.004, 1) * np.clip((0.52 - t) / 0.13, 0, 1) * (0.82 + 0.18 * np.sin(2 * np.pi * 9 * t))
    return level(x, db)


def metal():
    steel = pitched(clip(386097, 0.18, 0.90, lo=250), 0.88)
    tin = clip(179718, 4.55, 5.15, lo=300)
    ring = np.zeros(int(0.52 * SR))
    for at, r, gain in ((0.0, 0.80, 1.0), (0.11, 1.02, 0.5), (0.21, 0.88, 0.7), (0.33, 1.10, 0.5)):
        put(ring, at, unit(pitched(clip(386213, 0.045, 0.40, lo=200), r)), gain)
    return grind([(steel, 1.0), (tin, 0.55), (ring, 0.45)], [(150, -14), (400, -9), (1000, -6), (2200, -1), (4300, 3), (6500, 3), (9000, -3), (13000, -14)], 0.35, -13.4, 0.65)


def stone():
    scrape = clip(392055, 4.05, 5.0, lo=300)
    hammer = pitched(clip(273697, 2.0, 2.8, lo=300, hi=9000), 0.85)
    tin = pitched(clip(179718, 9.2, 9.7, lo=300), 0.62)
    return grind([(scrape, 0.8), (hammer, 0.9), (tin, 0.7)], [(120, -8), (300, -2), (650, 5), (1150, 4), (1900, -2), (3000, -7), (6000, -14), (12000, -26)], 0.55, -12.4, 0.80, 70, 1.5)


def wood():
    """Fibres that rip, a handsaw at the speed of a chain, and a trunk that cracks before it falls."""
    n = int(0.52 * SR)
    log = weave([steady(clip(431739, 4.0, 21.0, lo=420, hi=6000), 0.02, 0.8)], n, 16, circle=False)
    saw = np.pad(pitched(steady(clip(402557, 1.12, 1.75, lo=150, hi=9000), 0.03, 0.6), 1.15), (0, n))[:n]
    crack = np.pad(clip(169127, 14.02, 14.62, lo=250, hi=9000), (0, n))[:n]
    knock = np.zeros(n)
    t = np.arange(int(0.07 * SR)) / SR
    for at in np.arange(0.0, 0.46, 0.046) + rng.uniform(-0.012, 0.012, 10):  # and hollow
        hz = rng.choice([430, 560, 690, 840]) * rng.uniform(0.95, 1.05)
        put(knock, max(0.0, at), np.sin(2 * np.pi * hz * t) * np.exp(-t / 0.010) + 0.5 * np.sin(2 * np.pi * 1.58 * hz * t) * np.exp(-t / 0.006), float(np.exp(0.45 * rng.standard_normal())))
    x = one(saw) + 0.45 * one(log) + 0.9 * np.tanh(one(crack))
    return grind([(x, 1.0), (knock, 0.45)], [(100, -6), (220, -1), (450, 1), (800, 1), (1600, -3), (3000, -7), (5000, -13), (9000, -26)], 0.55, -12.5, 0.72, 62, 1.3)


def pickup():
    """Heavy steel, a loose chain, and one blip of the throttle: it is yours."""
    n = int(0.95 * SR)
    out = np.zeros(n)
    for at, r, gain in ((0.0, 0.62, 1.0), (0.075, 0.85, 0.45), (0.13, 0.72, 0.6)):
        put(out, at, unit(pitched(clip(386213, 0.040, 0.60, lo=80), r)), gain)
    put(out, 0.09, unit(clip(386173, 0.02, 0.6, lo=800)), 0.35)
    t = np.arange(n) / SR
    out += 0.8 * np.sin(2 * np.pi * np.cumsum(70 + 110 * np.exp(-t / 0.02)) / SR) * np.exp(-t / 0.07)
    hz = env(n, (0, 26), (0.22, 32), (0.32, 70), (0.45, 165), (0.58, 155), (0.75, 78), (0.95, 32)) * nervous(n, 0.03)
    power = env(n, (0, 0), (0.17, 0), (0.22, 0.6), (0.34, 1.1), (0.55, 1.2), (0.80, 0.6), (0.95, 0.2))
    idles = env(n, (0, 1), (0.30, 1), (0.40, 0.1), (0.62, 0.1), (0.80, 0.9), (0.95, 1))
    engine = bells(roar(turning(hz), False, power=power, idle=idles, scream=0.8, sputter=0.6, drive=1.2), VOICE)
    out += 1.0 * engine / loudest(engine)
    return level(out, -13.0) * np.clip((0.95 - t) / 0.03, 0, 1)


# --- Three long pieces for a trailer ----------------------------------------------------------------------------------------------------

def wide(make):
    """The same engine twice, by other pieces and other chance: the deep in the middle, the rest to both sides."""
    a, b = make(), make()
    low = lambda x: filtered(x, lambda f: 1 / (1 + (f / 260) ** 4), False)
    la, lb = low(a), low(b)
    a, b = a - la, b - lb
    return np.stack([la + 0.92 * a + 0.40 * b, la + 0.40 * a + 0.92 * b])


def pan(x, side):
    """side: -1 is left, 1 is right."""
    return np.stack([x * np.cos((side + 1) * np.pi / 4), x * np.sin((side + 1) * np.pi / 4)]) * 1.2


def master(x, loud, peak=0.707):
    """The loudest 0.4 s at `loud`, what sticks out is bent, and the peak goes to -3 dB."""
    x = np.tanh(x * loud / loudest(x.mean(0), 0.4))
    return x * peak / np.abs(x).max()


def long_slow():
    """The scream falls like a tape that is slowed down, meat, then it climbs back and stops dead."""
    n = int(7.0 * SR)
    end = int(6.0 * SR)
    t = np.arange(end) / SR
    tape = np.exp(np.interp(t, [0, 0.05, 0.50, 1.85, 1.98, 2.55, 2.75, 3.2, 5.6, 6.0], np.log([1.0, 1.0, 0.46, 0.46, 0.38, 0.38, 0.46, 0.47, 1.0, 1.08])))
    strokes = np.exp(np.interp(t, [0, 0.05, 0.50, 1.85, 1.98, 2.20, 2.32, 2.55, 2.80, 3.2, 4.3, 5.5, 6.0], np.log([152, 152, 21, 20, 13, 16, 12, 13, 21, 23, 58, 140, 175])))
    way = np.cumsum(tape) / SR                                               # the place on the tape at every moment of the film
    m = int(way[-1] * SR)
    when = np.interp(np.arange(m) / SR, way, t)
    of = lambda *pts: np.interp(when, *zip(*pts))
    turns = turning(np.interp(when, t, strokes / tape) * nervous(m, 0.03))
    idle = np.clip(np.interp(np.interp(when, t, strokes), [21, 60], [0.70, 0]), 0, 1)
    bite = of((1.84, 0), (1.92, 1), (2.60, 1), (2.75, 0))
    power = of((0, 1), (0.5, 0.80), (1.88, 0.80), (1.98, 0.95), (2.6, 0.95), (3.2, 0.68), (4.4, 0.85), (5.2, 1.25), (6.0, 2.0))
    tapes = wide(lambda: bells(roar(turns, False, power=power, idle=idle, bite=bite, scream=of((0, 1.3), (0.5, 0.7), (3.2, 0.8), (5.0, 1.5), (6.0, 1.9)), rattle=of((0, 1.2), (3.6, 1.3), (6.0, 1.3)), sputter=0.75, drive=1.3), VOICE))
    out = np.zeros((2, n))
    for side in (0, 1):
        fine = resample_poly(tapes[side], 4, 1)
        out[side, :end] = np.interp(way * SR * 4, np.arange(len(fine)), fine)
    out /= loudest(out.mean(0), 0.2)
    # strokes one could count: each a blow far down and a crack that a small loudspeaker can show
    beat = np.cumsum(strokes) / SR
    at = np.interp(np.arange(1, int(beat[-1])), beat, np.arange(end))
    strong = np.maximum(0.3, np.where(np.arange(len(at)) % 2, 0.75, 1.0) + 0.18 * rng.standard_normal(len(at)))
    slow = np.interp(np.arange(n) / SR, [0.1, 0.45, 3.5, 4.5], [0, 1, 1, 0])
    out = out * (1 - slow + 0.62 * slow * puffs(at, strong, n, False, 0.16))
    out = bells(out[0], [(320, 0.45, -3.5)])[None] * [[1], [0]] + bells(out[1], [(320, 0.45, -3.5)])[None] * [[0], [1]]
    deep = push(at, strong, n, False, 66, 0.020) * slow
    out += 0.52 * deep / loudest(deep, 0.2)
    for c in (0, 1):
        crack = fired(pops("near"), at + 12 * c, strong ** 1.5, n, False, 0.60) * slow
        out[c] += 0.60 * crack / loudest(crack, 0.2)
        links = chain(at, strong, n, False, 40) * puffs(at, strong, n, False, 0.10) * slow
        out[c] += 0.16 * links / loudest(links, 0.2)
    # the meat, slowed down as well
    meat = np.zeros((2, n))
    for when, number, a, b, r, gain, side in ((1.90, 361030, 0.0, 0.40, 0.55, 1.2, 0.0), (1.90, 234237, 5.42, 6.42, 0.62, 1.0, -0.5), (1.93, 234237, 8.72, 9.45, 0.58, 0.9, 0.5), (2.02, 234235, 1.14, 1.24, 0.45, 1.0, 0.3),
                                             (1.96, 249811, 1.02, 1.30, 0.55, 0.8, -0.4), (2.10, 249811, 0.95, 1.40, 0.62, 0.7, 0.6), (2.17, 234235, 2.74, 2.84, 0.48, 0.9, -0.3), (2.30, 234235, 3.58, 3.74, 0.50, 1.0, 0.1),
                                             (2.36, 361030, 0.0, 0.30, 0.48, 0.9, -0.2), (2.44, 249811, 3.55, 4.05, 0.60, 0.9, 0.4), (2.50, 234235, 1.14, 1.24, 0.55, 0.8, -0.1)):
        g = unit(ends(pitched(clip(number, a, b, lo=60), r), 0.002, 0.05))
        for c, part in enumerate(pan(np.ones(1), side)):
            put(meat[c], when, g, gain * part[0])
    shut = np.interp(np.arange(n) / SR, [1.89, 1.90, 2.56, 2.80], [0, 1, 1, 0])
    meat = meat * shut * puffs(at, np.maximum(0.3, 1 + 0.4 * rng.standard_normal(len(at))), n, False, 0.45)
    meat = np.stack([bells(m, [(1700, 0.8, 4.0)]) for m in meat])
    meat = np.tanh(0.8 * meat / loudest(meat.mean(0), 0.2))
    out = out * (1 - 0.25 * np.interp(np.arange(n) / SR, [1.86, 1.92, 2.5, 2.8], [0, 1, 1, 0])) + 2.3 * meat
    out = master(out, 0.38)
    out[:, end - 200:end] *= np.linspace(1, 0, 200)                          # stops dead
    out[:, end:] = 0
    return out


def long_start():
    """Three pulls, the third one fires; then it idles and wants to go."""
    n = int(2.3 * SR)
    pulls = np.zeros(n)
    rope(0.0, pulls, 0, 1.28, 1.0)
    rope(0.4, pulls, 1, 1.34, 1.0)
    catch(0.8, pulls, 1.35, 0.45)
    hz = env(n, (0, 9), (1.02, 15), (1.08, 44), (1.19, 158), (1.27, 164), (1.41, 72), (1.50, 31), (1.58, 31), (1.69, 146), (1.75, 138), (1.87, 54), (1.93, 33), (1.97, 36), (2.09, 176), (2.16, 170), (2.25, 80), (2.3, 48))
    power = env(n, (0, 0), (1.01, 0), (1.03, 1.2), (1.10, 1.25), (1.20, 1.35), (1.3, 1.25), (1.46, 0.75), (1.58, 0.75), (1.68, 1.2), (1.77, 1.1), (1.90, 0.75), (1.97, 0.85), (2.08, 1.65), (2.16, 1.6), (2.3, 0.9))
    idle = np.clip(np.interp(hz, [36, 95], [1, 0]), 0, 1)
    turns = turning(hz * nervous(n, 0.03))
    engine = wide(lambda: bells(roar(turns, False, power=power, idle=idle, scream=1.0, rattle=1.2, sputter=0.8, drive=1.3), VOICE))
    engine /= loudest(engine.mean(0))
    for c in (0, 1):
        for when in (1.60, 1.99):
            clank(engine[c], when + 0.0011 * c, 0.35)
    out = np.stack([pulls, pulls]) + 1.15 * engine
    return np.stack([ends(x, 0.001, 0.03) for x in master(out, 0.42)])


def long_scream():
    """Full speed, and still rising. It stops dead."""
    n = int(1.6 * SR)
    turns = turning(env(n, (0, 118), (0.18, 158), (0.7, 172), (1.6, 214)) * hunting(n, 0.012, 3) * nervous(n, 0.018))
    power = env(n, (0, 0.62), (0.3, 0.80), (1.0, 1.05), (1.6, 1.55))
    out = wide(lambda: bells(roar(turns, False, power=power, scream=env(n, (0, 1.0), (1.6, 1.8)), rattle=env(n, (0, 0.8), (1.6, 1.0)), sputter=0.5, drive=1.4, pairs=0.80), VOICE + [(130, 0.6, 2.0)]))
    out = master(out, 0.42)
    out[:, :60] *= np.linspace(0, 1, 60)
    out[:, -150:] *= np.linspace(1, 0, 150)
    return out


# --- Files ------------------------------------------------------------------------------------------------------------------------------

def write(path, x, rate=SR, loop_at=None):
    x = np.atleast_2d(x)
    pcm = np.clip(np.rint(x.T * 32767), -32767, 32767).astype("<i2").tobytes()
    body = b"fmt " + struct.pack("<IHHIIHH", 16, 1, len(x), rate, rate * 2 * len(x), 2 * len(x), 16) + b"data" + struct.pack("<I", len(pcm)) + pcm
    if loop_at is not None:                                               # where a Quake engine goes on after the last sample
        body += b"cue " + struct.pack("<II", 28, 1) + struct.pack("<II4sIII", 1, loop_at, b"data", 0, 0, loop_at)
    path.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(body)) + b"WAVE" + body)


def heard(x):
    """Loudness as an ear weighs it: little below 60 Hz, more above 1500 Hz (the curve of BS.1770, nearly)."""
    return rms(filtered(x, lambda f: 1 / (1 + (38 / f) ** 2) * np.sqrt((1 + (f / 1650) ** 2 * 2.51) / (1 + (f / 1650) ** 2)), False)) * 10 ** (-0.691 / 20)


def check(name, x, at, rate=SR):
    s = np.abs(np.fft.rfft(x)) ** 2
    f = np.fft.rfftfreq(len(x), 1 / rate)
    shares = [10 * np.log10(s[(f >= a) & (f < b)].sum() / s.sum() + 1e-9) for a, b in ((20, 80), (80, 200), (200, 800), (800, 2000), (2000, 6000), (6000, 18000))]
    line = "%-15s %5.3f s  loop %5s  peak %5.1f  rms %6.1f  heard %6.1f | %s" % (
        name, len(x) / rate, "-" if at is None else "%.2f" % (at / SR), *(20 * np.log10(v) for v in (np.abs(x).max(), rms(x), heard(x))), " ".join("%5.1f" % v for v in shares))
    if at is not None:
        # The step over the seam and the loudness around it are as everywhere else in the loop.
        loop = x[at:]
        steps = np.abs(np.diff(loop))
        seam = abs(loop[0] - loop[-1])
        k = int(0.03 * SR)
        e = np.array([rms(np.roll(loop, -i)[:k]) for i in range(0, len(loop), k)])
        here = rms(np.roll(loop, k // 2)[:k])
        line += "  seam: step %.3f, usual up to %.3f; %.1f dB, elsewhere %.1f to %.1f" % (
            seam, np.percentile(steps, 99), 20 * np.log10(here), 20 * np.log10(e.min()), 20 * np.log10(e.max()))
        assert seam < 1.5 * np.percentile(steps, 99) and e.min() * 0.9 < here < e.max() * 1.1, name
    print(line)
    assert np.abs(x).max() < 0.99, name


LOUD = {}


def recipes():
    def loops():
        global rng
        if not LOUD:
            for i, (name, make, db) in enumerate((("rev", loop_rev, -12.3), ("load", loop_load, -11.8), ("idle", loop_idle, -17.4))):
                kept = used[:]
                used.clear()
                rng = np.random.default_rng(1996 + i)
                LOUD[name] = (level(make()[0], db), used[:])
                used[:] = kept
        return LOUD

    def of(name):
        x, clips = loops()[name]
        for number in clips:
            use(number)
        return x

    yield "saw_idle.wav", lambda: (of("idle"), 0)
    yield "saw_rev.wav", lambda: onset(0.30, ((0, 52), (0.10, 112), (0.22, 182), (0.30, FULL)), of("rev"), -12.4, 0.09, power=env(int(0.30 * SR), (0, 0.45), (0.07, 0.95), (0.16, 1.1), (0.30, 1)), idle=env(int(0.30 * SR), (0, 0.5), (0.08, 0.1), (0.14, 0), (1, 0)), sputter=0.5, drive=1.3)
    yield "saw_load.wav", lambda: onset(0.15, ((0, FULL), (0.15, 118)), of("load"), -11.8, 0.06, bite=env(int(0.15 * SR), (0, 0.3), (0.06, 1), (1, 1)), scream=0.8, sputter=0.7, drive=1.5)
    yield "saw_back.wav", lambda: onset(0.15, ((0, 122), (0.15, FULL)), of("rev"), -12.4, 0.06, sputter=0.6, drive=1.3)
    yield "saw_start.wav", lambda: (start(of("idle")), None)
    yield "saw_down.wav", lambda: (down(of("idle")), None)
    yield "saw_wet.wav", lambda: (level(loop_wet(), -17.0), 0)
    yield "saw_flesh.wav", lambda: (flesh(), None)
    yield "saw_metal.wav", lambda: (metal(), None)
    yield "saw_stone.wav", lambda: (stone(), None)
    yield "saw_wood.wav", lambda: (wood(), None)
    yield "saw_pickup.wav", lambda: (pickup(), None)


def main():
    global folder, rng
    folder = Path(sys.argv[1])
    if "--fetch" in sys.argv:
        fetch()
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    rows = ["file\tclip of FSD50K\ttitle\tuploader\tlicence"]
    print("%98s" % "20 -80 -200 -800 -2000 -6000 -18000 Hz, dB of all")
    for i, (name, make) in enumerate(recipes()):
        used.clear()
        if only and only not in name:
            continue
        rng = np.random.default_rng(2000 + i)
        x, at = make()
        write(FOLDER / name, x, loop_at=at)
        check(name, x, at)
        for number in used:
            rows.append("\t".join([name, str(number), *CLIPS[number], "CC0 1.0"]))
    if "--long" in sys.argv:
        there = Path(sys.argv[sys.argv.index("--long") + 1])
        for i, make in enumerate((long_slow, long_start, long_scream)):
            if only and only not in make.__name__:
                continue
            used.clear()
            rng = np.random.default_rng(3000 + i)
            x = make()
            seconds = x.shape[1] / SR
            x = np.stack([resample_poly(c, 160, 147) for c in x])[:, :round(seconds * 48000)]
            x *= min(1, 0.707 / np.abs(x).max())
            write(there / f"{make.__name__}.wav", x, 48000)
            check(make.__name__, x.mean(0), None, 48000)
    if not only:
        (FOLDER / "saw_SOURCES.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
