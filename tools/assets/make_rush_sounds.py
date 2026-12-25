#!/usr/bin/env python3
"""Make the sounds of speed of ULTRAQOOKED, assets/qooked/sound/ultra/.   usage: make_rush_sounds.py ORIGINALS [--fetch] [--only NAME]

ORIGINALS is a folder with recordings in the public domain (CC0) as NUMBER.wav: clips of the FSD50K collection. --fetch brings those that
are missing, one at a time. Which clip is in which sound, and who made it, is written to SOURCES.tsv next to the sounds. The loops are
woven on a circle, so they have no seam. Chance starts from the same number every time: the same originals give the same files.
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
FOLDER = OUT / "sound/ultra"
rng = np.random.default_rng(480)

# number: title, who made it
CLIPS = {
    32646: ("Step 9.wav", "carrigsound"), 60002: ("Swoosh 15 Windy", "qubodup"), 60007: ("Swipe Whoosh", "qubodup"), 60009: ("swosh-22.flac", "qubodup"),
    60030: ("Swosh / Whoosh / Air Cut", "qubodup"), 97167: ("Skinnjacka.wav", "Ryding"), 155516: ("FireExtinguisher.wav", "Planet-Leader"),
    162252: ("High Seas Wind Ambient Noise", "qubodup"), 208689: ("jacket zipping and rustling", "Ownederd"),
    244407: ("Car passing by.wav", "961_Studios"), 244976: ("Wing Flap (Flag Flapping) 4a", "ani_music"),
    244977: ("Wing Flap (Flag Flapping) 3a", "ani_music"), 244978: ("Wing Flap (Flag Flapping) 2a", "ani_music"),
    266936: ("Bird Fly_.wav", "Claudio3R"), 273117: ("paving_18c_trekkingboots_run.wav", "sturmankin"),
    371717: ("F4_clothes in the wind.mp3", "Iamgiorgio"), 378173: ("windexplode.wav", "ghettovan"), 398399: ("Bang sound effect", "Caitlin_100"),
    401609: ("Air Explosion.wav", "1histori"), 411842: ("CAR PASSAGE - 2", "SamuelGremaud"),
    417660: ("Long-haul train passing by very fast.wav", "dersinnsspace"), 422859: ("WindBlowing.wav", "ciaranm758"),
    429176: ("CAR PASSAGE", "SamuelGremaud"), 429317: ("25-pasos fuerte sobre concreto.wav", "Tomycatts"), 432056: ("Wind deep blow", "otreck"),
}
EVAL = (244976, 244977, 244978)                                           # the rest is in the part "dev" of the collection
WHERE = "https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main/clips/%s/%d.wav"
folder = None
used = []                                                                 # the clips of the sound that is being made


def fetch():
    for number in CLIPS:
        path = folder / f"{number}.wav"
        if not path.exists():
            subprocess.run(["curl", "-fsSL", "-o", path, WHERE % ("eval" if number in EVAL else "dev", number)], check=True)
            time.sleep(1)


# --- Tools -------------------------------------------------------------------------------------------------------------------------------

def clip(number, start=0.0, end=None, lo=30, hi=16000):
    """A part of an original, in seconds, without rumble below `lo`."""
    if number not in used:
        used.append(number)
    rate, x = wavfile.read(folder / f"{number}.wav")
    x = x.astype(float) / 32768
    if x.ndim > 1:
        x = x.mean(1)
    if rate != SR:
        x = resample_poly(x, SR, rate)
    x = band(x - x.mean(), lo, hi)
    return x[int(start * SR):None if end is None else int(end * SR)]


def curve(f, lo, hi, order=4):
    """The gain of a band: flat between, `order` times 6 dB per octave outside."""
    f = np.maximum(f, 1e-3)
    return 1 / np.sqrt(1 + (lo / f) ** (2 * order)) / np.sqrt(1 + (f / hi) ** (2 * order))


def band(x, lo, hi, order=4, circle=False):
    n = len(x) if circle else len(x) + SR // 4
    f = np.fft.rfftfreq(n, 1 / SR)
    return np.fft.irfft(np.fft.rfft(x, n) * curve(f, lo, hi, order), n)[:len(x)]


def bell(x, hz, octaves, db, circle=False):
    """Louder or softer around one frequency."""
    n = len(x) if circle else len(x) + SR // 4
    f = np.maximum(np.fft.rfftfreq(n, 1 / SR), 1e-3)
    return np.fft.irfft(np.fft.rfft(x, n) * 10 ** (db / 20 * np.exp(-0.5 * (np.log2(f / hz) / octaves) ** 2)), n)[:len(x)]


def coloured(x, points, much=0.75, circle=False):
    """Bends the colour of a sound towards a smooth curve, given as (Hz, dB): what rings or whistles goes, the grain stays."""
    n = len(x) if circle else len(x) + SR // 4
    s = np.fft.rfft(x, n)
    f = np.maximum(np.fft.rfftfreq(n, 1 / SR), 1e-3)
    mids = 40 * 2 ** (np.arange(0, 26) / 3)
    have = np.array([10 * np.log10(np.mean(np.abs(s[(f >= m / 1.19) & (f < m * 1.19)]) ** 2) + 1e-15) for m in mids])
    want = np.interp(np.log2(mids), np.log2([p[0] for p in points]), [p[1] for p in points])
    gain = want - 10 * np.log10(mids) - have                                 # the curve speaks of thirds of octaves
    gain -= np.median(gain)
    gain = np.clip(gain, -24, 18) * much
    return np.fft.irfft(s * 10 ** (np.interp(np.log2(f), np.log2(mids), gain) / 20), n)[:len(x)]


def pitched(x, r):
    """Played r times as fast."""
    q = Fraction(1 / r).limit_denominator(60)
    return resample_poly(x, q.numerator, q.denominator)


def glide(x, r0, r1, n):
    """n samples of x whose speed goes from r0 to r1, as of something that passes."""
    fine = resample_poly(x, 4, 1)
    at = np.cumsum(np.linspace(r0, r1, n)) * 4
    return np.interp(at, np.arange(len(fine)), fine, right=0.0)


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


def bent(x, ceiling=0.93):
    """What sticks out is bent, not cut."""
    return ceiling * np.tanh(x / ceiling)


def level(x, db, ceiling=0.93):
    """The loudest twentieth of a second at `db`."""
    for _ in range(5):
        x = bent(x * 10 ** (db / 20) / loudest(x), ceiling)
    return x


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


def weave(parts, seconds, grains, even=0.7):
    """A loop out of `grains` short pieces from random places in the recordings. Every piece fades into the next, the last into the first."""
    n = int(seconds * SR)
    out = np.zeros(n)
    half = n / grains
    last = None
    for k in range(grains):
        a, b = int(k * half), int((k + 2) * half)
        x = parts[k % len(parts)]
        while True:
            i = rng.integers(0, len(x) - (b - a))
            if last is None or abs(i - last) > (b - a) // 2:
                break
        last = i
        g = x[i:i + b - a]
        w = np.sin(np.pi * (np.arange(b - a) + 0.5) / (b - a))              # two neighbours together: sin² + cos² = 1
        np.add.at(out, np.arange(a, b) % n, g * w * (rms(x) / rms(g)) ** even)
    return out


def steady(x, seconds=0.12, much=0.8, circle=False):
    """Fills holes and presses swells: the loudness of the last moments, turned round."""
    k = int(seconds * SR)
    w = np.hanning(2 * k + 1)
    n = len(x) if circle else len(x) + 4 * k
    e = np.fft.irfft(np.fft.rfft(np.pad(x, (0, n - len(x))) ** 2) * np.fft.rfft(np.roll(np.pad(w / w.sum(), (0, n - len(w))), -k)), n)[:len(x)]
    e = np.sqrt(np.maximum(e, 1e-12))
    return x * (np.median(e) / np.maximum(e, 0.03 * np.median(e))) ** much


def torn(x, by, much):
    """Gives a steady sound the flutter of another one."""
    k = int(0.012 * SR)
    e = np.sqrt(np.convolve(by[:len(x)] ** 2, np.ones(k) / k, "same")) + 0.15 * rms(by)
    e = e / np.median(e)
    return x[:len(e)] * np.clip(e, 0.2, 3.0) ** much


# --- The sounds -------------------------------------------------------------------------------------------------------------------------

def blows(n, slow, fast, rise, fall, soft, chance):
    """Blows of air on a circle: at uneven distances, `slow` to `fast` in a second, each quick to come and slower to go, and hard by chance."""
    gaps = 1 / np.exp(chance.uniform(np.log(slow), np.log(fast), int(2 * fast * n / SR)))
    gaps = gaps[:np.searchsorted(np.cumsum(gaps), n / SR)]
    out = np.zeros(n)
    t = np.arange(int(8 * fall * SR)) / SR
    for when in np.cumsum(gaps) * n / SR / gaps.sum():
        a, b = rise * chance.uniform(0.7, 1.5), fall * chance.uniform(0.6, 1.6)
        blow = (1 - np.exp(-t / a)) ** 2 * np.exp(-t / b)
        np.add.at(out, (int(when * SR) + np.arange(len(t))) % n, blow / blow.max() * (soft + (1 - soft) * chance.uniform() ** 1.5))
    return np.clip(out / np.percentile(out, 97), 0, 1.15)


LAP = 6.3


def storm():
    """How the air beats, from 0 to 1: broad swells, and in them quick ragged tears. It is the same for the three loops, which are equally long
    and which the game starts together: so they are one storm and not three."""
    chance = np.random.default_rng(1400)
    n = int(LAP * SR)
    return blows(n, 2.5, 7, 0.028, 0.150, 0.30, chance) * (0.40 + 0.60 * blows(n, 11, 30, 0.005, 0.020, 0.15, chance))


def swept(x, hz, q, circle=False):
    """A filter that lets one band through and whose place moves, `hz` for every sample. With a higher `q` it sings."""
    g = np.tan(np.pi * np.minimum(hz, 0.4 * SR) / SR)
    a = 1 / (1 + g * (g + 1 / q))
    first = len(x) // 8 if circle else 0                                    # on a circle it has to be under way at sample 0
    turn = lambda v: np.concatenate([v[len(v) - first:], v]).tolist()
    s1 = s2 = 0.0
    out = []
    for v, g1, a1 in zip(turn(x), turn(g), turn(a)):
        v3 = v - s2
        v1 = a1 * (s1 + g1 * v3)
        v2 = s2 + g1 * v1
        s1, s2 = 2 * v1 - s1, 2 * v2 - s2
        out.append(v1)
    return np.array(out[first:]) / q


def blown(x, beat, deep):
    """Softer by `deep` dB between the blows. What sticks out of the hardest ones is bent."""
    x = x * 10 ** (deep * (np.minimum(beat, 1.0) - 1) / 20)
    return np.tanh(x / rms(x) / 3)


def wind_low():
    """The deep part: air that presses on the ears. Below 110 Hz it is thin, for there the kick of the music lives."""
    a, b = steady(clip(432056, 0.3, 6.0, lo=45, hi=900)), steady(clip(378173, 0.4, 6.4, lo=40, hi=900))
    x = weave([unit(a), unit(b)], LAP, 14)
    x = coloured(x, [(50, -34), (80, -18), (120, -6), (180, 0), (300, 0), (450, -2), (700, -9), (1000, -20)], 0.95, True)
    x = steady(x, 0.05, 0.6, True)
    beat = storm()
    x = 0.35 * unit(x) + unit(swept(x, 160 * 2 ** (0.9 * beat), 1.3, True))
    # Filtered once more: what is bent gets edges, and they would crackle.
    return band(blown(band(x, 85, 900, 2, True), beat, 20), 85, 900, 4, True)


def wind_mid():
    """The roar: air that sings around 700 Hz, higher in every blow."""
    a, b = steady(clip(422859, 0.5, 11, lo=170, hi=8000)), steady(clip(162252, 0.5, 16, lo=220, hi=8000))
    x = weave([unit(a), unit(b)], LAP, 18)
    x = coloured(x, [(150, -16), (250, -4), (400, 0), (1500, 0), (2500, -4), (3500, -12), (5000, -18), (8000, -24), (12000, -36)], 0.95, True)
    x = steady(x, 0.05, 0.6, True)
    beat = storm()
    return blown(0.30 * unit(x) + unit(swept(x, 480 * 2 ** (1.2 * beat), 1.9, True)), beat, 16)


HISS = (417660, 4.0, 9.0)


def hiss(length, lo=2600):
    """Bright air from a random place: a train that passes at full speed, without the train."""
    at = rng.uniform(HISS[1], HISS[2] - length)
    return clip(HISS[0], at, at + length + 0.01, lo=lo)[:int(length * SR)]


def wind_high():
    """The edge of the wind, torn to shreds: it sings around 2000 Hz, below the hats. Above 5000 Hz there is only what flies off its hardest blows."""
    x = weave([unit(steady(clip(*HISS, lo=500), 0.05, 0.6))], LAP, 14)
    x = coloured(x, [(500, -26), (900, -7), (1400, 0), (2700, 0), (3800, -11), (6000, -20), (9000, -16), (11000, -20), (14000, -34)], 1.0, True)
    x = steady(x, 0.04, 0.6, True)
    beat = storm()
    x = 0.15 * unit(x) + unit(swept(x, 1350 * 2 ** (1.1 * beat), 2.4, True)) + 0.15 * unit(blown(band(x, 6000, 11000, 4, True), beat, 16))
    return band(blown(x, beat, 18), 400, 6300, 2, True)


def swing(number, top, r, before=0.05):
    """A recorded stroke through the air, cut so that it is loudest after `before` seconds."""
    x = pitched(clip(number, lo=90), r)
    k = int(0.02 * SR)
    e = np.convolve(x ** 2, np.ones(k) / k, "same")
    e[:int((top / r - 0.04) * SR)] = 0
    i = int(np.argmax(e)) - int(before * SR)
    return x[i:] if i >= 0 else np.concatenate([np.zeros(-i), x])


# A hop, four times different: the pitch, how long it is, a strap (where in clip 208689), when its slaps come, closer and closer until it snaps,
# and how loud the first one is; the wing beats in the snap, which are cloth with an edge (where in clip 266936, how loud); the stroke through the
# air (clip, its loudest place, how loud); the jacket (clip, from, to, how loud)
JUMPS = [(1.00, 1.00, 3.182, (0.000, 0.011, 0.019, 0.025), 0.40, (0.993, 0.90), (60007, 0.060, 0.90), (97167, 8.20, 8.56, 0.45)),    # it tears loose
         (0.84, 1.10, 11.679, (0.000, 0.013, 0.023, 0.030, 0.035), 0.36, (1.279, 0.55), (60002, 0.087, 0.75), (32646, 0.0, 0.30, 0.55)),    # it creaks
         (1.22, 0.86, 3.182, (0.000, 0.007), 0.50, (0.853, 1.15), (60009, 0.077, 1.25), (97167, 1.96, 2.40, 0.35)),                 # a quick flick
         (0.92, 1.00, 3.342, (0.000, 0.026), 0.85, (1.148, 0.60), (60030, 0.120, 0.55), (97167, 0.50, 0.88, 0.45))]                 # it slaps twice


def swell(n, top, end, sharp=1.6):
    """Soft up, softer down: air has no edge."""
    t = np.arange(n) / SR
    up = np.sin(0.5 * np.pi * np.clip(t / top, 0, 1)) ** 2
    return up * np.cos(0.5 * np.pi * np.clip((t - top) / (end - top), 0, 1)) ** sharp


def aligned(x, top, n):
    """n samples of x whose loudest place comes after `top` seconds."""
    k = int(0.03 * SR)
    i = int(np.argmax(np.convolve(x ** 2, np.ones(k) / k, "same"))) - int(top * SR)
    x = np.concatenate([np.zeros(max(0, -i)), x[max(0, i):], np.zeros(n)])
    return x[:n]


def crisp(x):
    """Like unit(), for what is over at once."""
    return x / loudest(x, 0.008)


def hard(x, db, knee=0.6, top=0.95):
    """Like level(), but only what sticks out above the knee is bent, so a hard front stays hard."""
    for _ in range(4):
        x = x * 10 ** (db / 20) / loudest(x)
        x = np.where(np.abs(x) > knee, np.sign(x) * (knee + (top - knee) * np.tanh((np.abs(x) - knee) / (top - knee))), x)
    return x


def snap(number, at, r, lo, hi, before, seconds):
    """A short place of an original, `before` seconds ahead of its edge, gone after `seconds`."""
    x = pitched(clip(number, at - 0.030, at + 0.12, lo=lo, hi=hi), r)
    x = x[int((0.030 / r - before) * SR):][:int(seconds * SR)]
    return crisp(x * env(len(x), (0, 0), (0.6 * before, 1), (before + 0.25 * seconds, 1), (0.6 * seconds, 0.30), (seconds, 0)))


def jet(start, length, lo=250):
    """Air under pressure, out of the steady part of a recorded fire extinguisher."""
    return steady(clip(155516, 0.45, 1.75, lo=lo, hi=15000), 0.03, 0.8)[int(start * SR):][:int(length * SR)]


def climbing(x, hz0, hz1, seconds, wide=0.5):
    """A band of steady air that climbs from hz0 to hz1 within `seconds`."""
    way = np.log2(hz0) + np.log2(hz1 / hz0) * np.clip(np.arange(len(x)) / SR / seconds, 0, 1)
    out = np.zeros(len(x))
    for mid in np.arange(np.log2(300), np.log2(15000), 0.25):
        out += band(x, 2 ** (mid - 0.125), 2 ** (mid + 0.125), 3) * np.exp(-0.5 * ((mid - way) / wide) ** 2)
    return out


def hop(kind, k):
    """A push off the ground: a strap that stretches and snaps, the jacket, and air that whips upwards. Landing and hop begin in the same moment
    when he hops on, so the hop leaves the first moment to the boots: first the stone, then the spring. The faster he is, the shorter and the
    steeper it gets. The leather between 900 and 2200 Hz carries it over the music; more hiss would only tire."""
    much = "abc".index(kind)
    length, r, wait = (0.240, 0.180, 0.130)[much], (0.94, 1.14, 1.36)[much], (0.020, 0.016, 0.013)[much]
    own, longer, strap, slaps, first, (wing, much_wing), (number, peak, much_air), (cloth, a, b, much_cloth) = JUMPS[k]
    own **= (1.0, 0.8, 0.7)[much]
    r *= own
    n = int(length * longer * SR)
    out = np.zeros(n)
    for i, at in enumerate(slaps):                                            # every slap is higher and harder than the one before
        last = i == len(slaps) - 1
        faster, seconds = (1.15, 0.034 - 0.004 * much) if last else (0.80 + 0.22 * i / len(slaps), 0.016)
        x = snap(208689, strap, r * faster, 350, 12000, 0.003, seconds)
        x = coloured(x, [(300, -7), (600, 0), (1000, 4), (1800, 4), (3000, much), (5000, -6 + much), (9000, -17), (14000, -28)], 0.6)
        put(out, wait + at / r ** 0.5, crisp(x), 1.2 if last else first + 0.10 * i)
    hit = wait + slaps[-1] / r ** 0.5
    put(out, hit - 0.001, bell(snap(266936, wing, r, 900, 14000, 0.003, 0.028), 3600, 0.6, 1), (0.50 + 0.05 * much) * much_wing)
    t = np.arange(n) / SR
    f = own * (150 + 45 * much) * (1 + 1.2 * np.clip((t - wait) / 0.045, 0, 1))         # the sole: a soft push that climbs as well
    sole = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.interp(t - wait, (0, 0.006, 0.016, 0.040 - 0.006 * much), (0, 1, 0.8, 0))
    out += (0.20 - 0.03 * much) * crisp(sole)
    jacket = aligned(pitched(clip(cloth, a, b, lo=300, hi=10000), r), hit + 0.006, n)
    jacket = coloured(jacket, [(250, -10), (500, -2), (1000, 0), (2000, 0), (4000, -4 + much), (8000, -14 + much), (13000, -26)], 0.8)
    out += 0.75 * much_cloth * crisp(jacket * env(n, (0, 0), (hit, 1), (hit + 0.10 * length, 0.55), (0.75 * length, 0.12), (length, 0)))
    # The whip: a stroke and a jet of air in a band that climbs by two octaves within a twentieth of a second
    air = swing(number, peak, 0.9 * r, hit + 0.02)
    air = unit(coloured(np.concatenate([air, np.zeros(n)])[:n], [(300, -4), (1000, 0), (6000, 0), (12000, -8)], 1.0))
    air += 0.5 * unit(torn(jet(0.05 + 0.25 * k, length * longer + 0.01), clip(371717, 1.6 + 1.9 * k, 2.1 + 1.9 * k, lo=300), 0.6)[:n])
    way = (0.062, 0.054, 0.046)[much]
    air[int(hit * SR):] = climbing(air[int(hit * SR):], (680, 800, 950)[much] * own, (2900, 3600, 4400)[much] * own, way, 0.4)
    air *= env(n, (0, 0), (hit, 0), (hit + 0.008, 0.6), (hit + 0.7 * way, 1), (hit + 1.2 * way, 0.45), (hit + 2.2 * way, 0.08), (0.3, 0))
    out += 0.26 * much_air * crisp(air)
    out = bell(bell(out, 1450, 0.55, (4, 3, 1.5)[much]), 9500, 0.6, (-1, -2, -4)[much])
    return hard(ends(out, 0.004, 0.012), (-7.6, -7.9, -9.6)[much])


# Boots on stone: a heavy step on concrete and a step of a run on paving stones, both from their edge on, the pitch, and when the other sole follows
FLOORS = [((429317, 2.824), (273117, 2.742), 1.00, 0.017), ((429317, 0.994), (273117, 6.973), 1.16, 0.026),
          ((429317, 2.113), (273117, 9.504), 0.88, 0.034)]


def land(k):
    """Boots that hit stone at full speed: grit and the crack of a heel at once, a tight blow under it, and gone before the hop snaps. The blow
    stays above the kick of the music, which would swallow it."""
    n = int(0.14 * SR)
    t = np.arange(n) / SR
    heavy, quick, tune, other = FLOORS[k]
    f = tune ** 0.6 * (98 + 170 * np.exp(-t / 0.007))
    out = 0.72 * crisp(np.tanh(1.5 * np.sin(2 * np.pi * np.cumsum(f) / SR)) * env(n, (0, 0), (0.002, 1), (0.024, 0.85), (0.048, 0.22), (0.075, 0)))
    boot = coloured(snap(*quick, 0.95 * tune, 110, 8000, 0.003, 0.070), [(110, 0), (180, 0), (340, -9), (700, -3), (1500, 0), (3000, -4), (7000, -14)], 0.7)
    put(out, 0.0, crisp(boot), 0.90)
    grit = bell(snap(*heavy, 1.12 * tune, 1300, 14000, 0.0015, 0.050), 2900, 0.7, 4)
    heel = bell(snap(429317, 0.994, 0.90 * tune, 600, 6000, 0.0015, 0.045), 1500, 0.5, 5)
    crack = bell(snap(398399, 0.213, 0.72 * tune, 1300, 12000, 0.001, 0.022), 2700, 0.6, 3)
    put(out, 0.0, crisp(grit) * env(len(grit), (0, 1), (0.012, 1), (0.018, 0.28), (0.050, 0)), 1.00)
    put(out, 0.0, crisp(heel) * env(len(heel), (0, 1), (0.015, 1), (0.024, 0.30), (0.045, 0)), 1.00)
    put(out, 0.0, crisp(crack) * env(len(crack), (0, 1), (0.007, 1), (0.016, 0.15), (0.022, 0)), 0.70)
    put(out, other, crisp(grit) * env(len(grit), (0, 1), (0.005, 0.8), (0.022, 0)), 0.26)
    out = bell(bell(bell(out, 340, 0.4, -4), 68, 0.4, -3), 165, 0.35, 2)
    return hard(ends(out, 0.0005, 0.03), -8.2)


def hall(x, seconds, lo, hi):
    """A dense tail."""
    n = int(seconds * 2 * SR)
    h = band(rng.standard_normal(n), lo, hi) * np.exp(-np.arange(n) / SR * 6.9 / seconds)
    m = len(x) + n
    return np.fft.irfft(np.fft.rfft(x, m) * np.fft.rfft(h / np.sqrt(np.sum(h ** 2)), m), m)[:len(x)]


ROOT = 43.654                                                               # an F, as in the songs of the mode. Octaves and fifths fit them all


def dirty(x, drive, fold=0.0):
    """Overdriven, four times as fine, so that nothing false is mirrored down. `fold` turns the tops round: that tears."""
    y = drive * resample_poly(x, 4, 1)
    y = (1 - fold) * np.tanh(y) + fold * np.sin(1.7 * y)
    return resample_poly(y, 1, 4)[:len(x)]


def saws(notes, n, scoop, up=0.0):
    """A stack of machines a little out of tune. It jumps into its notes from `scoop` semitones away and leaves them upwards by `up`."""
    t = np.arange(4 * n) / (4 * SR)
    way = np.cumsum(2 ** ((scoop * np.exp(-t / 0.010) + up * np.clip((t - 0.16) / 0.5, 0, 1) ** 1.5) / 12)) / (4 * SR)
    x = np.zeros(4 * n)
    for i, hz in enumerate(notes):
        for cents in (-13, -5, 6, 14):
            x += (2 * ((hz * 2 ** (cents / 1200) * way + rng.uniform()) % 1.0) - 1) * 0.88 ** i
    return resample_poly(x, 1, 4)[:n]


def closing(x, tops):
    """A filter whose edge moves: `tops` are (second, Hz)."""
    edge = np.log2(env(len(x), *tops))
    out = np.zeros(len(x))
    for i in range(16):
        mid = np.log2(60) + 0.5 * i
        out += band(x, 2 ** (mid - 0.25), 2 ** (mid + 0.25), 3) / (1 + np.exp(np.clip(7 * (mid - edge), -50, 50)))
    return out


def comb(x, ms0, ms1, much):
    """The same sound again, late by a delay that moves: one ear hears width in that."""
    n = len(x)
    at = np.arange(n) - np.geomspace(ms0, ms1, n) / 1000 * SR
    return x + much * np.interp(at, np.arange(n), x, left=0.0)


def rush(stage):
    """A new speed: a blow, a crack and a torn stab of octaves and fifths, and air that is torn upwards. Every stage has more notes, more dirt
    and more air than the one before, and it counts: the first hits once, the second twice, the third three times."""
    length = (0.70, 0.86, 1.02)[stage]
    n = int(length * SR)
    t = np.arange(n) / SR
    # The blow falls at once to 100 Hz and stays above 55 Hz for a tenth of a second: deeper it would be lost
    f = ROOT * (1 + 7.5 * np.exp(-t / 0.008) + (1.75, 1.15, 1.15)[stage] * np.exp(-t / (0.070, 0.110, 0.110)[stage]))
    p = 2 * np.pi * np.cumsum(f) / SR
    blow = band(dirty(np.sin(p) + 0.35 * np.sin(2 * p), 1.8 + 0.8 * stage), 34, 1200 + 1200 * stage, 2)
    blow *= env(n, (0, 0), (0.001, 1), (0.060, 1), (0.13, 0.50), (0.24 + 0.09 * stage, 0.20 + 0.04 * stage), (0.42 + 0.17 * stage, 0.03),
                (length, 0))
    notes = [(2, 3, 4, 6), (2, 3, 4, 6, 8, 12), (1, 2, 3, 4, 6, 8, 12, 16)][stage]      # times the root: octaves and fifths
    chord = saws([ROOT * c for c in notes], n, 7.0, (0, 7, 12)[stage])
    top = (5000, 7500, 12000)[stage]
    chord = closing(chord / rms(chord), [(0, top), (0.040, top), (0.14, 0.40 * top), (0.30, 0.22 * top), (length, (0.10, 0.35, 0.80)[stage] * top)])
    chord = dirty(chord, (2.8, 4.0, 5.5)[stage], (0.14, 0.26, 0.42)[stage])
    chord = bell(band(comb(chord, 1.2, 7.0, 0.35 + 0.15 * stage), 120, 1.3 * top, 2), 1300, 0.8, (1, 4, 4)[stage])
    chord = bell(bell(chord, 3600, 0.45, (-1.5, -6, -5.5)[stage]), 340, 0.45, (0, 0, -4)[stage])
    chord *= env(n, (0, 0), (0.001, 1), (0.050, 1), (0.10, 0.60), (0.20, 0.46), (0.30 + 0.12 * stage, 0.26), (0.44 + 0.24 * stage, 0.08),
                 (length, 0))
    out = 1.25 * crisp(blow) + (1.00, 1.05, 1.15)[stage] * crisp(chord)
    crack = snap(398399, 0.213, 0.75 - 0.10 * stage, 500, 15000, 0.0015, 0.050 + 0.030 * stage)
    put(out, 0.0, band(crack, 500, 9000), (1.00, 1.15, 1.30)[stage])
    blast = clip(401609, 0.19, 0.74, lo=300, hi=15000)
    blast *= env(len(blast), (0, 1), (0.05, 0.8), (0.10 + 0.10 * stage, 0.2), (0.25 + 0.15 * stage, 0))
    put(out, 0.001, crisp(blast), (0.12, 0.30, 0.48)[stage])
    air = climbing(jet(0.1, length)[:n], 700, (2500, 4500, 8000)[stage], 0.65 * length, 0.6) * swell(n, 0.20 * length, 0.85 * length, 1.3)
    out += (0.09, 0.14, 0.21)[stage] * unit(comb(air, 6.0, 0.7, 0.8))
    out += 0.14 * unit(hall(band(chord, 300, 9000), 0.30 + 0.12 * stage, 300, 8000)) * env(n, (0, 0), (0.03, 1), (length, 0.2))
    out *= env(n, (0, 1.35), (0.014, 1.35), (0.035, 1), (0.60 * length, 1), (length, 0))      # the front sticks out
    out = hard(ends(bell(bell(out, 112, 0.35, (3, 1.5, 0)[stage]), 3700, 0.35, (0, -2, 0)[stage]), 0.0004, 0.10), (-6.3, -6.5, -6.1)[stage])
    step = 0.092                                                              # not quite a sixteenth note at 150 beats a minute
    short = out[:int(0.062 * SR)] * env(int(0.062 * SR), (0, 1), (0.034, 0.85), (0.062, 0))
    whole = np.zeros(int(step * stage * SR) + n)
    for i in range(stage):
        put(whole, step * i, short, (0.55, 0.75)[i + 2 - stage])
    put(whole, step * stage, out)
    return whole


CARS = [(244407, 1.15, 2.6), (411842, 3.2, 3.3), (429176, 18.1, 2.5), (244407, 1.15, 3.2)]
SLAPS = [(244978, 0.105, 1.7), (244976, 0.085, 1.9), (244977, 0.125, 1.6), (244976, 0.085, 1.6)]                   # the flag again, much faster


def passing(k):
    """An edge that goes by at the ear, a whip of pressure: it rushes up, cracks, and falls by two octaves. Over in an eighth of a second."""
    n = int(0.13 * SR)
    t = np.arange(n) / SR
    top = 0.028                                                             # the game starts it when the edge is beside him
    after = np.maximum(t - top, 0)
    up = np.minimum(t / top, 1)
    tune = (1.0, 1.11, 0.90, 1.05)[k]
    number, peak, r = CARS[k]
    car = clip(number, max(0.0, peak - 0.3), peak + 1.0, lo=90, hi=14000)
    air = unit(glide(car, 2.0 * r, 0.8 * r, n)) + unit(coloured(hiss(0.13, 300), [(200, 0), (6000, 0), (9000, -12), (14000, -30)], 0.95))
    whip = swept(steady(air, 0.01, 0.8), tune * (330 + 2300 * np.exp(-after / 0.026)) * (0.30 + 0.70 * up ** 2), 1.7) * up ** 1.6 * np.exp(-after / 0.027)
    number, peak, r = SLAPS[k]
    crack = np.concatenate([swing(number, peak, r * tune, top), np.zeros(n)])[:n] + 0.5 * loudest(clip(number)) * unit(hiss(0.13, 1500))
    crack = coloured(crack, [(500, -26), (900, -7), (1300, 0), (2500, 0), (3500, -9), (6000, -19), (9000, -26), (14000, -36)], 0.95)
    crack *= np.exp(np.minimum(t - top, 0) / 0.006) * np.exp(-after / 0.016)
    f = tune ** 0.5 * (78 + 90 * np.exp(-np.maximum(t - 0.4 * top, 0) / 0.018))
    push = np.sin(2 * np.pi * np.cumsum(f) / SR) * up ** 1.5 * np.exp(-after / 0.026)
    out = 1.0 * push / loudest(push, 0.02) + 1.0 * whip / loudest(whip, 0.02) + 0.55 * crack / loudest(crack, 0.01)
    out = level(band(bell(np.tanh(1.1 * out), 270, 0.45, -8), 38, 9000, 3), -4.2) * (0.5 + 0.5 * up) * np.exp(-after / 0.070)
    out = ends(bell(bell(out, 260, 0.45, -3), 4500, 0.7, -4), 0.002, 0.03)          # no cardboard, and no snare
    return out * 0.8 / np.abs(out).max()


# --- Files ------------------------------------------------------------------------------------------------------------------------------

DONE = {"wind": "short pieces woven into a loop without a seam, filtered, evened out", "hop": "pitched, cut, filtered, layered, shaped",
        "land": "cut, pitched, filtered, layered, shaped", "rush": "pitched, filtered, layered with tones of our own",
        "pass": "much faster, falling, cut, filtered, layered with a tone of our own"}


def recipes():
    yield "wind_low.wav", wind_low, -12.0
    yield "wind_mid.wav", wind_mid, -14.5
    yield "wind_high.wav", wind_high, -18.0
    for kind in "abc":
        for k in range(4):
            yield f"hop_{kind}{k + 1}.wav", lambda: hop(kind, k), None
    for k in range(3):
        yield f"land_{k + 1}.wav", lambda: land(k), None
    for k in range(3):
        yield f"rush_{k + 1}.wav", lambda: rush(k), None
    for k in range(4):
        yield f"pass_{k + 1}.wav", lambda: passing(k), None


def write(name, x, loop):
    pcm = np.clip(np.rint(x * 32767), -32767, 32767).astype("<i2").tobytes()
    body = b"fmt " + struct.pack("<IHHIIHH", 16, 1, 1, SR, SR * 2, 2, 16) + b"data" + struct.pack("<I", len(pcm)) + pcm
    if loop:                                                                # a Quake engine goes on at sample 0
        body += b"cue " + struct.pack("<II", 28, 1) + struct.pack("<II4sIII", 1, 0, b"data", 0, 0, 0)
    (FOLDER / name).write_bytes(b"RIFF" + struct.pack("<I", 4 + len(body)) + b"WAVE" + body)


def check(name, x, loop):
    p = np.abs(np.fft.rfft(x)) ** 2
    f = np.fft.rfftfreq(len(x), 1 / SR)
    shares = [10 * np.log10(p[(f >= a) & (f < b)].sum() / p.sum() + 1e-9) for a, b in ((20, 120), (120, 300), (300, 2000), (2000, 6000), (6000, 18000))]
    line = "%-14s %5.2f s  peak %5.1f  rms %6.1f  loudest %6.1f  edge %4.1f | %s" % (
        name, len(x) / SR, *(20 * np.log10(v) for v in (np.abs(x).max(), rms(x), loudest(x), loudest(x, 0.003) / loudest(x))), " ".join("%6.1f" % s for s in shares))
    if loop:
        # The step over the seam and the loudness around it are as everywhere else in the loop.
        steps = np.abs(np.diff(x))
        seam = abs(x[0] - x[-1])
        k = int(0.03 * SR)
        e = np.array([rms(np.roll(x, -i)[:k]) for i in range(0, len(x), k)])
        here = rms(np.roll(x, k // 2)[:k])
        line += "  seam: step %.4f, usual up to %.4f; loudness %.1f dB, elsewhere %.1f to %.1f" % (
            seam, np.percentile(steps, 99), 20 * np.log10(here), 20 * np.log10(e.min()), 20 * np.log10(e.max()))
        assert seam < 1.5 * np.percentile(steps, 99) and e.min() * 0.95 < here < e.max() * 1.05, name
    print(line)
    assert np.abs(x).max() < 0.98, name


def main():
    global folder, rng
    folder = Path(sys.argv[1])
    if "--fetch" in sys.argv:
        fetch()
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    FOLDER.mkdir(parents=True, exist_ok=True)
    rows = ["file\tclip of FSD50K\ttitle\tuploader\tlicence\twhat was done"]
    print("%-14s %73s" % ("", "20-120 -300 -2000 -6000 -18000 Hz, dB of all"))
    for i, (name, make, db) in enumerate(recipes()):
        used.clear()
        rng = np.random.default_rng(480 + i)
        if only and not name.startswith(only):
            continue
        x = make()
        loop = db is not None
        if loop:
            x = bent(x * 10 ** (db / 20) / rms(x))
        write(name, x, loop)
        check(name, x, loop)
        for number in used:
            rows.append("\t".join([name, str(number), *CLIPS[number], "CC0 1.0", DONE[name.split("_")[0]]]))
    if not only:
        (FOLDER / "SOURCES.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
