#!/usr/bin/env python3
"""Makes the trailer of Qooked out of tools/film/scenes.json. docs/film.md explains it.

    tools/film/make.py --preview                    # the whole film, small and cheap, in a few minutes
    tools/film/make.py --draw --jobs 2              # all pictures; stop it when you like, it goes on where it was
    tools/film/make.py --draw --part 1-5/8          # only some of the work, the rest on another computer
    tools/film/make.py --join                       # cuts, letters, sound: the finished film
    tools/film/make.py --stills                     # the pictures for the README
    tools/film/make.py --list                       # what there is to draw

It needs build/film (tools/heavy blood build qooked.film.main --release -o build/film), ffmpeg, numpy, scipy and Pillow.
"""
import argparse, concurrent.futures, hashlib, json, os, pathlib, shutil, subprocess, sys, threading, time
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))


# Everything that draws leaves the computer to its owner first.
CALM = ["nice", "-n", str(max(0, 15 - os.nice(0)))]


def run(cmd, **kw):
    r = subprocess.run([str(c) for c in cmd], capture_output=True, text=True, cwd=ROOT, **kw)
    if r.returncode != 0:
        raise SystemExit(f"failed: {' '.join(map(str, cmd))}\n{r.stdout[-2000:]}{r.stderr[-3000:]}")
    return r


class Shot:
    """One shot: `first` is its first picture in the film, `n` how many it shows, `lead` how many more it needs before them for a dissolve."""

    def __init__(self, d, fps, settings=()):
        self.d, self.name, self.settings, self.fps = d, d["name"], list(settings), fps
        self.every = d.get("every", 1)              # only each Nth picture is drawn, those between are mixed: for very slow pictures
        self.first = self.n = 0
        self.lead = round(d.get("dissolve", 0) * fps)
        self.start = d["from"] - self.lead          # number of the first drawn picture in the scene

    def number(self, word):
        """"start", "end-12", "start+30" and plain numbers as pictures of the scene."""
        for name, base in (("start", self.d["from"]), ("end", self.d["from"] + self.n)):
            if word.startswith(name):
                return str(base + int(word[len(name):] or 0))
        return word

    def lines(self, key):
        """A camera or a script: lines in the file, or the name of a file beside it. `script_fps` says how many pictures a second that file counts."""
        v = self.d.get(key)
        if not v:
            return []
        file = isinstance(v, str)
        if file:
            v = [l.strip() for l in (HERE / v).read_text().splitlines() if l.strip()[:1].isdigit() or l.startswith("ease")]
        out = []
        for l in v:
            w = l.split(None, 1)
            if w[0] == "ease":
                out.append(l)
                continue
            at = self.number(w[0])
            if key == "script" and "script_fps" in self.d:
                at = round(int(at) * self.fps / self.d["script_fps"])
            out.append(f"{at} {w[1]}")
        # The game takes the lines one after the other, so they must be in order.
        return sorted(out, key=lambda l: int(l.split()[0])) if key == "script" and not file else out

    def key(self):
        """Changes when the pictures would."""
        d = {k: v for k, v in self.d.items() if k in ("map", "demo", "from", "sets", "seed", "plain")}
        return hashlib.sha1(json.dumps([d, self.every, self.settings, self.lines("camera"), self.lines("script")], sort_keys=True).encode()).hexdigest()[:8]

    def files(self, folder):
        """Writes camera and script, returns the options of build/film that play this scene."""
        folder.mkdir(parents=True, exist_ok=True)
        cmd = [ROOT / "build/film"]
        cmd += ["--map", self.d["map"]] if "map" in self.d else ["--demo", self.d["demo"]]
        for what in ("camera", "script"):
            text = self.lines(what)
            if text:
                f = folder / f"{self.name}-{self.key()}.{what}"
                f.write_text("\n".join(text) + "\n")
                cmd += [f"--{what}", f]
        if "seed" in self.d:
            cmd += ["--seed", self.d["seed"]]
        for s in self.d.get("sets", []):
            cmd += ["--set", s]
            sky = ROOT / "assets/qooked/gfx/env" / (s.split()[1] + ".hdr")
            if s.startswith("r_skyhdr") and not sky.exists():
                raise SystemExit(f"{self.name} wants the sky {sky.stem}: run tools/get-skies.sh {sky.stem}")
        return cmd


