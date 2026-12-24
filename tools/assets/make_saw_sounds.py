#!/usr/bin/env python3
"""Synthesise the chainsaw's sounds into assets/qooked/sound/weapons/.   usage: make_saw_sounds.py [--check FOLDER]

A two-cylinder two-stroke: every ignition is a pressure pulse and a puff of noise, the exhaust pipes answer with their
resonances, the chain adds a rattle at the rate of its links. Loops are computed on a circle, so they have no seam.
Everything is our own; no recording was used.
"""
import struct
import sys

import numpy as np

from quakelib import OUT, ROOT

SR = 44100
rng = np.random.default_rng(1996)


def resonances(n, peaks, comb=None, low=30, high=12000):
    """Frequency response for n samples on a circle. peaks: (Hz, width in Hz, gain); comb: (seconds, feedback)."""
    f = np.fft.rfftfreq(n, 1 / SR)
    s = 1j * f
    h = np.zeros(len(f), complex)
    for f0, bw, g in peaks:
        h += g * (s * bw) / (f0 ** 2 - f ** 2 + s * bw)
    if comb:
        h = h / (1 - comb[1] * np.exp(-2j * np.pi * f * comb[0]) / np.sqrt(1 + (f / 2500) ** 2))
    return h * (f / low) ** 2 / (1 + (f / low) ** 2) / (1 + (f / high) ** 4)


ring = lambda x, h: np.fft.irfft(np.fft.rfft(x) * h, len(x))
band = lambda x, lo, hi: ring(x, resonances(len(x), [((lo * hi) ** 0.5, hi - lo, 1.0)], low=lo, high=hi))
noise = lambda n: rng.standard_normal(n)


def add(buf, at, wave, circle):
    i = int(at)
    k = np.arange(i, i + len(wave))
    if circle:
        np.add.at(buf, k % len(buf), wave)
    else:
        ok = (k >= 0) & (k < len(buf))
        buf[k[ok]] += wave[ok]


def ignition(n, times, amps, circle=True, tau=0.0011, puff=0.35):
    """Pressure at the exhaust valves."""
    e = np.zeros(n)
    t = np.arange(int(0.014 * SR)) / SR
    for at, a in zip(times, amps):
        frac = at * SR - np.floor(at * SR)
        q = np.maximum(t - frac / SR, 0) / tau
        w = q * np.exp(1 - q) - 0.35 * (q / 2.6) * np.exp(1 - q / 2.6)
        w = w + puff * noise(len(t)) * np.exp(-t / 0.0035) * 0.5
        add(e, np.floor(at * SR), w * a, circle)
    return e


PIPES = [(92, 60, 1.0), (185, 90, 1.25), (390, 150, 0.95), (760, 260, 0.9), (1450, 520, 0.75), (2900, 1200, 0.42)]


def exhaust(e, drive=1.6, open_=1.0, comb=(0.0062, -0.55)):
    peaks = [(f * open_, bw, g) for f, bw, g in PIPES]
    x = ring(e, resonances(len(e), peaks, comb, high=9000))
    x = x / np.abs(x).max()
    return np.tanh(x * drive * 1.6 + 0.12) - np.tanh(0.12)


def beats(count, length, uneven=0.10, second=0.76, jitter=0.006, wobble=0.12):
    """count ignitions spread over a loop, the second cylinder weaker and off the beat."""
    k = np.arange(count)
    t = (k + uneven * (k % 2) + jitter * count / 40 * noise(count) * 0.3) * length / count
    return t, np.where(k % 2, second, 1.0) * (1 + wobble * noise(count))


def chain(n, rate, circle_len, lo=1900, hi=7500):
    """Links over the sprocket: noise chopped at the link rate, with a ring of steel in it."""
    t = np.arange(n) / SR
    k = round(rate * circle_len) / circle_len
    chop = (0.5 + 0.5 * np.cos(2 * np.pi * k * t)) ** 3
    slow = 1 + 0.25 * np.cos(2 * np.pi * round(3 * circle_len) / circle_len * t)
    x = band(noise(n), lo, hi) * (0.25 + chop) * slow
    steel = ring(noise(n) * chop, resonances(n, [(3170, 40, 1), (4310, 50, 0.8), (5230, 45, 0.7), (6890, 70, 0.5)], low=1500))
    return x / x.std() + 0.8 * steel / steel.std()


