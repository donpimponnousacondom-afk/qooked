#!/usr/bin/env python3
"""Cuts the trailer of ULTRAQOOKED out of tools/film/ultra/ultra.json. docs/film.md explains it.

    tools/film/ultra/cut.py --list                  the shots, where they lie, and what is missing
    tools/film/ultra/cut.py --draw --jobs 2         films the shots; stop it when you like, the same command goes on
    tools/film/ultra/cut.py --join                  look, letters, counter and sound: the finished film
    tools/film/ultra/cut.py --join --bars 9-12      only these bars, for a quick look
    tools/film/ultra/cut.py --final --sheets        the same as --join, but it stops when anything is missing
    tools/film/ultra/cut.py --remix                 another sound under the finished film, for a change of the music
    tools/film/ultra/cut.py --sheets                contact sheets of the finished film and of every cut
    tools/film/ultra/cut.py --draw --join --sheets --only fly_lava --size 640x360 --set "r_rt 0"      try one shot
    tools/film/ultra/cut.py --preview               all of it, small and cheap

A shot that is not filmed yet is replaced by a card with its name, so the whole film can be joined at any time.
Needs ffmpeg, Python with numpy, scipy and Pillow, the font Cantarell, and build/film for everything that is filmed.
"""
import argparse, collections, hashlib, json, mmap, multiprocessing, os, pathlib, re, shutil, subprocess, sys, threading, time
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import make as old
from make import CALM, ROOT, run


class Shot(old.Shot):
    """One shot of the cut list. `first` is its first picture in the film, `n` how many it has, `start` its first picture in the scene."""

    def __init__(self, d, film):
        self.d, self.name, self.film, self.fps, self.settings = d, d["name"], film, film.fps, film.d.get("settings", [])
        self.every, self.lead, self.n = 1, 0, 0
        self.first = film.at(d["at"])
        self.start = d.get("from", 60)
        self.eyes = d.get("eyes", "camera" not in d)

    @property
    def real(self):
        return "map" in self.d or "demo" in self.d

    @property
    def clip(self):
        """A film that somebody else has made (`video`), or one that stands in until the shot is filmed (`stand_in`)."""
        v = self.d.get("video")
        if v is None and not self.film.files(self):
            v = self.d.get("stand_in")
        return v if v and self.film.media(v["file"]) else None

    def number(self, word):
        for name, base in (("start", self.start), ("end", self.start + self.n)):
            if word.startswith(name):
                return str(base + int(word[len(name):] or 0))
        return word

    def lines(self, key):
        """Camera or script: lines in the cut list, or the name of a file in tools/film/ultra/shots, and the commands for the speed of time."""
        v = self.d.get(key) or []
        if isinstance(v, str):
            f = next((p for p in (HERE / "shots" / v, HERE / v, HERE.parent / v, ROOT / v) if p.exists()), None)
            if f is None:
                raise SystemExit(f"{self.name}: there is no file {v} in tools/film/ultra/shots")
            v = [l.strip() for l in f.read_text().splitlines()]
        out = []
        for l in v:
            w = l.split(None, 1)
            if len(w) == 2 and (w[0].isdigit() or w[0] in ("ease", "-") or re.fullmatch(r"(start|end)([+-]\d+)?", w[0])):
                if w[0].isdigit() and "script_fps" in self.d:         # a file that was written for another number of pictures a second
                    w[0] = str(round(int(w[0]) * self.fps / self.d["script_fps"]))
                out.append(l if w[0] in ("ease", "-") else f"{self.number(w[0])} {w[1]}")
        if key == "script":
            out += self.ramp()
            out.sort(key=lambda l: int(l.split()[0]))
        return out

    def time(self):
        """`speed`: [["21.1", 1], ["21.3", 0.3]] lets time run slower and faster inside the shot. How fast in every picture, or nothing."""
        points = [(self.film.at(p), v) for p, v in self.d.get("speed", [])]
        out = []
        for i in range(self.n if points else 0):
            k = self.first + i
            v = points[0][1]
            for (a, x), (b, y) in zip(points, points[1:] + [(self.film.n + 1, points[-1][1])]):
                if k >= a:
                    t = min(1, (k - a) / max(1, b - a))
                    v = x + (y - x) * t * t * (3 - 2 * t)
            out.append(v)
        return out

    def ramp(self):
        """The same as commands for the game: it is real slow motion."""
        out, last = [], None
        for i, v in enumerate(self.time()):
            if last is None or abs(v - last) > 0.004 or (v != last and i == self.n - 1):
                out.append(f"{self.start + i} host_timescale {v:.3f}")
                last = v
        return out

    def speeds(self):
        """Units a second for every picture: what the film program wrote. Only a shot that is not filmed yet gets an invented run."""
        got = self.film.states(self)
        if got is not None or self.film.files(self) or "video" in self.d or self.d.get("black"):
            return got
        lo, hi = self.d.get("pace", [480, 760])
        i = np.arange(self.n)
        return lo + (hi - lo) * i / max(1, self.n - 1) + 14 * np.sin(i / 7)


