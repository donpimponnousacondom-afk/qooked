"""Does the comparison still bite? This puts one fault after the other into copies of the reports of a good game, as a broken program would
have written them, and the judge has to name each. A rule that never finds anything looks just like a game without faults."""
import contextlib
import io
import os
import re
import shutil
import struct

import check


def every(kind, change):
    """Changes the words of every line of this kind. None instead of words takes the line away."""
    def run(lines):
        words = [x.split(" ") for x in lines]
        return [" ".join(w) for w in (change(w) if w[0] == kind else w for w in words) if w is not None]
    return run


def larger(column, number):
    """One number of the line, whole or written as the bits of a f32, gets larger."""
    def run(w):
        real = len(w[column]) == 8
        new = struct.pack(">f", check.f32(w[column]) + number).hex() if real else str(int(w[column]) + number)
        return w[:column] + [new] + w[column + 1:]
    return run


def cut(first, last):
    """Leaves out a part of what a player saw in the middle map, from and to a share of its lines."""
    def run(lines):
        maps = [i for i, x in enumerate(lines) if x.startswith("M ")] + [len(lines)]
        k = len(maps) // 2 - 1
        begin, size = maps[k], maps[k + 1] - maps[k]
        return lines[:begin + int(first * size)] + lines[begin + int(last * size):]
    return run


def talk(times):
    """The first line that somebody said is there so many times."""
    def run(lines):
        i = next(i for i, x in enumerate(lines) if check.TALK.fullmatch(check.plain(x)))
        return lines[:i] + [lines[i]] * times + lines[i + 1:]
    return run


# What is wrong, in which files, how it gets there, and what the judge has to say.
FAULTS = [
    ("players look 3 degrees too far to the left", r"client\d.report", every("E", larger(12, 3.0)), "x angles"),
    ("players stand one unit beside their places", r"client\d.report", every("E", larger(8, 1.0)), "x place"),
    ("health is one too much", r"client\d.report", every("C", larger(3, 1)), "x health"),
    ("a player is not in the messages to the others", r"client[1-9].report", every("E", lambda w: None if w[2] == "1" else w), "x missing"),
    ("scores are wrong", r"client\d.report", every("P", lambda w: w if w[3] == "-" else larger(3, 5)(w)), "x scores"),
    ("a player never hears of the scores", r"client0.report", every("P", lambda w: w if w[3] == "-" else w[:3] + ["0"] + w[4:]), "client0 .* x scores"),
    ("a player hears nothing in a map", r"client0.report", cut(0, 1), "heard nothing"),
    ("a player hears nothing for a while", r"client0.report", cut(0.3, 0.8), "heard nothing"),
    ("a line of talk is lost", r"client0.log", talk(0), "client0 .* did not hear"),
    ("a line of talk comes twice", r"client0.log", talk(2), "client0 .* did not hear .* but"),
]


def unnoticed(folder, judge):
    """The faults that the judge does not notice. He gets a folder and says whether the game in it was good."""
    copy, bad = folder + ".spoiled", []
    for what, files, change, words in FAULTS:
        shutil.rmtree(copy, ignore_errors=True)
        os.mkdir(copy)
        for name in os.listdir(folder):
            if name.endswith((".report", ".log")):
                with open(f"{folder}/{name}", encoding="latin-1") as f:
                    lines = f.read().split("\n")
                if re.fullmatch(files, name):
                    lines = change(lines)
                with open(f"{copy}/{name}", "w", encoding="latin-1") as f:
                    f.write("\n".join(lines))
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            judge(copy)
        if not re.search(words, said.getvalue()):
            bad.append(f"the comparison does not notice it if {what}")
    shutil.rmtree(copy)
    return bad