def rms(x):
    return np.sqrt(np.mean(x ** 2))


def level(x, db, ceiling=0.93):
    """Set the loudness; what sticks out is bent, not cut."""
    x = x - x.mean()
    for _ in range(6):
        x = x * 10 ** (db / 20) / rms(x)
        x = ceiling * np.tanh(x / ceiling)
    return x


def loop_idle():
    L = 2.0
    n = int(L * SR)
    t, a = beats(58, L, uneven=0.16, second=0.62, wobble=0.16)
    a = a * (1 + 0.22 * np.cos(2 * np.pi * 6 * t / L))                  # it lopes
    x = exhaust(ignition(n, t, a, puff=0.5), 1.25)
    # loose parts: chain links and tin answer every other ignition
    r = np.zeros(n)
    for at, q in zip(t, a):
        if rng.random() < 0.7:
            w = noise(500) * np.exp(-np.arange(500) / 90)
            add(r, (at + rng.uniform(0, 0.012)) * SR, w * q * rng.uniform(0.3, 1), True)
    r = ring(r, resonances(n, [(1130, 60, 0.7), (2370, 70, 1), (3490, 90, 0.9), (5120, 160, 0.6)], low=700))
    return level(x + 0.16 * r / r.std() * rms(x) * 1.6, -17.5)


def loop_rev():
    L = 1.6
    n = int(L * SR)
    t, a = beats(236, L, uneven=0.07, second=0.80, jitter=0.02, wobble=0.13)
    t = t + 0.0011 * np.sin(2 * np.pi * 7 * t / L)                      # the governor hunts
    e = ignition(n, t, a, tau=0.0008, puff=0.55)
    x = exhaust(e, 2.4, 1.18, (0.0049, -0.6))
    x = x + 0.55 * exhaust(e, 3.0, 1.9, (0.0031, -0.5))
    return level(x / rms(x) + 0.42 * chain(n, 71, L), -12.5)


def loop_load():
    """Something between the teeth: a fifth of its speed gone, uneven, rough, the pipes choke."""
    L = 1.6
    n = int(L * SR)
    t, a = beats(186, L, uneven=0.13, second=0.58, jitter=0.05, wobble=0.26)
    t = t + 0.0022 * np.sin(2 * np.pi * 11 * t / L) + 0.0012 * np.sin(2 * np.pi * 17 * t / L)
    a = a * (1 + 0.24 * np.cos(2 * np.pi * 15 * t / L))                  # it fights
    e = ignition(n, t, a, tau=0.0012, puff=0.75)
    x = exhaust(e, 3.6, 0.94, (0.0066, -0.62))
    x = x + 0.40 * exhaust(e, 3.4, 1.45, (0.0037, -0.5))
    low = band(noise(n), 60, 260)
    return level(x / rms(x) + 0.30 * chain(n, 54, L, 1300, 5600) + 0.30 * low / rms(low), -11.8)


def bend(loop, L, hz, amp, open_):
    """The way from one speed to another, poured into the loop that follows."""
    n = int(L * SR)
    t = np.arange(n) / SR
    x = exhaust(swept(L, curve(*hz), curve(*amp), tau=0.0010, puff=0.6), 2.8, open_, (0.0057, -0.6)) + 0.09 * chain(n, 60, L)
    x = level(x, -12.0)
    x[:200] *= np.linspace(0, 1, 200)
    return np.concatenate([pour(x, loop, 0.06), loop]), n


def loop_wet():
    L = 2.0
    n = int(L * SR)
    t, a = beats(118, L, uneven=0.12, second=0.7, wobble=0.25)
    x = exhaust(ignition(n, t, a, puff=0.8), 1.5, 0.8)
    x = ring(x, resonances(n, [(120, 120, 1.0), (260, 180, 0.8), (520, 220, 0.25)], high=700))
    b = np.zeros(n)
    for _ in range(64):                                                  # bubbles: short, rising, round
        d = rng.uniform(0.02, 0.07); f0 = rng.uniform(280, 900)
        q = np.arange(int(d * SR)) / SR
        add(b, rng.uniform(0, n), np.sin(2 * np.pi * (f0 * q + f0 * rng.uniform(1.5, 5) * q * q)) * np.sin(np.pi * q / d) ** 2 * rng.uniform(0.2, 1), True)
    return level(x / rms(x) + 0.55 * b / rms(b), -17)


