"""The sound of the ULTRAQOOKED trailer: music, what the game plays in every shot, and blows for letters and cuts, brought to one loudness.

The game plays every filmed shot once more without drawing (build/film --dry --wav), so its sound fits its pictures exactly. While the game or a
blow is loud, the music makes room: a little in the lows and highs, more in the middle, where the saw, the hops and the blasts live. The wind ducks
under every kick, shots get more attack, and the last tenths of a second before the slow motion run down like a tape. The finished film has -13 LUFS
and true peaks under -1 dB, measured on the decoded AAC file.
"""
import concurrent.futures, os, subprocess, threading
import numpy as np
from scipy.io import wavfile
from scipy.ndimage import maximum_filter1d, median_filter, uniform_filter1d
from scipy.signal import butter, fftconvolve, sosfiltfilt
from make import run
from sound import RATE, db, limit, load, measure, ramp

LOUD, PEAK = -13.0, -1.0


def level(x):
    return float(10 * np.log10(np.mean(np.square(x)) + 1e-12))


def band(x, lo, hi):
    return sosfiltfilt(butter(4, [lo, hi], "bandpass", fs=RATE, output="sos"), x, axis=0)


def follow(x, up, down):
    """The loudness of x in steps of a thousandth of a second: it rises within `up` seconds and falls within `down`."""
    step = RATE // 1000
    k = len(x) // step
    e = np.abs(x[:k * step]).reshape(k, -1).max(axis=1)
    a, b = np.exp(-0.001 / up), np.exp(-0.001 / down)
    out, now = np.empty(k), 0.0
    for i, v in enumerate(e):
        c = a if v > now else b
        now = c * now + (1 - c) * v
        out[i] = now
    return out


def fine(g, n):
    """A curve in steps of a thousandth of a second, for every sample."""
    return np.interp(np.arange(n) * 1000 / RATE, np.arange(len(g)) + 0.5, g)


def snap(x, much):
    """More attack: where a sound rises quickly it gets up to `much` dB more, for some hundredths of a second. Shots and blows crack, loops stay as they are."""
    mid = band(x, 500, 6000)
    fast, slow = follow(mid, 0.0005, 0.02), follow(mid, 0.03, 0.12)
    rise = 20 * np.log10((fast + 1e-4) / (slow + 1e-4))
    more = much * np.clip((rise - 2) / 8, 0, 1) * np.clip((20 * np.log10(fast + 1e-6) + 45) / 15, 0, 1)
    return x * db(fine(more, len(x)))[:, None]


def room(x, seconds, much=-8.0):
    """A dark hall around a blow, with a tail of so many seconds."""
    n = round(seconds * RATE)
    t = np.arange(n) / RATE
    tail = np.random.default_rng(7).normal(size=(n, 2)) * np.exp(-6.9 * t / seconds)[:, None] * np.minimum(t / 0.02, 1)[:, None]
    tail = sosfiltfilt(butter(2, [110, 2600], "bandpass", fs=RATE, output="sos"), tail, axis=0)
    wet = np.stack([fftconvolve(x[:, c], tail[:, c]) for c in (0, 1)], axis=1)
    wet *= np.sqrt(np.sum(x ** 2) / max(np.sum(wet ** 2), 1e-12)) * db(much)
    wet[:len(x)] += x
    return wet


def tone(d):
    """The low blow under a drop: a sine that falls from one pitch to another, a little rough, so that small loudspeakers know of it too."""
    t = np.arange(round(d.get("long", 1.2) * RATE)) / RATE
    f = d["to"] + (d["from"] - d["to"]) * np.exp(-t / (t[-1] * d.get("fall", 0.25)))
    x = np.sin(2 * np.pi * np.cumsum(f) / RATE)
    x = np.tanh(x * d.get("rough", 1.4)) / np.tanh(d.get("rough", 1.4)) * np.minimum(t / 0.004, 1) * np.exp(-3.5 * t / t[-1])
    x *= np.minimum((t[-1] - t) / 0.03, 1)
    return np.stack([x, x], axis=1) * 0.5


def pitched(x, p):
    """The same sound faster and higher, or slower and deeper."""
    at = np.arange(int((len(x) - 1) / p)) * p
    i = at.astype(int)
    f = (at - i)[:, None]
    return x[i] * (1 - f) + x[i + 1] * f


