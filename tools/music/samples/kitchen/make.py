#!/usr/bin/env python3
"""Cuts the sounds of the kitchen and the forge out of field recordings.

    python3 make.py ORIGINALS [OUT] [NAME...]

ORIGINALS is a folder with the clips of the table below as ID.wav. They are part of FSD50K and public domain; SOURCES.tsv names
their titles and makers. One of them is https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main/clips/dev/ID.wav, or
clips/eval/ID.wav. Needs numpy and scipy. Writes 48 kHz, 16 bit, one channel, with the peak at -1 dB.
"""
import pathlib
import sys

import numpy as np
from scipy import signal
from scipy.io import wavfile

RATE = 48_000

# Name: clip, start and length in seconds, what is cut away below so many Hz, and by how many dB the peaks are pushed against a soft
# ceiling, so that the body behind a sharp attack comes nearer. A start is only near the attack: the script finds it, except where
# `swell` says that there is none. `fade` is the share of the length that dies away, `clean` by how many dB hiss is lowered.
CUTS = {
    # Pans and lids that ring at a pitch: A3, A3 with a gong in it, F#4 and G5.
    "lid": dict(clip=33923, at=0.015, long=2.0, low=120, push=0, fade=0.7, clean=9),
    "lid_b": dict(clip=33925, at=0.015, long=1.4, low=120, push=2, fade=0.7, clean=9),
    "pan": dict(clip=202010, at=0.295, long=1.4, low=150, push=2, fade=0.7, clean=9),
    "pot": dict(clip=97556, at=0.0, long=1.3, low=150, push=3, fade=0.7),
    # Dull pans.
    "dull_a": dict(clip=164573, at=0.19, long=0.28, low=70, push=2, fade=0.6),
    "dull_b": dict(clip=164581, at=0.11, long=0.25, low=70, push=2, fade=0.6),
    # The hammer on the steel, from soft to hard.
    "steel_soft": dict(clip=386122, at=0.0, long=1.0, low=90, push=3, fade=0.7),
    "steel_mid": dict(clip=386102, at=0.0, long=1.0, low=150, push=4, fade=0.7),
    "steel_hard": dict(clip=386105, at=0.0, long=1.0, low=150, push=4, fade=0.7),
    # Heavy machines.
    "press": dict(clip=388552, at=0.2, long=1.0, low=30, push=3, fade=0.7, clean=9),
    "stomp": dict(clip=388556, at=0.0, long=1.0, low=30, push=2, fade=0.7, clean=9),
    # A chain that drops, one that runs over a wheel, and a ratchet: five strokes each in the last two.
    "chain": dict(clip=386213, at=0.053, long=0.4, low=150, push=4, fade=0.5),
    "links": dict(clip=386173, at=0.035, long=0.62, low=150, push=4, fade=0.3, clean=9),
    "ratchet": dict(clip=386209, at=0.0, long=0.5, low=250, push=4, fade=0.2),
    # Blades: drawn, whetted, on a board.
    "knife": dict(clip=394338, at=0.3, long=1.0, low=250, push=2, fade=0.6, swell=0.02),
    "whet": dict(clip=351366, at=0.42, long=0.5, low=250, push=2, fade=0.5, swell=0.004),
    "chop_a": dict(clip=269484, at=4.701, long=0.2, low=60, push=2, fade=0.6),
    "chop_b": dict(clip=269484, at=3.279, long=0.2, low=60, push=2, fade=0.6),
    # Two forks, and a handful.
    "fork_a": dict(clip=406437, at=0.10, long=0.35, low=300, push=3, fade=0.6),
    "fork_b": dict(clip=406443, at=0.046, long=0.35, low=300, push=3, fade=0.6),
    "cutlery": dict(clip=322394, at=0.24, long=0.9, low=250, push=3, fade=0.4, clean=6),
    # The door of the oven, a timer that says tick and tock, the bell of the pass, an alarm.
    "door": dict(clip=426389, at=0.955, long=0.52, low=45, push=4, fade=0.6, clean=9),
    "tick": dict(clip=396427, at=0.050, long=0.32, low=300, push=2, fade=0.2),
    "bell": dict(clip=221515, at=0.27, long=1.4, low=700, push=2, fade=0.7),
    "alarm": dict(clip=132340, at=3.55, long=1.0, low=300, push=2, fade=0.05, swell=0.004),
    # Fire: a match, the igniter of a stove, a burner that catches and burns on.
    "strike": dict(clip=423811, at=0.0, long=0.88, low=80, push=3, fade=0.4),
    "spark": dict(clip=390159, at=2.90, long=0.09, low=300, push=2, fade=0.6),
    "burner": dict(clip=386165, at=0.0, long=1.6, low=35, push=2, fade=0.1),
    # Water: a hot pan under the tap, drops that dance in it, a pot that boils, a valve, a kettle.
    "sear": dict(clip=181490, at=0.0, long=1.3, low=300, push=3, fade=0.7),
    "sizzle": dict(clip=405753, at=0.84, long=1.5, low=300, push=3, fade=0.3),
    "boil": dict(clip=378687, at=4.0, long=2.4, low=90, push=2, fade=0.02, swell=0.01),
    "steam": dict(clip=405407, at=0.10, long=0.9, low=150, push=2, fade=0.6),
    "whistle": dict(clip=218843, at=4.68, long=0.95, low=600, push=0, fade=0.05, swell=0.02, clean=6),
}