def swept(length, rate, amp, **k):
    """An engine whose speed follows a curve: rate(t) ignitions per second."""
    n = int(length * SR)
    t = np.arange(n) / SR
    ph = np.cumsum(rate(t)) / SR
    k_ = np.arange(1, int(ph[-1]))
    at = np.interp(k_ + 0.12 * (k_ % 2), ph, t)
    a = amp(at) * np.where(k_ % 2, 0.76, 1.0) * (1 + 0.14 * noise(len(at)))
    return ignition(n, at, a, circle=False, **k)


def pour(x, loop, start_at_end=0.12):
    """Let a sound end in the last moments of a loop, so that the loop can take over from its first sample."""
    k = int(start_at_end * SR)
    f = np.linspace(0, 1, k)
    x = x.copy()
    x[-k:] = x[-k:] * np.sqrt(1 - f) + loop[-k:] * np.sqrt(f)
    return x


def curve(*pts):
    ts, vs = zip(*pts)
    return lambda t: np.interp(t, ts, vs)


def start(idle):
    L = 1.35
    n = int(L * SR)
    t = np.arange(n) / SR
    out = np.zeros(n)
    for at, power in ((0.13, 0.7), (0.34, 1.0)):                          # two pulls at the rope
        d = 0.17
        q = np.clip((t - at) / d, 0, 1); on = (t > at) & (t < at + d)
        clicks = np.sin(2 * np.pi * np.cumsum(60 + 260 * q) / SR) > 0.75
        zip_ = band(noise(n), 900, 5200) * (0.35 + clicks) * np.sin(np.pi * q) * on
        out += 0.40 * power * zip_ / np.abs(zip_).max()
    # one dry cough, then it catches, roars and falls back
    e = swept(L, curve((0, 9), (0.18, 10), (0.36, 14), (0.47, 34), (0.62, 128), (0.86, 142), (1.0, 96), (1.2, 40), (L, 29)),
              curve((0, 0), (0.17, 0), (0.18, 0.6), (0.33, 0.5), (0.44, 0.7), (0.5, 1.2), (0.7, 1.35), (0.9, 1.1), (1.15, 0.62), (L, 0.5)), puff=0.6)
    out += 0.62 * exhaust(e, 2.0, 1.05)
    c = chain(n, 66, L)
    out += 0.045 * c * curve((0, 0), (0.5, 0), (0.7, 1), (0.95, 0.9), (1.2, 0.12), (L, 0))(t)
    return pour(level(out, -12.5), idle * 0.6 / 1.0)                      # the game plays the idle loop at 0.6


def rev(loop):
    L = 0.30
    n = int(L * SR)
    t = np.arange(n) / SR
    e = swept(L, curve((0, 60), (0.12, 110), (0.24, 150), (L, 147.5)), curve((0, 0.7), (0.1, 1.2), (L, 1.0)), tau=0.0009, puff=0.6)
    x = exhaust(e, 2.4, 1.12, (0.0049, -0.6)) + 0.3 * chain(n, 71, L) * 0.3 * (t / L)
    x = level(x, -12.0)
    x[:200] *= np.linspace(0, 1, 200)
    return np.concatenate([pour(x, loop, 0.10), loop]), n


def down(idle):
    L, tail = 0.75, 0.55
    n = int((L + tail) * SR)
    t = np.arange(n) / SR
    e = swept(L + tail, curve((0, 146), (0.1, 138), (0.35, 74), (0.6, 36), (L, 29), (1.0, 20), (L + tail, 9)),
              curve((0, 1.1), (0.15, 0.9), (0.5, 0.62), (L, 0.5), (1.1, 0.35), (L + tail, 0.1)), puff=0.55)
    x = exhaust(e, 1.9, 1.05) + 0.05 * chain(n, 58, L) * np.exp(-t / 0.16)
    x = level(x, -15.5)
    k = int(L * SR)                                                       # at 0.75 s the game starts the idle loop, unless the saw was put away
    w = np.exp(-((t - L) / 0.05) ** 2)
    m = np.zeros(n); m[k - 4000:k] = idle[-4000:] * 0.6; m[k:k + 4000] = idle[:4000] * 0.6
    x = x * (1 - w) + m * w
    return x * np.clip((L + tail - t) / 0.12, 0, 1)