def slower(x, size, speed):
    """Short pieces of x of `size` seconds, each read `speed(middle)` times as fast: another pitch, and the same length."""
    size = round(size * RATE)
    hop, w = size // 4, np.hanning(size)[:, None]
    pad = np.pad(x, ((size, size), (0, 0)))
    out, i = np.zeros_like(pad), np.arange(size)
    for a in range(0, len(pad) - size, hop):
        at = a + size / 2 + (i - size / 2) * speed(a - size // 2)
        j = at.astype(int)
        f = (at - j)[:, None]
        out[a:a + size] += (pad[j] * (1 - f) + pad[np.minimum(j + 1, len(pad) - 1)] * f) * w / 2
    return out[size:size + len(x)]


def body(x, much):
    """An engine gets a body: what it does, once more an octave deeper, between 45 and 170 Hz, `much` dB louder than what lies there already."""
    low = band(slower(x, 0.09, lambda _: 0.5), 45, 170)
    loud = lambda y: np.sqrt(np.mean(np.square(y)) + 1e-12)
    low = np.tanh(low / (2.5 * loud(low)))                 # rough, so that small loudspeakers know of it too
    return x + low * (loud(band(x, 45, 170)) / loud(low) * db(much))


def shaped(x, parts):
    """dB more or less in parts of the hearing: [[800, 1800, -3]]."""
    return x + sum(sosfiltfilt(butter(2, [lo, hi], "bandpass", fs=RATE, output="sos"), x, axis=0) * (db(much) - 1) for lo, hi, much in parts)


def runs_down(x, film, d):
    """The last moment before a place slows down and stops, as when somebody holds the reel of a tape."""
    b = film.at(d["at"]) * RATE // film.fps
    n = round(d.get("long", 0.3) * RATE)
    u = np.arange(n) / n
    at = (b - n) + n * (u - u ** 3 / 3 * 0.95 - u ** 2 * 0.05)
    i = at.astype(int)
    f = (at - i)[:, None]
    x[b - n:b] = (x[i] * (1 - f) + x[i + 1] * f) * (1 - u ** 4 * 0.8)[:, None]


def starve(x, film, d):
    """A build-up that loses its lows and its width little by little, so that the drop after it brings both back at once."""
    a, b = (film.at(d[k]) * RATE // film.fps for k in ("from", "to"))
    u = np.linspace(0, 1, b - a)[:, None]
    u = u * u * (3 - 2 * u)
    before = min(a, RATE)                                  # what comes after the place must not be heard in it
    low = sosfiltfilt(butter(4, d.get("hz", 200), fs=RATE, output="sos"), x[a - before:b], axis=0)[before:]
    x[a:b] -= low * u
    middle = x[a:b].mean(axis=1, keepdims=True)
    x[a:b] = middle + (x[a:b] - middle) * (1 - d.get("narrow", 0.5) * u)


def clicks(film, n):
    """Until there is music: a click on every beat, a deeper one on the 1, and a low note under the bars of the drops."""
    out = np.zeros((n, 2))
    t = np.arange(round(0.09 * RATE)) / RATE
    for i in range(int(film.n / film.beat)):
        a = round(i * film.beat * RATE / film.fps)
        f, much = (1000, 0.42) if i % 4 == 0 else (1700, 0.2)
        c = np.sin(2 * np.pi * f * t) * np.exp(-t / 0.012) * much
        if i % 4 == 0:
            c = c + np.sin(2 * np.pi * (52 * t + 3.2 * (1 - np.exp(-t / 0.02)))) * np.exp(-t / 0.04) * 0.5
        out[a:a + len(c)] += c[:n - a, None]
    return out


def music(film, n):
    m = film.d.get("music", {})
    f = film.media(m.get("file", "music.wav"))
    if not f:
        return clicks(film, n), "clicks, there is no music yet"
    x = load(f) * db(m.get("gain", 0))
    skip = round(m.get("skip", 0) * RATE)
    x = x[skip:skip + n]
    x = np.pad(x, ((0, n - len(x)), (0, 0)))
    t = np.arange(n) / RATE
    g = np.zeros(n)
    for a, b, much, way, *part in m.get("levels", []):    # from, to, dB, seconds to get there and back, and between which two frequencies only
        a, b = film.at(a) / film.fps, film.at(b) / film.fps
        here = much * np.clip(np.minimum((t - a) / way, (b - t) / way) + 0.5, 0, 1)
        if part:
            x = x + sosfiltfilt(butter(2, part[0], "bandpass", fs=RATE, output="sos"), x, axis=0) * (db(here) - 1)[:, None]
        else:
            g += here
    return x * db(g)[:, None], f.name


def deeper(x, time, fps):
    """In slow motion everything sounds deeper. The game plays its sounds at their own pitch, so short pieces of it are read more slowly."""
    return slower(x, 0.07, lambda k: time[min(len(time) - 1, max(0, k * fps // RATE))] ** 0.6)


def plays(film, s, tail, more=()):
    """What the game plays in one shot, with a few settings more."""
    folder = film.work.parent / "sound"                    # the same for every size of the picture
    folder.mkdir(exist_ok=True)
    f = folder / ("-".join([s.name, s.key(), str(s.n), str(tail), *more, *film.o.set]).replace(" ", "_").replace("/", "_") + ".wav")
    if not f.exists():
        half = f.with_suffix(f".{threading.get_ident()}.wav")
        run(s.files(film.work / "scripts") + film.settings() + [x for m in more for x in ("--set", m)] + [
            "--fps", film.fps, "--size", "1280x720", "--from", s.start, "--to", s.start + s.n + tail, "--quiet", "--no-ui", "--dry", "--wav", half])
        half.rename(f)
    return load(f)


def wishes(film, s):
    """How one shot is mixed: `sound` in the shot, and over it what `mix` says for its name."""
    return {**s.d.get("sound", {}), **film.d.get("mix", {}).get(s.name, {})}


def scene(film, s):
    """The sound of one filmed shot with its tail, in two parts: fights, doors, monsters, and what the mode adds: wind, hops, walls that go by."""
    d = wishes(film, s)
    tail, rush = round(d.get("tail", 0.25) * film.fps), None
    if s.clip:
        f = film.media(s.clip.get("wav", "-"))
        x = load(f)[round(s.clip.get("from", 0) * RATE):][:(s.n + tail) * RATE // film.fps] if f else None
    elif s.real and (film.root / "build/film").exists() and not d.get("off"):
        x = plays(film, s, tail)
        if "ultraqooked 1" in map(str, s.files(film.work / "scripts") + film.settings()):
            # The same scene once more without the sound of speed. What is missing then is the sound of speed.
            rest = plays(film, s, tail, ["ultra_rush 0"])
            n = min(len(x), len(rest))
            x, rush = rest[:n], x[:n] - rest[:n]
    else:
        return None, None
    if x is None or not len(x):
        return None, None

    def treat(x):
        if s.time() and d.get("deeper", True):
            x = deeper(x, s.time(), film.fps)
        if d.get("lows"):                                 # dB more or less under 150 Hz
            low = sosfiltfilt(butter(2, 150, fs=RATE, output="sos"), x, axis=0)
            x = x + low * (db(d["lows"]) - 1)
        x = x * ramp(len(x), round(d.get("in", 0.004) * RATE), round(d.get("out", max(tail / film.fps, 0.02)) * RATE)) * db(d.get("gain", 0))
        for e in film.d.get("look", []):                  # a black beat is silent too
            k = film.at(e["at"]) - s.first if e["do"] == "dark" and e.get("much", 1) > 0.9 else -1
            if 0 <= k < s.n:
                i, n = k * RATE // film.fps, e.get("way", 4) * RATE // film.fps
                x[i:i + n] *= np.linspace(1, 0, n)[:len(x[i:i + n]), None]
                x[i + n:] = 0
        return x

    return treat(x), None if rush is None else treat(rush)


def blows(film):
    """(sample, sound, what it is for) for everything that is not played by the game: `sounds` in the cut list, and `blows` for kinds of letters and cuts."""
    out, cache, missing = [], {}, set()

    def add(k, d, why):
        if "file" in d:
            f = film.media(d["file"])
            if not f:
                missing.add(d["file"])
                return
            if f not in cache:
                cache[f] = load(f)
            x = cache[f][round(d.get("skip", 0) * RATE):]
        else:
            x = tone(d)
        if "pitch" in d:
            x = pitched(x, d["pitch"])
        if "long" in d and "file" in d:
            x = x[:round(d["long"] * RATE)]
        x = x * ramp(len(x), round(d.get("in", 0) * RATE), round(d.get("out", 0.02) * RATE)) * db(d.get("gain", 0))
        if d.get("over"):
            x = sosfiltfilt(butter(2, d["over"], "highpass", fs=RATE, output="sos"), x, axis=0)
        if "body" in d:
            x = body(x, d["body"])
        if "shape" in d:
            x = shaped(x, d["shape"])
        way = d.get("on", "start")
        env = uniform_filter1d(np.abs(x).max(axis=1), 96)
        at = 0 if way == "start" else len(x) if way == "end" else int(env.argmax())
        if d.get("space"):
            x = room(x, d["space"])
        out.append((round(k * RATE / film.fps) - at + round(d.get("later", 0) * RATE), x, why))

    many = lambda v: v if isinstance(v, list) else [v]
    kinds = film.d.get("blows", {})
    for i in film.d.get("letters", []):
        for d in many(i["blow"] if "blow" in i else kinds.get(i["kind"], [])):
            add(film.at(i["at"]), d, i.get("text", i["kind"]))
    for s in film.shots[1:]:
        for d in many(s.d["blow"] if "blow" in s.d else kinds.get(s.d.get("cut", "hard"), [])):
            add(s.first, d, "cut to " + s.name)
    for d in film.d.get("sounds", []):
        for a in many(d["at"]):
            add(film.at(a), d, d.get("file", "a low blow"))
    return out, missing


def place(track, x, at):
    if at < 0:
        x, at = x[-at:], 0
    x = x[:max(0, len(track) - at)]
    track[at:at + len(x)] += x


def loudest(x, y):
    """How loud x and y are together where x is loudest: the mean of the loudest fifth of all tenths of a second, in dB."""
    block = RATE // 10
    k = max(1, min(len(x), len(y)) // block)
    a = np.array([level(x[i * block:(i + 1) * block]) for i in range(k)])
    b = np.array([level(y[i * block:(i + 1) * block]) for i in range(k)])
    top = np.argsort(a)[-max(1, k // 5):]
    return float(a[top].mean()), float(b[top].mean())


def balance(over, x, tune, up=6.0):
    """The gain for the game in one shot: its loud moments shall stand `over` dB above the music, between 400 and 6000 Hz, before the music steps back."""
    if over is None:
        return 0.0
    mine, theirs = loudest(band(x, 400, 6000), tune)
    off = max(theirs + over, -26.0) - mine              # where the music is nearly silent, the game is not made silent too
    most = np.clip(mine + 40, 0, up)                    # a torch or a sea of lava is not made as loud as a rocket
    return float(np.clip(off if off > 0 else min(0.0, off + 4), -8, most))


def hops(x, lows, between, air=0.0):
    """The sound of speed for a film with music: without the rumble, where the bass is, with less hiss, where the hats are, and with less wind between two hops."""
    low = sosfiltfilt(butter(2, 200, fs=RATE, output="sos"), x, axis=0)
    top = sosfiltfilt(butter(1, 5000, "highpass", fs=RATE, output="sos"), x, axis=0)
    x = x + low * (db(lows) - 1) + top * (db(air) - 1)
    step = RATE // 100
    env = np.sqrt(np.maximum(uniform_filter1d(np.square(band(x, 400, 6000)).mean(axis=1), 2 * step), 0))[::step]
    now = 20 * np.log10(env + 1e-5)
    calm = median_filter(now, 121, mode="nearest")                      # the wind: what is there most of the time around
    much = uniform_filter1d(np.clip((7 - (maximum_filter1d(now, 7) - calm)) / 5, 0, 1), 5)
    return x * db(between * np.interp(np.arange(len(x)) / step, np.arange(len(much)), much))[:, None]


def words(film, says, v):
    """What single words get besides: `up` dB louder, `clear` dB more where the consonants are, nothing under `thin` Hz, dB in parts of the hearing with
    `shape`, and a dark hall of `space` seconds that lies `under` the word."""
    out = np.zeros_like(v)
    for d in says.get("words", []):
        a, b, way = film.at(d["from"]) * RATE // film.fps, film.at(d["to"]) * RATE // film.fps, RATE // 40
        dry = v[a:b] * db(says.get("up", 0)) * ramp(b - a, way, way)
        x = dry - sosfiltfilt(butter(2, d["thin"], fs=RATE, output="sos"), dry, axis=0) if d.get("thin") else dry
        x = x * db(d.get("up", 0)) + band(x, 1800, 5000) * (db(d.get("clear", 0)) - 1)
        if "shape" in d:
            x = shaped(x, d["shape"])
        if d.get("space"):
            x = room(x, d["space"], d.get("under", -12))
        place(out, x[:b - a] - dry, a)
        place(out, x[b - a:], b)
    return out


def make(film, wav):
    n = film.n * RATE // film.fps
    tune, name = music(film, n)
    game, rush, extra = np.zeros((n, 2)), np.zeros((n, 2)), np.zeros((n, 2))
    silent, gains = [], {}
    with concurrent.futures.ThreadPoolExecutor(max(1, len(os.sched_getaffinity(0)) // 2)) as pool:
        scenes = list(pool.map(lambda s: scene(film, s), film.shots))
    against = band(tune, 400, 6000)
    # The sound of speed has the same loudness in every shot, so that the wind does not jump at a cut: the hops are set against the music, not each shot.
    fast = film.d.get("wind_and_hops", {})
    scenes = [(x, r if r is None else hops(r, fast.get("lows", -12), fast.get("between", -6), fast.get("air", 0))) for x, r in scenes]
    speed = [band(r, 400, 6000) for _, r in scenes if r is not None and len(r)]
    hop = loudest(np.concatenate(speed), np.concatenate(speed))[0] if speed else 0.0
    for s, (x, r) in zip(film.shots, scenes):
        if x is None:
            silent.append(s.name)
            continue
        a, n_, d = s.first * RATE // film.fps, s.n * RATE // film.fps, wishes(film, s)
        x = snap(x, d.get("snap", film.d.get("snap", 0)))
        g = [balance(d.get("over", film.d.get("game_over_music", 0)), x[:n_], against[a:], film.d.get("game_up", 6)), None]
        place(game, x * db(g[0]), a)
        if r is not None:
            over, here = d.get("rush", fast.get("over", -2)), against[a:a + n_]
            g[1] = 0.0 if over is None or hop < -60 else float(np.clip(max(loudest(here, here)[0] + over, -26.0) - hop, -8, 12))
            place(rush, r * db(g[1]), a)
        gains[s.name] = g
    extras, missing = blows(film)
    for at, x, _ in extras:
        place(extra, x, at)
    game *= db(film.d.get("game_gain", 0))
    rush *= db(film.d.get("game_gain", 0))
    extra *= db(film.d.get("blow_gain", 0))
    rush = rush + rush[:, ::-1] * fast.get("other_ear", 0)
    # The wind and the hops breathe with the music: every kick pushes them down.
    if fast.get("pump"):
        kick = 20 * np.log10(follow(band(tune, 35, 110), 0.002, 0.09) + 1e-6)
        rush *= db(-fast["pump"] * fine(np.clip((kick - kick.max() + 16) / 10, 0, 1), n))[:, None]
    # Room for the voice in the music, if its track lies beside it: the words are heard, and the game goes on behind them.
    says = film.d.get("voice", {})
    f = film.media(says.get("file", "voice.wav"))
    if f:
        v = load(f)[:n]
        v = np.pad(v, ((0, n - len(v)), (0, 0)))
        v *= max(0.0, float(np.sum(tune * v) / max(np.sum(v * v), 1e-9)))        # the track lies in the music louder or quieter than in its own file
        env = uniform_filter1d(maximum_filter1d(np.sqrt(np.maximum(uniform_filter1d(np.square(v).mean(axis=1), RATE // 20), 0)), RATE // 5), RATE // 10)
        env = 20 * np.log10(np.maximum(env, 0) + 1e-6)
        speaks = np.clip((env - env.max() + 24) / 12, 0, 1)
        down = db(-says.get("game_down", 8) * speaks)[:, None]
        game *= down
        rush *= down
        deep = sosfiltfilt(butter(2, 180, fs=RATE, output="sos"), extra, axis=0)              # the lows of a blow or an engine are not in the way
        extra = deep + (extra - deep) * db(-says.get("blows_down", 0) * speaks)[:, None]
    else:
        v, speaks = None, 0.0
    # Room for the game: how loud it is in the middle of the hearing, against the music of that second. The wind alone does not push the music back.
    loud = lambda x, long: np.sqrt(np.maximum(uniform_filter1d(np.square(band(x, 250, 7000)).mean(axis=1), long), 0))
    env = uniform_filter1d(maximum_filter1d(loud(game + rush + extra * 0.6, RATE // 40), RATE // 16), RATE // 24)
    own = np.maximum(20 * np.log10(loud(tune, RATE) + 1e-6), -34)
    much = np.clip((20 * np.log10(np.maximum(env, 0) + 1e-6) - own + 9) / 11, 0, 1)
    back = film.d.get("music", {}).get("step_back", [2.0, 5.0, 3.0])
    under, sharper = says.get("music_down", 0) * speaks, film.d.get("music", {}).get("sharp", 0)

    def steps(x):
        low = sosfiltfilt(butter(2, 220, fs=RATE, output="sos"), x, axis=0)
        high = sosfiltfilt(butter(2, 7000, "highpass", fs=RATE, output="sos"), x, axis=0)
        rest = x - low - high
        sharp = sosfiltfilt(butter(2, [2400, 4800], "bandpass", fs=RATE, output="sos"), rest, axis=0)       # where lead, hats, wind and guns meet
        g = [-back[0] * much, -back[1] * much - under, -(back[1] + sharper) * much - under, -back[2] * much - under]
        return sum(y * db(a)[:, None] for y, a in zip((low, rest - sharp, sharp, high), g))

    tune = steps(tune)
    if v is not None:
        # The voice itself does not step back: it is taken out of what stepped back, and put in again as loud as it shall be.
        tune = tune - steps(v) + v * db(says.get("up", 0)) + band(v, 1800, 5000) * (db(says.get("clear", 0)) - 1) + words(film, says, v)
    mix = tune + game + rush + extra
    for d in film.d.get("hush", []):
        a, b = (film.at(d[k]) * RATE // film.fps for k in ("from", "to"))
        k = min(b - a, round(d.get("way", 0.02) * RATE))
        mix[a:b] *= np.concatenate([np.cos(np.linspace(0, np.pi / 2, k)) ** 2, np.zeros(b - a - k)])[:, None]
    for d in film.d.get("starve", []):
        starve(mix, film, d)
    for d in film.d.get("runs_down", []):
        runs_down(mix, film, d)
    mix = sosfiltfilt(butter(2, 26, "highpass", fs=RATE, output="sos"), mix, axis=0)
    end = film.d.get("fade_out")
    if end:
        t = np.arange(n) / RATE
        a, b = film.at(end[0]) / film.fps, film.at(end[1]) / film.fps
        mix *= np.clip((b - t) / (b - a), 0, 1)[:, None] ** 1.6
    m4a = wav.with_suffix(".m4a")
    gain, ceiling, down = 0.0, PEAK - 0.6, 0.0
    for turn in range(8):
        # First the loudness, then the peaks that the encoder adds.
        for _ in range(5):
            y, down = limit(mix * db(gain), db(ceiling))
            wavfile.write(wav, RATE, y.astype(np.float32))
            off = film.d.get("loudness", LOUD) - measure(wav)["lufs"]
            if abs(off) < 0.2:
                break
            gain += off * 1.3
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(wav), "-c:a", "aac", "-b:a", "320k", str(m4a)], check=True)
        got = measure(m4a)
        if got["peak"] <= PEAK - 0.05:
            break
        ceiling -= got["peak"] - PEAK + 0.1
    for x, what in ((game, "game"), (rush, "rush"), (extra, "blows"), (tune, "music")) if film.o.sound else ():
        wavfile.write(wav.with_name(what + ".wav"), RATE, (x * db(gain)).astype(np.float32))
    if film.lo > 0 or film.hi < film.n:
        a, b = film.lo * RATE // film.fps, film.hi * RATE // film.fps
        cut = wav.with_name("cut.wav")
        wavfile.write(cut, RATE, y[a:b].astype(np.float32))
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(cut), "-c:a", "aac", "-b:a", "320k", str(m4a)], check=True)
    # Can one hear it? The middle of the hearing, game and blows against the music, where they are loudest.
    rows = []
    g2, t2 = band(game + rush + extra, 400, 6000), band(tune, 400, 6000)
    for s in film.shots:
        a, b = s.first * RATE // film.fps, (s.first + s.n) * RATE // film.fps
        x, y_ = loudest(g2[a:b], t2[a:b])
        mine, wind = gains.get(s.name, (0, None))
        rows.append(f"  {film.name(s.first):7} {s.name:16} music {level(tune[a:b]) + gain:6.1f} dB   game {level(game[a:b]) + gain:6.1f} ({mine:+.1f})   "
                    + (f"wind and hops {level(rush[a:b]) + gain:6.1f} ({wind:+.1f})   " if wind is not None else "")
                    + f"blows {level(extra[a:b]) + gain:6.1f}   heard over the music: {x - y_:+5.1f} dB")
    text = f"sound: {got['lufs']:.1f} LUFS, true peak {got['peak']:.1f} dB, range {got['range']:.1f} LU (decoded AAC); music: {name}; the limiter takes off {-down:.1f} dB at most\n"
    if silent:
        text += f"  no sound of the game yet: {', '.join(silent)}\n"
    if missing:
        text += f"  these sounds are missing in {film.o.media}: {', '.join(sorted(missing))}\n"
    return text + "\n".join(rows)
