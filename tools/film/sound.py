"""The sound of the trailer: what the game plays in each shot, one track of music under it, and the last polish.

Every shot is played once more without drawing (build/film --dry --wav), so its sound is exactly the sound of its pictures. The music
is cut only just before a beat. At the end the whole is brought to -14 LUFS with true peaks under -1 dB, measured on the decoded AAC
file, because that is what people hear.
"""
import os, pathlib, re, subprocess
import numpy as np
from scipy.io import wavfile
from scipy.ndimage import maximum_filter1d, minimum_filter1d, uniform_filter1d
from scipy.signal import butter, resample_poly, sosfilt, sosfiltfilt

RATE = 48000


def db(x):
    return 10.0 ** (np.asarray(x, dtype=np.float64) / 20)


def load(path, rate=RATE):
    r = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-ac", "2", "-ar", str(rate), "-f", "f32le", "-"], capture_output=True)
    if r.returncode != 0:
        raise SystemExit(f"{path}: {r.stderr.decode()[-500:]}")
    return np.frombuffer(r.stdout, np.float32).reshape(-1, 2).astype(np.float64)


def game_file(root, name):
    """A loose file of the game data: in QOOKED_DATA, in the folder data, or in the whole LibreQuake beside it."""
    data = root / "data"
    for d in [pathlib.Path(os.environ.get("QOOKED_DATA", data)), data]:
        for f in (d / name, d / "id1" / name):
            if f.exists():
                return f
    for f in sorted(data.resolve().parent.glob(f"*/id1/{name}")):
        return f
    raise SystemExit(f"{name} is missing: put LibreQuake's {name} into {data}, or name the folder that holds id1 in QOOKED_DATA")


def ramp(n, a, b):
    """Opens over `a` samples and closes over the last `b`."""
    g = np.ones(n)
    a, b = min(a, n), min(b, n)
    if a > 0:
        g[:a] *= np.sin(np.linspace(0, np.pi / 2, a)) ** 2
    if b > 0:
        g[n - b:] *= np.cos(np.linspace(0, np.pi / 2, b)) ** 2
    return g[:, None]


def scene(film, s):
    """The sound of one shot with its tail, from its first picture in the film."""
    from make import run
    d = s.d.get("sound", {})
    tail = round(d.get("tail", 0.5) * film.fps)
    before = round(d["before"] * film.fps) if "before" in d else s.lead
    folder = film.work / "sound"
    folder.mkdir(exist_ok=True)
    f = folder / f"{s.name}-{s.key()}-{s.n}-{tail}-{before}.wav"
    if not f.exists():
        a = s.d["from"] - before
        cmd = s.files(film.work / "scripts") + film.settings()
        run(cmd + ["--fps", film.fps, "--size", "1280x720", "--from", a, "--to", a + before + s.n + tail, "--quiet", "--no-ui", "--dry", "--wav", f])
    x = load(f)
    cut = d.get("out", max(tail / film.fps, 0.02))
    return x * ramp(len(x), round(d.get("in", max(s.lead / film.fps, 0.01)) * RATE), round(cut * RATE)) * db(d.get("gain", 0)), before