class Film(old.Film):
    def __init__(self, o):
        self.o, self.root = o, ROOT
        self.d = json.loads((HERE / o.scenes).read_text())
        self.fps = self.d["fps"]
        self.beat = self.fps * 60 / self.d["bpm"]
        self.bar = 4 * self.beat
        self.n = round(self.d["bars"] * self.bar)
        self.shots = [Shot(s, self) for s in self.d["shots"]]
        for a, b in zip(self.shots, self.shots[1:] + [None]):
            a.n = (b.first if b else self.n) - a.first
            if a.n <= 0:
                raise SystemExit(f"{a.name} does not begin before {b.name}")
        if self.shots[0].first != 0 or len({s.name for s in self.shots}) < len(self.shots):
            raise SystemExit("the first shot begins at 1.1, and every shot has a name of its own")
        self.w, self.h = map(int, o.size.split("x"))
        self.high, self.drawn, self.skip = self.h, f"{self.w}x{self.h}", o.skip
        self.lo, self.hi = 0, self.n
        if o.bars:
            a, _, b = o.bars.partition("-")
            self.lo, self.hi = self.at(f"{a}.1"), min(self.n, self.at(f"{int(b or a) + 1}.1"))
        self.label = f"bars-{o.bars}" if o.bars else "ultraqooked-trailer"
        if o.only:
            s = next((s for s in self.shots if s.name == o.only), None)
            if s is None:
                raise SystemExit(f"there is no shot {o.only}")
            o.shots, self.label = [s.name], f"only-{s.name}"
            self.lo, self.hi = max(0, s.first - 6), min(self.n, s.first + s.n + 6)
        # What makes other pictures lies in another folder, so that a quick look never gets into the film.
        self.work = ROOT / o.out / (f"{self.drawn}-q{o.quality}-s{o.scale:g}" if not o.preview else f"preview-{self.drawn}")
        if o.skip > 1 or o.set:
            self.work = self.work.with_name(self.work.name + f"-look{o.skip}-" + hashlib.sha1(json.dumps(o.set).encode()).hexdigest()[:4])
        self.work.mkdir(parents=True, exist_ok=True)

    def at(self, place):
        """The picture of a place in the music: "9.1" is bar 9, beat 1; "9.1.3" its third sixteenth; "9.1+4" four pictures later. Numbers are pictures."""
        if isinstance(place, int):
            return place
        m = re.fullmatch(r"(\d+)\.(\d)(?:\.(\d))?([+-]\d+)?", place)
        if not m:
            raise SystemExit(f"\"{place}\" is no place in the film: bar.beat, bar.beat.sixteenth, both with +pictures or -pictures")
        bar, beat, six, more = m.groups()
        return round((int(bar) - 1) * self.bar + (int(beat) - 1) * self.beat + (int(six or 1) - 1) * self.beat / 4) + int(more or 0)

    def name(self, k):
        """Picture k as a place in the music."""
        k = int(k)
        more = k % self.beat
        return f"{int(k // self.bar) + 1}.{int(k % self.bar // self.beat) + 1}" + (f"+{int(more)}" if more else "")

    # --- Filming ---------------------------------------------------------------------------------------------------------------

    def parts(self):
        keep, self.shots = self.shots, [s for s in self.shots if s.real]
        try:
            return super().parts()
        finally:
            self.shots = keep

    def draw_part(self, s, a, b):
        done = self.video(s, a, b)
        if done.exists() and done.with_suffix(".state").exists():
            return "there already"
        folder = self.work / "pictures" / done.stem
        shutil.rmtree(folder, ignore_errors=True)           # a fight that was cut off begins again
        folder.mkdir(parents=True)
        done.parent.mkdir(parents=True, exist_ok=True)
        step, t = self.step(s), time.time()
        cmd = s.files(self.work / "scripts") + self.settings()
        cmd += ["--fps", self.fps, "--size", self.drawn, "--from", a, "--to", b, "--warm", self.o.warm, "--quiet", "--no-ui", "--out", folder,
                "--state", done.with_suffix(".half.state")]
        if step > 1:
            cmd += ["--skip", step]
        run(CALM + cmd)
        n, want = len(list(folder.glob("*.png"))), len(range(a, b, step))
        if n != want:
            raise SystemExit(f"{done.stem}: {n} pictures instead of {want}")
        half = done.with_suffix(".half.mkv")
        run(["ffmpeg", "-v", "error", "-y", "-framerate", self.fps, "-i", folder / "%05d.png", "-c:v", "libx264", "-preset", "veryfast", "-qp", "6",
             "-pix_fmt", "yuv444p", "-color_range", "pc", "-threads", "4", half])
        done.with_suffix(".half.state").rename(done.with_suffix(".state"))
        half.rename(done)
        shutil.rmtree(folder)
        return f"{time.time() - t:.0f} s for {want} pictures"

    def files(self, s):
        """The parts of a filmed shot, or None when one is missing."""
        if "video" in s.d or not s.real:
            return None
        out = [(self.video(s, a, b), a, b) for q, a, b in self.parts_of(s)]
        return out if out and all(f.exists() for f, _, _ in out) else None

    def parts_of(self, s):
        keep, self.o.shots = self.o.shots, [s.name]
        try:
            return self.parts()
        finally:
            self.o.shots = keep

    def media(self, name):
        """A file that is not in the repository: music, single sounds, films of a colleague."""
        for f in (pathlib.Path(self.o.media) / name, ROOT / name, HERE / name):
            if f.exists():
                return f
        return None

    def states(self, s):
        """The speed of the player in every picture of a shot: "speed N" in the state file, or how far the eye has moved in the time of the game."""
        got = self.files(s)
        paths = [f.with_suffix(".state") for f, _, _ in got] if got else [self.media(s.clip.get("state", "-"))] if s.clip else []
        if not paths or not all(p and p.exists() for p in paths):
            return None
        rows, told = [], False
        for p in paths:
            for l in p.read_text().splitlines():
                w = re.split(r"[ =]+", l.strip())
                if "speed" in w:
                    rows.append((int(w[0]), float(w[w.index("speed") + 1])))
                    told = True
                elif "eye" in w and "time" in w:
                    i = w.index("eye")
                    rows.append((int(w[0]), (float(w[w.index("time") + 1]), float(w[i + 1]), float(w[i + 2]))))
        rows = sorted((r for r in rows if not told or not isinstance(r[1], tuple)), key=lambda r: r[0])
        if len(rows) < 2:
            return None
        if not told:
            # How far the eye went, in the time of the game. A teleporter is not speed.
            way = [(b[0], np.hypot(b[1][1] - a[1][1], b[1][2] - a[1][2]) / max(b[1][0] - a[1][0], 1e-4)) for a, b in zip(rows, rows[1:]) if b[0] > a[0]]
            v = np.array([min(x, 3000.0) for _, x in way])
            v = np.where(v > 2500, 0, v)
            pad = np.pad(v, 2, mode="edge")
            rows = list(zip([k for k, _ in way], np.median(np.stack([pad[j:j + len(v)] for j in range(5)]), axis=0)))
        at = s.start if got else s.clip.get("state_from", 0)
        numbers = np.array([k for k, _ in rows])
        return np.array([rows[min(max(int(np.searchsorted(numbers, at + i, side="right")) - 1, 0), len(rows) - 1)][1] for i in range(s.n)], float)

    def keys(self, s):
        """Which keys are down in every picture of a shot, as "w-a-j-", or nothing if the state file does not say it."""
        got = self.files(s)
        paths = [f.with_suffix(".state") for f, _, _ in got] if got else [self.media(s.clip.get("state", "-"))] if s.clip else []
        rows = []
        for p in paths:
            if p and p.exists():
                for l in p.read_text().splitlines():
                    m = re.match(r"(\d+) .*? keys ([-wasdjf]{6})(?: |$)", l)
                    if m:
                        rows.append((int(m[1]), m[2]))
        if not rows:
            return None
        rows.sort()
        at, numbers = s.start if got else s.clip.get("state_from", 0), [k for k, _ in rows]
        return [rows[min(max(int(np.searchsorted(numbers, at + i, side="right")) - 1, 0), len(rows) - 1)][1] for i in range(s.n)]

    # --- Joining ---------------------------------------------------------------------------------------------------------------

    def lacks(self):
        """What is still missing before this can be the finished film."""
        import mixdown
        out = [f"{s.name} is not filmed" for s in self.shots if not (self.files(s) or s.d.get("black") or ("video" in s.d and s.clip))]
        out += [f"{s.name} has no numbers for the counter" for s in self.shots if self.files(s) and s.eyes and self.states(s) is None]
        if not self.media(self.d.get("music", {}).get("file", "music.wav")):
            out.append("there is no music")
        return out + [f"the sound {x} is missing" for x in sorted(mixdown.blows(self)[1])]

    def check(self, film, count):
        """Reads the finished file once more: every picture at its time, the right size, colours and codec, the right loudness."""
        import mixdown
        got = json.loads(run(["ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", film]).stdout)
        v, a = (next(x for x in got["streams"] if x["codec_type"] == t) for t in ("video", "audio"))
        at = [float(x) for x in run(["ffprobe", "-v", "error", "-select_streams", "v", "-show_entries", "packet=pts_time", "-of", "csv=p=0", film]).stdout.replace(",", " ").split()]
        at.sort()
        off = max(abs(x - i / self.fps) for i, x in enumerate(at))
        loud = mixdown.measure(film)
        good = {f"{count} pictures": len(at) == count, "every picture at its time": off < 0.001,
                "H.264 High, yuv420p": (v["codec_name"], v["profile"], v["pix_fmt"]) == ("h264", "High", "yuv420p"),
                "bt709": {v.get(k) for k in ("color_space", "color_primaries", "color_transfer")} == {"bt709"} and v.get("color_range") == "tv",
                f"AAC, {int(a['bit_rate']) // 1000} kbit/s": a["codec_name"] == "aac" and int(a["bit_rate"]) > 250000,
                f"true peak {loud['peak']:.1f} dB": loud["peak"] <= mixdown.PEAK}
        if count == self.n:
            good[f"{loud['lufs']:.1f} LUFS"] = abs(loud["lufs"] - mixdown.LOUD) < 0.6
        print("checked: " + ", ".join(k if ok else f"WRONG: {k}" for k, ok in good.items()))

    def source(self, s):
        """Fills a buffer with the next picture of the shot, again and again. Says "card" when there is none."""
        size = self.w * self.h * 3
        got = self.files(s)
        if got:
            fit = ["-vf", f"scale={self.w}:{self.h}:flags=lanczos"]
            step, jobs = self.step(s), [(["-i", str(f)], len(range(a, b, self.step(s)))) for f, a, b in got]
        elif s.clip:
            v = s.clip
            crop = f"crop={v['crop']}," if "crop" in v else ""
            fit = ["-vf", f"{crop}scale={self.w}:{self.h}:flags=bicubic,fps={self.fps}"]
            step, jobs = 1, [(["-ss", str(v.get("from", 0)), "-i", str(self.media(v["file"]))], s.n)]
        else:
            return None
        cmds = [["ffmpeg", "-v", "error", "-threads", "2", *i, *fit, "-frames:v", str(n), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"] for i, n in jobs]
        open_ = [subprocess.Popen(cmds[0], stdout=subprocess.PIPE, bufsize=0)]
        last = bytearray(size)

        def read(view):
            while open_ and cmds:
                p, done = open_[0], 0
                while done < size:
                    m = p.stdout.readinto(view[done:])
                    if not m:
                        break
                    done += m
                if done == size:
                    return True
                p.stdout.close(), p.wait(), open_.pop(), cmds.pop(0)
                if cmds:
                    open_.append(subprocess.Popen(cmds[0], stdout=subprocess.PIPE, bufsize=0))
            return False

        def fill(j, view):
            if j % step == 0 and read(view):
                if step > 1 or not got:
                    last[:] = view
            elif j % step == 0 and got:
                raise SystemExit(f"{s.name}: its pictures end at number {j} of {s.n}; delete {got[-1][0]} and film it again")
            else:
                view[:] = last

        def close():
            for p in open_:
                p.kill(), p.stdout.close(), p.wait()

        fill.close = close
        return fill

    def join(self):
        import glyphs, look, mixdown
        glyphs.MEDIA.append(self.o.media)
        t = time.time()
        out = self.work / f"{self.label}.mp4"
        sound = {}
        eyes = look.Look(self)
        print(f"letters and plan: {time.time() - t:.1f} s", flush=True)
        size, slots = self.w * self.h * 3, self.o.workers * 3
        mem = mmap.mmap(-1, size * slots)
        view = memoryview(mem)
        stand = [s.name for s in self.shots if s.first < self.hi and s.first + s.n > self.lo and not self.files(s) and not s.d.get("black") and "video" not in s.d]
        global DESK
        DESK = (self, eyes, mem, size)
        pool = multiprocessing.get_context("fork").Pool(self.o.workers)     # before any thread runs: a copy of a busy thread can hang

        def hear():
            try:
                sound["report"] = mixdown.make(self, self.work / "sound.wav")
            except BaseException as e:
                sound["why"] = e

        maker = threading.Thread(target=hear)
        maker.start()
        silent = self.work / "silent.mp4"
        good = ["-preset", self.o.preset, "-crf", str(self.o.crf), "-maxrate", "42M", "-bufsize", "60M"] if not self.o.preview else ["-preset", "veryfast", "-crf", "21"]
        cmd = ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{self.w}x{self.h}", "-r", str(self.fps), "-i", "-",
               "-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p,"
               "setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709", "-c:v", "libx264", *good, "-profile:v", "high",
               "-g", str(self.fps), "-bf", "2", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", str(silent)]
        enc = subprocess.Popen(cmd, stdin=subprocess.PIPE, bufsize=0)
        free, waiting, more, broken = threading.Semaphore(slots), collections.deque(), threading.Condition(), []

        def write():
            for k in range(self.lo, self.hi):
                with more:
                    more.wait_for(lambda: waiting or broken)
                    if broken:
                        return
                    slot, job = waiting.popleft()
                try:
                    job.get(300)
                    part, done = view[slot * size:(slot + 1) * size], 0
                    while done < size:
                        done += enc.stdin.write(part[done:])
                except BaseException as e:
                    broken.append(e)
                    free.release()
                    return
                free.release()
                if (k - self.lo) % 480 == 479:
                    print(f"[{time.time() - t:4.0f} s] {self.name(k)}: {k - self.lo + 1} of {self.hi - self.lo} pictures", flush=True)

        writer = threading.Thread(target=write)
        writer.start()
        shots = [s for s in self.shots if s.first < self.hi and s.first + s.n > self.lo]
        open_ = {}
        skip = bytearray(size)
        t2, count = time.time(), 0
        try:
            for i, s in enumerate(shots):
                for q in shots[i:i + 3]:                       # the next ones warm up
                    if q.name not in open_:
                        open_[q.name] = self.source(q)
                fill = open_.pop(s.name)
                for j in range(s.n):
                    k = s.first + j
                    if k >= self.hi or broken:
                        break
                    if k < self.lo:
                        if fill:
                            fill(j, memoryview(skip))
                        continue
                    if k == 0 and self.d.get("poster"):
                        if fill:
                            fill(j, memoryview(skip))
                        free.acquire()
                        job = self.poster(pool, view[:size])
                        with more:
                            waiting.append((0, job))
                            more.notify()
                        count += 1
                        continue
                    free.acquire()
                    slot = (k - self.lo) % slots
                    if fill:
                        fill(j, view[slot * size:(slot + 1) * size])
                    job = pool.apply_async(finish, (k, slot, None if fill else (s.name, j, s.n)))
                    with more:
                        waiting.append((slot, job))
                        more.notify()
                    count += 1
                if fill:
                    fill.close()
        except BaseException as e:
            broken.append(e)
        with more:
            more.notify()
        writer.join()
        pool.close()
        enc.stdin.close()
        if enc.wait() != 0 or broken:
            pool.terminate()
            for fill in filter(None, open_.values()):
                fill.close()
            raise SystemExit(f"the film could not be written: {broken[0] if broken else 'ffmpeg failed'}")
        pool.join()
        print(f"{count} pictures in {time.time() - t2:.0f} s", flush=True)
        maker.join()
        if "report" not in sound:
            raise SystemExit(f"the sound could not be made: {sound.get('why')}")
        self.marry(silent, out)
        silent.unlink()
        big = out.stat().st_size
        print(f"{out}: {count} pictures, {count / self.fps:.2f} s, {big / 1e6:.1f} MB, {big * 8 / (count / self.fps) / 1e6:.1f} Mbit/s, made in {time.time() - t:.0f} s")
        if stand:
            print(f"stand-ins for {len(stand)} shots: {', '.join(stand)}")
        print(sound["report"])
        self.check(out, count)
        return out

    def marry(self, pictures, out):
        """The pictures of one file and the sound that was just made become the film. Nothing is packed again."""
        run(["ffmpeg", "-v", "error", "-y", "-i", pictures, "-i", self.work / "sound.m4a", "-map", "0:v", "-map", "1:a", "-c", "copy", "-movflags", "+faststart",
             "-metadata", "title=ULTRAQOOKED", "-metadata", "comment=" + self.d["credit"], out])
        for name in ("sound.wav", "sound.m4a", "cut.wav") if not self.o.sound else ():     # big, and quickly made again
            (self.work / name).unlink(missing_ok=True)

    def remix(self):
        """Another music or another level for a film that is finished: its pictures stay as they are, so it takes seconds instead of minutes."""
        import mixdown
        t, out = time.time(), self.work / f"{self.label}.mp4"
        if not out.exists():
            raise SystemExit(f"{out} does not exist yet: join it first")
        report, new = mixdown.make(self, self.work / "sound.wav"), out.with_suffix(".new.mp4")
        self.marry(out, new)
        new.replace(out)
        print(f"{out}: the same pictures with a new sound, {out.stat().st_size / 1e6:.1f} MB, made in {time.time() - t:.0f} s")
        print(report)
        self.check(out, self.hi - self.lo)
        return out

    def poster(self, pool, room):
        """The very first picture of the file is another one, from a better place: Discord and others show it before the film plays. It is there for a sixtieth of a second."""
        k = self.at(self.d["poster"])
        s = next(s for s in self.shots if s.first <= k < s.first + s.n)
        fill = self.source(s)
        if fill:
            for j in range(k - s.first + 1):
                fill(j, room)
            fill.close()
        return pool.apply_async(finish, (k, 0, None if fill else (s.name, k - s.first, s.n)))

    # --- Pictures for judging --------------------------------------------------------------------------------------------------

    def sheets(self, film):
        """film-N.jpg: a picture every half second with its bar. cuts-N.jpg: a row for each cut, the last three pictures before it and five after."""
        from PIL import Image, ImageDraw
        w, h = 256, 144
        count = self.hi - self.lo
        half = max(4, min(self.fps // 2, round(count / 42)))         # half a second for the whole film, closer for less
        cuts = [s.first for s in self.shots if self.lo < s.first < self.hi]
        near = (-4, -2, -1, 0, 1, 2, 4, 8)
        want = {k + d for k in cuts for d in near} | set(range(self.lo, self.hi, half))
        p = subprocess.Popen(["ffmpeg", "-v", "error", "-i", str(film), "-vf", f"scale={w}:{h}:flags=area", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=subprocess.PIPE)
        pics, bright = {}, []
        for i in range(count):
            raw = p.stdout.read(w * h * 3)
            if len(raw) < w * h * 3:
                raise SystemExit(f"{film} has only {i} pictures instead of {count}")
            a = np.frombuffer(raw, np.uint8).reshape(h, w, 3)
            bright.append(float(((a / 255.0) ** 2.2 @ [0.2126, 0.7152, 0.0722]).mean()))
            if self.lo + i in want:
                pics[self.lo + i] = a.copy()
        p.wait()

        def page(rows, name):
            wide = max(len(r) for r in rows)
            im = Image.new("RGB", (wide * (w + 4), len(rows) * (h + 18)), (24, 24, 24))
            d = ImageDraw.Draw(im)
            for y, r in enumerate(rows):
                for x, (k, text, tone) in enumerate(r):
                    if k in pics:
                        im.paste(Image.fromarray(pics[k]), (x * (w + 4) + 2, y * (h + 18) + 15))
                    d.text((x * (w + 4) + 5, y * (h + 18) + 2), text, fill=tone)
            f = pathlib.Path(film).with_name(f"{pathlib.Path(film).stem}-{name}.jpg")
            im.save(f, quality=86)
            print(f)

        at = lambda k: next(s.name for s in self.shots if s.first <= k < s.first + s.n)
        cells = [(k, f"{self.name(k)}  {k / self.fps:.1f} s  {at(k)}", (255, 220, 60) if k % self.bar < half else (190, 190, 190)) for k in range(self.lo, self.hi, half)]
        rows = [cells[i:i + 6] for i in range(0, len(cells), 6)]
        for i in range(0, len(rows), 7):
            page(rows[i:i + 7], f"film-{i // 7 + 1}")
        rows = [[(k + d, f"{self.name(k)} {at(k)} {d:+d}" if d else f"CUT {self.name(k)} {at(k)}", (255, 80, 60) if d == 0 else (190, 190, 190)) for d in near] for k in cuts]
        for i in range(0, len(rows), 7):
            page(rows[i:i + 7], f"cuts-{i // 7 + 1}")
        # Flashes as the rules for television count them: a rise and a fall of a tenth of full light, while the darker one is below 0.8.
        b, turns, way, low, high = np.array(bright), [], 0, bright[0], bright[0]
        for i, x in enumerate(b):
            if way >= 0:
                high = max(high, x)
                if high - x > 0.1 and x < 0.8:
                    turns.append(i); way, low = -1, x
            if way <= 0:
                low = min(low, x)
                if x - low > 0.1 and low < 0.8:
                    turns.append(i); way, high = 1, x
        worst = max((sum(1 for q in turns if i <= q < i + self.fps) / 2 for i in turns), default=0)
        print(f"flashes in the worst second: {worst:g} (three are allowed)")


DESK = None


def finish(k, slot, card):
    """Runs in many processes: one picture, in place."""
    film, eyes, mem, size = DESK
    a = np.frombuffer(mem, np.uint8, size, slot * size).reshape(film.h, film.w, 3)
    if card:
        a[:] = stand_in(film, *card)
    a[:] = eyes.finish(k, a)


def stand_in(film, name, j, n):
    """A card for a shot that is not filmed yet: a tunnel that comes nearer, so that one sees speed, and the name of the shot."""
    from PIL import Image, ImageDraw
    import glyphs
    if any(s.name == name and s.d.get("black") for s in film.shots):
        return np.zeros((film.h, film.w, 3), np.uint8)
    w, h = 320, 180
    seed = int(hashlib.sha1(name.encode()).hexdigest()[:6], 16)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    x, y = (x - w / 2) / h, (y - h / 2) / h
    r = np.maximum(np.maximum(np.abs(x) / 1.4, np.abs(y)), 0.02)
    deep = 0.5 / r + j * 0.09
    tone = np.float32([[70, 46, 34], [38, 52, 66], [44, 60, 40], [66, 36, 52], [60, 56, 34]][seed % 5])
    lines = (np.mod(deep, 1) < 0.12) | (np.mod(x / r * 2, 1) < 0.03)
    a = tone * np.clip(r * 2.6, 0.1, 1)[..., None] * np.where(lines, 0.35, 1.0)[..., None]
    im = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).resize((film.w, film.h), Image.BILINEAR)
    m, _ = glyphs.mask(name.upper().replace("_", " "), max(8, film.h / 26), w=66, t=16, c=10, gap=18)
    im.paste((200, 200, 200), (film.w // 30, film.h // 24), Image.fromarray((m * 255).astype(np.uint8)))
    ImageDraw.Draw(im).rectangle((film.w // 30, film.h // 11, film.w // 30 + round(film.w * 0.2 * (j + 1) / n), film.h // 11 + 2), fill=(200, 200, 200))
    return np.asarray(im)


def take(film, folders):
    """Puts the work of camera teams into the cut list. The name of a folder is a section of the film (`sections`). Its cuts.json holds all shots of this section,
    and they take the place of those in the list; their scripts are copied. Nothing is written when something is wrong."""
    starts, shots = {name: film.at(p) for name, p in film.d["sections"].items()}, list(film.d["shots"])
    wrong, says, copies = [], [], {}
    for folder in map(pathlib.Path, folders):
        if folder.name not in starts:
            raise SystemExit(f"{folder.name} is no section of the film: {', '.join(starts)}")
        a = starts[folder.name]
        b = min([k for k in starts.values() if k > a] + [film.n])
        new = json.loads((folder / "cuts.json").read_text())
        new = new["shots"] if isinstance(new, dict) else new
        places = [film.at(s["at"]) for s in new]
        if not new or places[0] != a:
            wrong.append(f"{folder.name}: the first shot does not begin at {film.name(a)}")
        if places != sorted(set(places)) or places[-1:] >= [b]:
            wrong.append(f"{folder.name}: the shots are not in the order of time, or one begins after {film.name(b)}")
        for s, k in zip(new, places):
            before = next((q for q, n in zip(reversed(shots), reversed([film.at(q["at"]) for q in shots])) if n <= k), {})
            for key in ("colour",) if before.get("name") != s["name"] else ("colour", "cut", "zoom", "speed"):
                if key in before and key not in s:
                    s[key] = before[key]
                    says.append(f"{s['name']}: \"{key}\": {json.dumps(before[key])} stays from the list")
            if k % film.beat:
                says.append(f"{s['name']} begins at {film.name(k)}, not on a beat")
            mode = f"ultraqooked {int(k >= film.at('5.1'))}"
            if "map" in s and mode not in s.get("sets", []):
                wrong.append(f"{s['name']}: \"{mode}\" is not in \"sets\"")
            if "map" not in s and "demo" not in s and "video" not in s:
                wrong.append(f"{s['name']} has no map")
            for key in ("script", "camera"):
                if isinstance(s.get(key), str):
                    name = pathlib.Path(s[key]).name
                    got = next((p for p in (folder / "tools/film/ultra/shots" / s[key], folder / "tools/film/ultra" / s[key], folder / s[key]) if p.exists()), None)
                    if got is None:
                        wrong.append(f"{s['name']}: there is no file {s[key]}")
                    elif copies.setdefault(name, got) != got:
                        wrong.append(f"{name}: two teams have a file with this name")
                    s[key] = name
        shots = [q for q in shots if not a <= film.at(q["at"]) < b] + new
        shots.sort(key=lambda q: film.at(q["at"]))
    names = [q["name"] for q in shots]
    wrong += [f"{x}: two shots have this name" for x in sorted({x for x in names if names.count(x) > 1})]
    print("\n".join(says))
    if wrong:
        raise SystemExit("nothing was changed:\n  " + "\n  ".join(wrong))
    (HERE / "shots").mkdir(exist_ok=True)
    for name, got in copies.items():
        shutil.copyfile(got, HERE / "shots" / name)
    f = HERE / film.o.scenes
    lines = ",\n".join("    " + json.dumps(q, ensure_ascii=False) for q in shots)
    f.write_text(re.sub(r'(?ms)^  "shots": \[\n.*?^  \]', lambda m: '  "shots": [\n' + lines + "\n  ]", f.read_text(), count=1))
    print(f"{f}: {len(shots)} shots, {len(copies)} scripts from {', '.join(pathlib.Path(x).name for x in folders)}")


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for what, why in (("list", "the shots and what is missing"), ("draw", "film the shots"), ("join", "make the film"), ("sheets", "pictures for judging"), ("sound", "the sound alone; with --join it leaves the parts of the sound beside the film"),
                      ("remix", "a new sound for the film that is finished; its pictures stay"),
                      ("preview", "everything, small and cheap")):
        a.add_argument("--" + what, action="store_true", help=why)
    a.add_argument("--take", nargs="+", metavar="FOLDER", help="put the shots of camera teams into the cut list: FOLDER/cuts.json and the scripts that it names")
    a.add_argument("--scenes", default="ultra.json")
    a.add_argument("--size", default="1920x1080")
    a.add_argument("--scale", type=float, default=0.67, help="r_renderscale")
    a.add_argument("--quality", type=int, default=3, help="r_quality")
    a.add_argument("--jobs", type=int, default=2, help="programs that film at the same time")
    a.add_argument("--part", help="K/N or A-B/N: only this share of the filming")
    a.add_argument("--piece", type=int, default=100000, help="pictures in one part; a shot stays whole, so that marks and blood stay")
    a.add_argument("--warm", type=int, default=16)
    a.add_argument("--skip", type=int, default=1, help="films only each Nth picture")
    a.add_argument("--shots", type=lambda s: s.split(","), help="film only these")
    a.add_argument("--bars", help="A-B: join only these bars")
    a.add_argument("--final", action="store_true", help="join only when nothing is missing: no stand-ins, the music and all sounds are there")
    a.add_argument("--only", help="NAME: film and join only this shot, with a little of its neighbours")
    a.add_argument("--set", action="append", default=[], help="a setting more for the game")
    a.add_argument("--media", default=str(ROOT / ".deps/ultra"), help="the folder with music.wav, the sounds and films of others")
    a.add_argument("--workers", type=int, default=min(16, len(os.sched_getaffinity(0))), help="processes that make pictures")
    a.add_argument("--crf", type=float, default=12, help="quality of the file, smaller is better; never more than 42 Mbit/s")
    a.add_argument("--preset", default="medium", help="of x264")
    a.add_argument("--out", default="out/ultra")
    o = a.parse_args()
    if o.preview:
        o.size = "640x360" if o.size == "1920x1080" else o.size
        o.draw = o.join = o.sheets = True
    f = Film(o)
    if o.take:
        take(f, o.take)
        f, o.list = Film(o), True
    if o.list:
        for s in f.shots:
            state = "filmed" if f.files(s) else "film of its own" if "video" in s.d and s.clip else "black" if s.d.get("black") else "to film" if s.real else "nothing yet"
            print(f"{f.name(s.first):8} {s.first / f.fps:6.2f} s  {s.n:4} pictures  {s.name:16} {s.d.get('map', ''):12} {state}")
        print(f"{f.n} pictures, {f.n / f.fps:.2f} s, {len(f.shots)} shots")
        for x in f.lacks():
            print("missing:", x)
    if o.draw:
        f.draw()
    if o.final:
        o.join, lacks = not o.remix, f.lacks()
        if lacks:
            raise SystemExit("not finished yet:\n  " + "\n  ".join(lacks))
    if o.sound and not o.join and not o.remix:
        import mixdown
        print(mixdown.make(f, f.work / "sound.wav"))
    film = f.join() if o.join else f.remix() if o.remix else f.work / f"{f.label}.mp4"
    if o.sheets:
        f.sheets(film)
    if not (o.list or o.draw or o.join or o.remix or o.sheets or o.sound):
        a.print_help()


if __name__ == "__main__":
    main()