def quieter(x, by):
    """Lowers steady hiss by at most `by` dB. Slowly and with soft edges, so that it does not start to twitter."""
    size, hop = 2048, 512
    f, _, z = signal.stft(x, RATE, nperseg=size, noverlap=size - hop)
    level = np.abs(z)
    # The hiss is what is there in the quietest tenth of the recording.
    loud = level.sum(axis=0)
    hiss = level[:, loud <= np.quantile(loud, 0.1)].mean(axis=1, keepdims=True)
    over = signal.convolve(level, np.ones((5, 3)) / 15, "same") / (2.5 * hiss + 1e-9)
    gain = np.clip(over**2 - 0.5, 10 ** (-by / 20), 1.0)
    gain = signal.convolve(np.pad(gain, ((2, 2), (1, 1)), "edge"), np.ones((5, 3)) / 15, "valid")
    return signal.istft(z * gain, RATE, nperseg=size, noverlap=size - hop)[1][: len(x)]


def cut(folder, clip, at, long, low, push, fade, clean=0, swell=0):
    rate, x = wavfile.read(folder / f"{clip}.wav")
    x = x.astype(np.float64) / 32768.0
    x = x if x.ndim == 1 else x.mean(axis=1)
    step = np.gcd(RATE, rate)
    x = signal.resample_poly(x, RATE // step, rate // step)
    x = signal.sosfilt(signal.butter(3, low, "highpass", fs=RATE, output="sos"), x - x.mean())
    if clean:
        x = quieter(x, clean)
    first = int(at * RATE)
    if not swell:
        # The attack is where the sound first comes within 24 dB of its peak. A drum sample starts 0.6 ms before that.
        near = np.abs(x[first : first + int(0.12 * RATE)])
        first = max(0, first + int(np.argmax(near > near.max() * 0.063)) - int(0.0006 * RATE))
    x = x[first : first + int(long * RATE)].copy()
    n = len(x)
    begin = max(8, int(swell * RATE))
    x[:begin] *= 0.5 - 0.5 * np.cos(np.pi * np.arange(begin) / begin)
    end = int(fade * n)
    x[n - end :] *= (0.5 + 0.5 * np.cos(np.pi * (np.arange(end) + 1) / end)) ** 2
    x /= np.abs(x).max()
    if push:
        hot = x * 10 ** (push / 20)
        x = np.where(np.abs(hot) < 0.6, hot, np.sign(hot) * (0.6 + 0.4 * np.tanh((np.abs(hot) - 0.6) / 0.4)))
        x /= np.abs(x).max()
    return np.round(x * 10 ** (-1 / 20) * 32767).astype(np.int16)


def main():
    folder = pathlib.Path(sys.argv[1])
    out = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else pathlib.Path(__file__).parent
    for name in sys.argv[3:] or CUTS:
        wavfile.write(out / f"{name}.wav", RATE, cut(folder, **CUTS[name]))


if __name__ == "__main__":
    main()