def flesh():
    n = int(0.46 * SR)
    t = np.arange(n) / SR
    teeth = 0.5 + 0.5 * np.sin(2 * np.pi * np.cumsum(74 + 9 * np.sin(2 * np.pi * 5 * t)) / SR)
    wet = band(noise(n), 260, 1500) * (0.25 + teeth ** 2) + 0.55 * band(noise(n), 1700, 5200) * teeth ** 4
    drops = np.zeros(n)
    for _ in range(26):
        d = rng.uniform(0.008, 0.03); q = np.arange(int(d * SR)) / SR; f0 = rng.uniform(240, 900)
        add(drops, rng.uniform(0, 0.4) * SR, np.sin(2 * np.pi * (f0 * q - f0 * 6 * q * q)) * np.exp(-q / d * 3) * rng.uniform(0.4, 1), False)
    bone = np.zeros(n)
    for _ in range(9):
        w = noise(260) * np.exp(-np.arange(260) / 40)
        add(bone, rng.uniform(0, 0.38) * SR, w * rng.uniform(0.5, 1), False)
    bone = ring(bone, resonances(n, [(620, 120, 1), (1480, 220, 0.9), (2650, 300, 0.5)], low=300))
    thump = np.sin(2 * np.pi * 62 * t) * (0.4 + teeth) * 0.5
    x = wet / wet.std() + 0.75 * drops / drops.std() + 0.6 * bone / bone.std() + 0.7 * thump
    env = np.minimum(t / 0.012, 1) * np.clip((0.46 - t) / 0.09, 0, 1)
    return level(x * env, -12.0)


def grind(modes, noise_band, grain, metal, db):
    n = int(0.52 * SR)
    t = np.arange(n) / SR
    rate = 74 + 10 * np.sin(2 * np.pi * 6.3 * t + 1)
    teeth = 0.5 + 0.5 * np.sin(2 * np.pi * np.cumsum(rate) / SR)
    ex = noise(n) * (0.15 + teeth ** 3)
    k = np.zeros(n)
    for _ in range(grain):
        w = noise(120) * np.exp(-np.arange(120) / 22)
        add(k, rng.uniform(0, 0.46) * SR, w * rng.uniform(0.2, 1) ** 2, False)
    body = ring(ex + 1.5 * k, resonances(n, modes, low=350, high=11000))
    hiss = band(noise(n), *noise_band) * (0.3 + teeth ** 2)
    x = metal * body / body.std() + hiss / hiss.std() * 0.7 + 0.8 * k / k.std()
    env = np.minimum(t / 0.006, 1) * np.clip((0.52 - t) / 0.12, 0, 1) * (0.8 + 0.2 * np.sin(2 * np.pi * 9 * t))
    return level(x * env, db)


def pickup():
    n = int(0.95 * SR)
    t = np.arange(n) / SR
    x = np.zeros(n)
    for at, a in ((0.0, 1.0), (0.055, 0.5), (0.12, 0.7)):                 # it is heavy
        w = np.zeros(n); add(w, at * SR, noise(160) * np.exp(-np.arange(160) / 30), False)
        w = ring(w, resonances(n, [(310, 14, 1), (742, 18, 0.9), (1263, 20, 0.8), (2210, 26, 0.7), (3517, 40, 0.5), (5150, 60, 0.3)], low=120))
        x += a * w / np.abs(w).max()
    r = chain(n, 34, 0.95) * curve((0, 0), (0.1, 0.2), (0.2, 0.10), (0.4, 0.02), (0.95, 0))(t)
    e = swept(0.95, curve((0, 20), (0.25, 40), (0.45, 128), (0.6, 120), (0.95, 30)), curve((0, 0), (0.2, 0), (0.26, 0.7), (0.5, 1.2), (0.95, 0.2)), puff=0.6)
    x = 0.8 * x + 0.5 * r + 0.75 * exhaust(e, 1.8) * np.clip((0.95 - t) / 0.35, 0, 1)
    return level(x, -12.0) * np.clip((0.95 - t) / 0.03, 0, 1)