def music(film):
    """The pieces of the track one after the other, each with a short crossfade that ends before the attack of its first beat."""
    m = film.d["music"]
    x = load(game_file(film.root, m["file"]))
    out = np.zeros((film.n * RATE // film.fps + RATE * 4, 2))
    over = round(0.010 * RATE)
    at = 0
    for i, (a, b) in enumerate(m["pieces"]):
        lead = over if i else 0
        p = x[round(a * RATE) - lead:round(b * RATE)].copy()
        if i:
            p[:over] *= np.sin(np.linspace(0, np.pi / 2, over))[:, None]
            out[at - over:at] *= np.cos(np.linspace(0, np.pi / 2, over))[:, None]
        p = p[:len(out) - (at - lead)]
        out[at - lead:at - lead + len(p)] += p
        at += round((b - a) * RATE)
    g = np.zeros(len(out)) + m.get("gain", 0)
    t = np.arange(len(out)) / RATE
    for d in m.get("levels", []):
        # from, to, dB, seconds to get there and back
        a, b, level, way = d
        g += level * np.clip(np.minimum((t - a) / way, (b - t) / way) + 0.5, 0, 1)
    return out * db(g)[:, None]


def limit(x, ceiling):
    """A limiter that looks ahead and knows the peaks between the samples."""
    over = np.abs(resample_poly(x, 4, 1, axis=0)).max(axis=1)
    over = over[:len(x) * 4].reshape(-1, 4).max(axis=1)
    step = 32
    pad = (-len(over)) % step
    peak = np.pad(over, (0, pad)).reshape(-1, step).max(axis=1)
    need = np.minimum(1.0, ceiling / np.maximum(peak, 1e-9))
    # Down at once, back within about 120 ms.
    back = 1 - np.exp(-step / (0.12 * RATE))
    g, now = np.empty_like(need), 1.0
    for i, n in enumerate(need):
        now = min(n, now + (1 - now) * back)
        g[i] = now
    ahead = 7                                      # blocks: 4.7 ms
    g = uniform_filter1d(minimum_filter1d(g, 2 * ahead + 1), ahead)
    fine = np.interp(np.arange(len(x)), np.arange(len(g)) * step + step / 2, g)
    return x * fine[:, None], float(20 * np.log10(g.min()))


def measure(path):
    e = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", str(path), "-af", "ebur128=peak=true", "-f", "null", "-"], capture_output=True, text=True).stderr
    e = e[e.rindex("Summary:"):]
    return {k: float(re.search(p + r"\s*(-?[\d.]+|-inf|nan)", e).group(1)) for k, p in (("lufs", "I:"), ("range", "LRA:"), ("peak", "Peak:"))}


def make(film, wav):
    n = film.n * RATE // film.fps
    game = np.zeros((n + RATE * 8, 2))
    for s in film.shots:
        x, before = scene(film, s)
        at = (s.first - before) * RATE // film.fps
        cut = max(0, -at)
        x, at = x[cut:], at + cut
        x = x[:len(game) - at]
        game[at:at + len(x)] += x
    game = game[:n]
    for e in film.d.get("extras", []):
        # A single sound of the game, for a hit in the picture that has none.
        x = load(film.root / e["file"]) * db(e.get("gain", 0))
        at = round(e["at"] * RATE)
        x = x[:n - at]
        game[at:at + len(x)] += x
    tune = music(film)[:n]
    # When the game is loud the music steps back a little by itself.
    env = uniform_filter1d(maximum_filter1d(np.abs(game).max(axis=1), RATE // 20), RATE // 8)
    much = film.d["music"].get("step_back", 5)
    tune *= db(-much * np.clip(env / 0.35, 0, 1))[:, None]
    mix = game * db(film.d.get("game_gain", 0)) + tune
    mix = sosfiltfilt(butter(2, 28, "highpass", fs=RATE, output="sos"), mix, axis=0)
    t = np.arange(n) / RATE
    for d in film.d["letters"]:
        if d["kind"] == "fade" and d.get("way") == "out" and d["to"] >= n / RATE - 0.1:
            mix *= np.clip((d["to"] - t) / (d["to"] - d["from"]), 0, 1)[:, None] ** 1.5
    m4a = wav.with_suffix(".m4a")
    gain, ceiling = 0.0, -1.7
    for turn in range(9):
        y, down = limit(mix * db(gain), db(ceiling))
        wavfile.write(wav, RATE, y.astype(np.float32))
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-c:a", "aac", "-b:a", "256k", str(m4a)], check=True)
        got = measure(m4a)
        if abs(got["lufs"] + 14) < 0.25 and got["peak"] < -1.0:
            break
        gain += -14 - got["lufs"]
        if got["peak"] >= -1.0:
            ceiling -= got["peak"] + 1.1
    wavfile.write(wav.with_name("game.wav"), RATE, game.astype(np.float32))
    wavfile.write(wav.with_name("music.wav"), RATE, tune.astype(np.float32))
    loud = lambda x: 10 * np.log10(np.mean(x ** 2) + 1e-12)
    rows = [f"  {s.name:12} game {loud(game[s.first * RATE // film.fps:(s.first + s.n) * RATE // film.fps]):6.1f} dB   "
            f"music {loud(tune[s.first * RATE // film.fps:(s.first + s.n) * RATE // film.fps]):6.1f} dB" for s in film.shots]
    return (f"sound: {got['lufs']:.1f} LUFS, true peak {got['peak']:.1f} dB, range {got['range']:.1f} LU (decoded AAC); gain {gain:+.1f} dB, "
            f"the limiter takes off {-down:.1f} dB at most\n" + "\n".join(rows))
