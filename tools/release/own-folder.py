#!/usr/bin/env python3
"""What did a program that ran under strace write, and where? own-folder.sh uses it.

    own-folder.py FOLDER LOGS       LOGS is the folder with what `strace -ff -y -o LOGS/pid` left: pid.NUMBER, one for each thread

Prints every path that was opened for writing, made, renamed, changed or removed outside of FOLDER, and all inside of it. Ends with 1 if
there is one outside. An attempt that failed counts like any other. Devices, /proc and $XDG_RUNTIME_DIR do not count: they are the system's,
and in the last one are the sockets of screen and sound. It lies in memory and is gone when the player logs out.

strace has to run in the folder that this runs in, with -e trace=%file,fchdir,clone,clone3,fork,vfork,io_uring_setup"""
import collections
import os
import re
import sys

folder = os.path.realpath(sys.argv[1])
runtime = os.path.realpath(os.environ.get("XDG_RUNTIME_DIR") or "/run/user/%d" % os.getuid())
logs = {int(name.split(".")[1]): os.path.join(sys.argv[2], name) for name in os.listdir(sys.argv[2]) if name.startswith("pid.")}
# A thread can end in the middle of a call.
CALL = re.compile(r"^(\w+)\((.*?)(?:\) += (-?\d+|\?)(.*)| <unfinished \.\.\.>)$")
TEXT = re.compile(r'"(?:[^"\\]|\\.)*"')
# Every one of these changes the names that it is given.
CHANGES = {"creat", "mkdir", "mkdirat", "mknod", "mknodat", "rename", "renameat", "renameat2", "unlink", "unlinkat", "rmdir", "link", "linkat",
           "symlink", "symlinkat", "truncate", "chmod", "fchmodat", "fchmodat2", "chown", "lchown", "fchownat", "utime", "utimes", "utimensat",
           "futimesat", "setxattr", "lsetxattr", "removexattr", "lremovexattr", "setxattrat", "removexattrat", "mount", "umount2", "swapon", "acct"}
FOR_WRITING = re.compile(r"O_(WRONLY|RDWR|CREAT|TRUNC|APPEND|TMPFILE)")
SYSTEM = re.compile(r"^/(dev(?!/shm/)|proc)(/|$)")

inside, outside = set(), collections.defaultdict(collections.Counter)


def names(args, here):
    """The files that a call names, `here` being the folder that the process is in. With -y the folder that a name counts from stands before it
    if the call has one: AT_FDCWD</home/player>, "x"."""
    out, base = [], here
    for part in re.finditer(r'(?:AT_FDCWD|-?\d+)<([^>]*)>|"((?:[^"\\]|\\.)*)"', args):
        if part.group(1) is not None:
            base = part.group(1)
        else:
            text = part.group(2).encode().decode("unicode_escape").encode("latin-1").decode("utf-8", "replace")
            out.append(os.path.join(base, text))
    return out


def note(path, what):
    # The folder that a name lies in may be a link. The name itself is what was made or removed.
    head, tail = os.path.split(os.path.normpath(path))
    path = os.path.join(os.path.realpath(head), tail)
    if SYSTEM.match(path) or path == runtime or path.startswith(runtime + "/"):
        return
    if path == folder or path.startswith(folder + "/"):
        inside.add(path)
    else:
        outside[path][what] += 1


def read(pid, here):
    """Follows a process, which begins in the folder `here`, and those that it starts."""
    with open(logs.pop(pid), encoding="utf-8", errors="replace") as f:
        for line in f:
            m = CALL.match(line)
            if not m:
                continue
            name, args, result, why = m.group(1), m.group(2), m.group(3) or "?", m.group(4) or ""
            failed = " in vain" if result.startswith("-") else ""
            if name in ("clone", "clone3", "fork", "vfork"):
                if result.isdigit() and int(result) in logs:
                    read(int(result), here)
            elif name == "chdir" and not failed:
                here = names(args, here)[0]
            elif name == "fchdir" and not failed:
                here = re.search("<(.*)>", args).group(1)
            elif name in ("open", "openat", "openat2"):
                if FOR_WRITING.search(TEXT.sub("", args)):
                    note(names(args, here)[0], "opened for writing" + failed)
            elif name.startswith("mkdir") and " EEXIST " in why:
                pass  # it is there, and `mkdir -p` asks for every folder on the way
            elif name in CHANGES:
                # The first name of a link is only what the link says.
                for path in names(args, here)[1 if name.startswith("symlink") else 0:]:
                    note(path, name + failed)
            elif name == "io_uring_setup":
                note("/files that strace cannot see (io_uring)", "used")


if not logs:
    sys.exit("own-folder.py: there are no logs in " + sys.argv[2])
sys.setrecursionlimit(10000)
while logs:
    read(min(logs), os.getcwd())  # the first is the program itself. Another one that nobody has started should not be left
# Memory that is shared with the screen has a name there for a moment.
for path in [p for p in outside if p.startswith("/dev/shm/") and outside[p]["unlink"]]:
    del outside[path]
for path in sorted(outside):
    print(f"OUTSIDE  {path}  ({', '.join(f'{what} {n}' for what, n in sorted(outside[path].items()))})")
print(f"{len(inside)} files and folders written inside, {len(outside)} outside")
for path in sorted(inside):
    print(f"  {os.path.relpath(path, folder)}")
sys.exit(1 if outside else 0)
