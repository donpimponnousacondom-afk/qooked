# Working on Qooked

Qooked is Quake (1996) ported to the [Blood](https://blood-lang.org) language, with ray tracing, HDR and a chainsaw. It has to run on Windows and Linux. These rules are for everyone who works on it, people and agents alike.

## Look after the machine

This comes first because agents have frozen the computer this project is built on. The last time, on 24 December 2026, one command of Blood's package manager turned into 838 `git` processes with 21 GB of memory. You may use idle cores and free memory. You may not leave a mess, or leave work running that nobody is watching.

- Run every build, test suite and render through `tools/heavy`, for example `tools/heavy blood build qooked.main --release -o build/qooked`. It lets three run at once, counted across all agents, and holds new ones back while less than 4 GB of memory is available.
- Run any other command whose size you can't predict through `tools/capped`, for example `tools/capped timeout 120 blood pkg lock`. That goes for package managers, clones, and scripts that others wrote. The system then holds the command to 6 GB of memory and 600 processes, and all such commands together to 10 GB. When the command ends, everything it started ends too. `tools/heavy` does the same.
- Put a time limit on any command that could hang. `timeout` alone stops only the command itself and leaves running what it started, so combine it with `tools/capped`.
- Never clone from a partial clone (one made with `git clone --filter`), and never point `BLOOD_PKG_OFFICIAL_REPO` at one. That is what set off the 838 processes.
- Put scratch files on disk, in your own folder: `/var/tmp/qooked-dev/<your task>/`. Do not use `/tmp`. On the main development machine it is a RAM disk, so every file there takes memory away from the builds.
- Delete your folder when you finish, including clones, screenshots and `.blood` caches (up to 200 MB each). If something in it is worth keeping, say what and why in your report.
- Stop what you start: virtual displays, servers, watchers, background builds. Stop it by its process ID. Never use `pkill` or `killall`: other people and agents share the machine, and their programs have the same names as yours.
- If you start other agents, their use of the machine is your job too. Give them these rules, start only a few at a time, check `free -m` and the running processes while they work, and stop one that runs away.
- If memory runs low and your work is not the cause, start nothing new and say so. Never stop a process you did not start.

To stop everything that runs under the limits at once: `sudo systemctl stop qooked.slice`.

## Build and test on our own machines, never at GitHub

GitHub keeps the source, the pull requests and the releases. It compiles and tests nothing: the owner switched GitHub Actions off on 30 December 2026, after two days with more than 230 runs. Do not switch it on again, do not add or start workflows, and do not rent other computers for builds.

- Both the Linux and the Windows version are compiled here. Blood does it with `--target windows-x64`, together with the headers and libraries of mingw-w64 and LLVM's linker. Wine starts the result, with Mesa's software driver for Vulkan.
- Before a merge somebody runs `tools/check.sh` here: types, tests, the comparison with the C program, network games, real keys in a window, the version for Windows with Wine. [docs/development.md](docs/development.md#everything-before-a-merge) explains it. Say in the pull request what was run and what it said.
- `tools/release/make.sh` builds a release for both systems and tries it. [docs/releasing.md](docs/releasing.md) has the whole way.

## Leave nothing behind on a player's computer

The game, its server and every script in a release write only into the folder that they were unpacked into: the log, settings, saved games, pictures, demos, caches and downloads. They write nothing to `%APPDATA%`, the home folder, the registry or a temporary folder. Whoever deletes the folder has removed everything.

- If the game cannot write into its folder, it says so. It does not choose another place by itself.
- Never tell a player to look for a file outside of that folder.
- Versions up to 0.3.0 alpha 10 wrote to `%APPDATA%\qooked` and `~/.local/share/qooked`. Since then the first start copies the player's files from there. Nothing may write there again; game data may still be read there.
- Before a release run `tools/release/own-folder.sh` and `tools/windows/own-folder.sh`. They play it and list every file that was written elsewhere.

## Before you write Blood

Blood is weeks old and changes almost daily, so what you remember about it is probably wrong or missing. Read `.claude/skills/blood/SKILL.md` first. It is the copy that shipped with the compiler version this project uses.

## Where code and content may come from

- The project is licensed GPL-2.0-or-later, because it derives from the Quake source code that id Software released under those terms. Porting from that code is what this project does.
- Do not copy code from projects that are GPL-2.0-only, such as BOOM (DOOM in Blood). You may read them to learn how something was solved.
- Never commit Quake's commercial game data, or art and sound taken from DOOM. The free game data is [LibreQuake](https://github.com/lavenderdotpet/LibreQuake).
- Credit everything that comes from somewhere else, with its source and licence.