class Film:
    def __init__(self, o):
        self.o, self.root = o, ROOT
        self.d = json.loads((HERE / o.scenes).read_text())
        self.fps = self.d["fps"]
        self.shots = [Shot(s, self.fps, self.d.get("settings", [])) for s in self.d["shots"]]
        at = 0
        for s in self.shots:
            s.first = at
            # A cut never comes after its beat.
            end = int(s.d["end"] * self.fps + 0.02)
            s.n = end - at
            at = end
            if s.n <= 0:
                raise SystemExit(f"{s.name} ends before it begins")
        self.n = at
        # The film is w x h; the engine draws a wide picture, above and below it is black.
        self.w, self.h = map(int, o.size.split("x"))
        self.high = min(self.h, round(self.w / self.d.get("wide", 16 / 9) / 8) * 8)
        self.drawn = f"{self.w}x{self.high}"
        self.skip = o.skip
        kind = f"{self.drawn}-q{o.quality}-s{o.scale:g}" if not o.preview else f"preview-{self.drawn}"
        self.work = ROOT / o.out / kind
        self.work.mkdir(parents=True, exist_ok=True)

    def settings(self):
        out = []
        for s in self.d.get("settings", []):
            out += ["--set", s]
        for s in ([f"r_quality {self.o.quality}", f"r_renderscale {self.o.scale:g}", "r_autoquality 0"] if not self.o.preview else ["r_rt 0"]) + self.o.set:
            out += ["--set", s]
        return out

    # --- Drawing ---------------------------------------------------------------------------------------------------------------

    def parts(self):
        """(shot, first picture, one after the last) of every piece of work, in pictures of the scene."""
        out = []
        for s in self.shots:
            if self.o.shots and s.name not in self.o.shots:
                continue
            a, end = s.start, s.start + s.lead + s.n
            step = self.step(s)
            all_ = -(-(end - a) // step)
            pieces = max(1, round(all_ / self.o.piece))
            for i in range(pieces):
                out.append((s, a + step * (all_ * i // pieces), min(end, a + step * (all_ * (i + 1) // pieces))))
        return out

    def step(self, s):
        return max(self.skip, s.every)

    def mine(self):
        """The parts that --part leaves for this computer: K/N, or A-B/N for several shares."""
        parts = self.parts()
        if not self.o.part:
            return parts
        which, n = self.o.part.split("/")
        lo, _, hi = which.partition("-")
        lo, hi, n = int(lo), int(hi or lo), int(n)
        # Every part costs as much as some more pictures, for loading the map and for warming up.
        costs = [(b - a) // self.step(s) + self.o.warm + 8 for s, a, b in parts]
        whole, done, out = sum(costs), 0, []
        for p, c in zip(parts, costs):
            share = int((done + c / 2) * n / whole) + 1
            done += c
            if lo <= share <= hi:
                out.append(p)
        return out

    def video(self, s, a, b):
        return self.work / "parts" / f"{s.name}-{s.key()}-{a:05d}-{b:05d}.mkv"

    def draw_part(self, s, a, b):
        done = self.video(s, a, b)
        if done.exists():
            return "there already"
        folder = self.work / "pictures" / done.stem
        folder.mkdir(parents=True, exist_ok=True)
        done.parent.mkdir(parents=True, exist_ok=True)
        have = sorted(folder.glob("*.png"))
        if have:
            have.pop().unlink()                     # it may be cut off
        if have and "script" in s.d:
            # Blood and marks on walls come from pictures that are drawn, so a fight begins again.
            for f in have:
                f.unlink()
            have = []
        step = self.step(s)
        first = a + len(have) * step
        t = time.time()
        if first < b:
            cmd = s.files(self.work / "scripts") + self.settings()
            cmd += ["--fps", self.fps, "--size", self.drawn, "--from", first, "--to", b, "--warm", self.o.warm, "--quiet",
                    "--no-ui", "--out", folder, "--first", len(have)]
            if step > 1:
                cmd += ["--skip", step]
            run(CALM + cmd)
        n = len(list(folder.glob("*.png")))
        want = len(range(a, b, step))
        if n != want:
            raise SystemExit(f"{done.stem}: {n} pictures instead of {want}")
        half = done.with_suffix(".half.mkv")
        run(["ffmpeg", "-v", "error", "-y", "-framerate", self.fps, "-i", folder / "%05d.png", "-c:v", "libx264", "-preset", "veryfast", "-qp", "6",
             "-pix_fmt", "yuv444p", "-color_range", "pc", "-threads", "4", half])
        half.rename(done)
        shutil.rmtree(folder)
        return f"{time.time() - t:.0f} s for {len(range(first, b, step))} pictures"

    def draw(self):
        todo = self.mine()
        # Long ones first, so that nobody waits at the end.
        todo.sort(key=lambda p: p[1] - p[2])
        lock, failed, t = threading.Lock(), [], time.time()
        count = [0, len(todo)]

        def work():
            while True:
                with lock:
                    if not todo:
                        return
                    p = todo.pop(0)
                try:
                    how = self.draw_part(*p)
                except BaseException as e:
                    failed.append(e)
                    print(f"{p[0].name} {p[1]}-{p[2]}: {e}", file=sys.stderr, flush=True)
                    continue
                count[0] += 1
                print(f"[{time.time() - t:5.0f} s] {count[0]}/{count[1]} {p[0].name} {p[1]}-{p[2]}: {how}", flush=True)

        jobs = [threading.Thread(target=work) for _ in range(self.o.jobs)]
        for j in jobs:
            j.start()
        for j in jobs:
            j.join()
        if failed:
            raise SystemExit("not everything is drawn; the same command goes on")

    # --- Joining ---------------------------------------------------------------------------------------------------------------

    def frames(self, s):
        """Every picture that the film needs of this shot, from the lead of its dissolve to its end, as bytes."""
        want, step = s.lead + s.n, self.step(s)

        def drawn():
            for q, a, b in self.parts():
                if q is not s:
                    continue
                f = self.video(s, a, b)
                if not f.exists():
                    raise SystemExit(f"{f.name} is not drawn yet")
                p = subprocess.Popen(["ffmpeg", "-v", "error", "-i", str(f), "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=subprocess.PIPE)
                size = self.w * self.high * 3
                try:
                    for i in range(a, b, step):
                        raw = p.stdout.read(size)
                        if len(raw) != size:
                            raise SystemExit(f"{f.name} is too short")
                        pic = np.zeros((self.h, self.w, 3), np.uint8)
                        top = (self.h - self.high) // 2
                        pic[top:top + self.high] = np.frombuffer(raw, np.uint8).reshape(self.high, self.w, 3)
                        yield pic
                finally:  # Who fills letters with pictures stops when it has enough: end the reader, or it complains.
                    p.kill()
                    p.stdout.close()
                    p.wait()

        import letters
        given, last = 0, None
        for pic in drawn():
            for i in range(step if last is not None else 1):
                if given < want:
                    # A quick look repeats pictures; what is slow on purpose is mixed.
                    yield letters.mix(last, pic, (i + 1) / step) if s.every > 1 and self.skip == 1 and last is not None and i + 1 < step else pic
                    given += 1
            last = pic
        while given < want:
            yield last
            given += 1

    def join(self):
        import letters
        import sound
        out = self.work / ("qooked-trailer.mp4" if not self.o.preview else "preview.mp4")
        wav = self.work / "sound.wav"
        print("sound", flush=True)
        report = sound.make(self, wav)
        silent = self.work / "silent.mp4"
        cmd = ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", self.o.size, "-r", str(self.fps), "-i", "-",
               "-vf", "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p",
               "-c:v", "libx264", "-preset", "slow" if not self.o.preview else "veryfast", "-profile:v", "high", "-g", str(self.fps * 2)]
        cmd += ["-b:v", "12M", "-maxrate", "20M", "-bufsize", "24M"] if not self.o.preview else ["-crf", "20"]
        cmd += ["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", "-threads", "8", str(silent)]
        enc = subprocess.Popen(cmd, stdin=subprocess.PIPE)
        look = letters.Letters(self)
        pool, waiting = concurrent.futures.ThreadPoolExecutor(4), []
        t = time.time()
        k = 0
        readers = [self.frames(s) for s in self.shots]
        for i, s in enumerate(self.shots):
            for _ in range(s.lead if i == 0 else 0):
                next(readers[0])
            nxt = self.shots[i + 1] if i + 1 < len(self.shots) else None
            for j in range(s.n):
                pic = next(readers[i])
                over = nxt.lead - (s.n - j) if nxt else -1
                if over >= 0:
                    # Light adds up, so the pictures are mixed as light.
                    x = (over + 1) / (nxt.lead + 1)
                    x = x * x * (3 - 2 * x)
                    pic = letters.mix(pic, next(readers[i + 1]), x)
                waiting.append(pool.submit(look.finish, k, pic, look.prepare(k)))
                if len(waiting) == 12:
                    enc.stdin.write(waiting.pop(0).result().tobytes())
                k += 1
        for w in waiting:
            enc.stdin.write(w.result().tobytes())
        pool.shutdown()
        enc.stdin.close()
        if enc.wait() != 0:
            raise SystemExit("ffmpeg could not write the film")
        run(["ffmpeg", "-v", "error", "-y", "-i", silent, "-i", wav.with_suffix(".m4a"), "-map", "0:v", "-map", "1:a", "-c", "copy", "-movflags", "+faststart",
             "-metadata", "title=Qooked", "-metadata", "comment=" + self.d["credit"], out])
        silent.unlink()
        print(f"{out}: {k} pictures, {k / self.fps:.2f} s, {out.stat().st_size / 1e6:.1f} MB, joined in {time.time() - t:.0f} s")
        print(report)
        return out

    def sheet(self, film, per=5):
        """A row of pictures for each shot, out of the finished film: the quickest way to judge it."""
        from PIL import Image, ImageDraw
        w, h = 320, 180
        rows = Image.new("RGB", (w * per, h * len(self.shots)))
        for y, s in enumerate(self.shots):
            for x in range(per):
                k = s.first + min(int((x + 0.5) * s.n / per), s.n - 1)
                raw = subprocess.run(["ffmpeg", "-v", "error", "-ss", f"{(k + 0.25) / self.fps:.4f}", "-i", str(film), "-frames:v", "1", "-vf", f"scale={w}:{h}", "-f", "rawvideo",
                                      "-pix_fmt", "rgb24", "-"], capture_output=True).stdout
                im = Image.frombytes("RGB", (w, h), raw)
                if x == 0:
                    ImageDraw.Draw(im).text((4, 3), f"{s.name}  {s.first / self.fps:.2f} s, {s.n / self.fps:.2f} s long", fill=(255, 255, 0))
                rows.paste(im, (x * w, y * h))
        f = pathlib.Path(film).with_suffix(".jpg")
        rows.save(f, quality=88)
        print(f)

    def strips(self, per=8):
        """The same for the chosen shots only, straight from their parts, without letters."""
        from PIL import Image
        rows = []
        for s in self.shots:
            if s.name in self.o.shots:
                pics = list(self.frames(s))
                rows.append(np.hstack([pics[min(int((x + 0.5) * len(pics) / per), len(pics) - 1)] for x in range(per)]))
        f = self.work / "shots.jpg"
        Image.fromarray(np.vstack(rows)).save(f, quality=88)
        print(f)

    def stills(self):
        out = ROOT / self.o.out / "stills"
        out.mkdir(parents=True, exist_ok=True)
        for d in self.d["stills"]:
            if self.o.shots and d["name"] not in self.o.shots:
                continue
            if str(d.get("script", "")).startswith("scene "):
                d["script"] = next(s for s in self.shots if s.name == d["script"][6:]).lines("script")
            s = Shot({"from": d["picture"], **d}, self.fps, self.d.get("settings", []))
            cmd = s.files(out / "scripts")
            # The camera stands still, so what the renderer leaves out in one picture it draws in the next.
            scale = max(self.o.scale, 0.67)
            for x in self.d.get("settings", []) + [f"r_quality {self.o.quality}", f"r_renderscale {scale:g}", "r_autoquality 0", "r_motionblur 0"] + self.o.set:
                cmd += ["--set", x]
            size = self.o.size if self.o.size != "1280x720" else "1920x1080"
            cmd += ["--fps", self.fps, "--size", size, "--from", d["picture"], "--to", d["picture"] + 1, "--warm", self.o.warm, "--quiet", "--out", out / d["name"]]
            t = time.time()
            run(CALM + cmd + ([] if d.get("ui") else ["--no-ui"]))
            (out / d["name"] / "00000.png").rename(out / f"{d['name']}.png")
            (out / d["name"]).rmdir()
            print(out / f"{d['name']}.png", f"{time.time() - t:.0f} s", flush=True)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for what in ("draw", "join", "preview", "stills", "list"):
        a.add_argument("--" + what, action="store_true")
    a.add_argument("--scenes", default="scenes.json")
    a.add_argument("--size", default="1280x720")
    a.add_argument("--scale", type=float, default=0.5, help="r_renderscale: the renderer draws so much of the width and height and scales up over time")
    a.add_argument("--quality", type=int, default=3, help="r_quality")
    a.add_argument("--jobs", type=int, default=2, help="programs that draw at the same time")
    a.add_argument("--part", help="K/N or A-B/N: only this share of the work")
    a.add_argument("--piece", type=int, default=150, help="pictures in one part, about")
    a.add_argument("--warm", type=int, default=16, help="pictures drawn before each part and thrown away")
    a.add_argument("--skip", type=int, default=1, help="draws only each Nth picture")
    a.add_argument("--shots", type=lambda s: s.split(","), help="only these")
    a.add_argument("--set", action="append", default=[], help="a setting more for the game")
    a.add_argument("--out", default="out/trailer")
    o = a.parse_args()
    if o.preview:
        o.size = "320x180" if o.size == "1280x720" else o.size
        o.skip = 3 if o.skip == 1 else o.skip
        o.warm = 1
        o.draw = o.join = True
    f = Film(o)
    if o.list:
        for s, x, y in f.mine():
            print(f"{s.name:12} {s.first / f.fps:6.2f} s  pictures {x}-{y}  {'done' if f.video(s, x, y).exists() else 'to do'}")
        print(f"{f.n} pictures, {f.n / f.fps:.2f} s, {len(f.shots)} shots, {sum(b - a for _, a, b in f.mine())} pictures to draw in {len(f.mine())} parts")
    if o.draw:
        f.draw()
    if o.preview and o.shots:
        f.strips()
    elif o.join:
        f.sheet(f.join())
    if o.stills:
        f.stills()
    if not (o.list or o.draw or o.join or o.stills):
        a.print_help()


if __name__ == "__main__":
    main()