def write(name, x, loop_at=None):
    pcm = np.clip(np.rint(x * 32767), -32767, 32767).astype("<i2").tobytes()
    body = b"fmt " + struct.pack("<IHHIIHH", 16, 1, 1, SR, SR * 2, 2, 16) + b"data" + struct.pack("<I", len(pcm)) + pcm
    if loop_at is not None:                                               # where a Quake engine goes on after the last sample
        body += b"cue " + struct.pack("<II", 28, 1) + struct.pack("<II4sIII", 1, loop_at, b"data", 0, 0, loop_at)
    path = OUT / "sound/weapons" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(body)) + b"WAVE" + body)
    return x


def main():
    idle, rv, wet = loop_idle(), loop_rev(), loop_wet()
    made = {"saw_idle.wav": (idle, 0), "saw_wet.wav": (wet, 0)}
    r, at = rev(rv)
    made["saw_rev.wav"] = (r, at)
    made["saw_load.wav"] = bend(loop_load(), 0.15, ((0, 146), (0.15, 116)), ((0, 1.0), (0.15, 1.2)), 1.0)
    made["saw_back.wav"] = bend(rv, 0.15, ((0, 122), (0.15, 147.5)), ((0, 1.1), (0.15, 1.0)), 1.12)
    made["saw_start.wav"] = (start(idle), None)
    made["saw_down.wav"] = (down(idle), None)
    made["saw_flesh.wav"] = (flesh(), None)
    made["saw_metal.wav"] = (grind([(1730, 22, 1), (2640, 26, 1), (3380, 30, 0.9), (4710, 45, 0.8), (6350, 70, 0.6), (8100, 90, 0.4)], (2500, 9000), 90, 1.6, -13.0), None)
    made["saw_stone.wav"] = (grind([(480, 160, 1), (930, 260, 0.9), (1650, 420, 0.8), (3000, 900, 0.5)], (900, 5200), 170, 0.9, -13.0), None)
    made["saw_wood.wav"] = (grind([(210, 70, 1), (430, 120, 1), (880, 240, 0.8), (1700, 500, 0.45)], (500, 3600), 210, 0.8, -13.0), None)
    x = made["saw_wood.wav"][0]                                           # wood swallows the high tones
    made["saw_wood.wav"] = (level(np.fft.irfft(np.fft.rfft(x) / (1 + (np.fft.rfftfreq(len(x), 1 / SR) / 1900) ** 2), len(x)), -12.5), None)
    made["saw_pickup.wav"] = (pickup(), None)
    for name, (x, loop_at) in made.items():
        write(name, x, loop_at)
    check(made)


def check(made):
    print("%-16s %6s %6s %7s %7s %8s %9s %9s" % ("file", "sec", "loop", "peak dB", "rms dB", "centre", "seam", "usual step"))
    for name, (x, at) in made.items():
        s = np.abs(np.fft.rfft(x)) ** 2
        f = np.fft.rfftfreq(len(x), 1 / SR)
        seam = abs(x[at] - x[-1]) if at is not None else 0
        print("%-16s %6.2f %6s %7.1f %7.1f %8.0f %9.4f %9.4f" % (name, len(x) / SR, "-" if at is None else "%.2f" % (at / SR), 20 * np.log10(np.abs(x).max()),
              20 * np.log10(rms(x)), (s * f).sum() / s.sum(), seam, np.percentile(np.abs(np.diff(x)), 95)))
        assert np.abs(x).max() < 0.99 and (at is None or seam < 3 * np.percentile(np.abs(np.diff(x)), 99))
    if "--check" in sys.argv:
        from PIL import Image
        rows = []
        for name, (x, at) in made.items():
            w, h = 1024, 256
            hop = max(1, (len(x) - w) // 700)
            fr = np.stack([x[i:i + w] * np.hanning(w) for i in range(0, len(x) - w, hop)][:700])
            db = 20 * np.log10(np.abs(np.fft.rfft(fr))[:, 1:h + 1] + 1e-6).T[::-1]
            pic = np.zeros((h, 700)); pic[:, :db.shape[1]] = np.clip((db + 50) / 80, 0, 1)
            rows.append(np.pad((pic * 255).astype(np.uint8), 2, constant_values=90))
        Image.fromarray(np.vstack([np.hstack(rows[i:i + 3]) for i in range(0, 12, 3)])).save(sys.argv[sys.argv.index("--check") + 1] + "/spectra.png")


if __name__ == "__main__":
    main()
