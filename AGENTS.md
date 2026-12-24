# Working on Qooked

Qooked is Quake (1996) ported to the [Blood](https://blood-lang.org) language, with ray tracing, HDR and a chainsaw. It has to run on Windows and Linux. These rules are for everyone who works on it, people and agents alike.

## Look after the machine

This comes first because agents have frozen the computer this project is built on. You may use every idle core and all the free memory. You may not leave a mess, or leave work running that nobody is watching.

- Run every build, test suite and render through `tools/heavy`, for example `tools/heavy blood build --release`. It lets three run at once, counted across all agents, and holds new ones back while less than 4 GB of memory is available.
- Put scratch files on disk, in your own folder: `/var/tmp/qooked-dev/<your task>/`. Do not use `/tmp`. On the main development machine it is a RAM disk, so every file there takes memory away from the builds.
- Delete your folder when you finish, including clones, screenshots and `.blood` caches (up to 200 MB each). If something in it is worth keeping, say what and why in your report.
- Stop what you start: virtual displays, servers, watchers, background builds. Stop it by its process ID. Never use `pkill` or `killall`: other people and agents share the machine, and their programs have the same names as yours.
- Put a limit on any command that could hang, such as `timeout 120 ...`.
- If you start other agents, their use of the machine is your job too. Give them these rules, check `free -m` and the running processes while they work, and stop one that runs away.
- If memory runs low and your work is not the cause, start nothing new and say so. Never stop a process you did not start.

## Before you write Blood

Blood is weeks old and changes almost daily, so what you remember about it is probably wrong or missing. Read `.claude/skills/blood/SKILL.md` first. It is the copy that shipped with the compiler version this project uses.

## Where code and content may come from

- The project is licensed GPL-2.0-or-later, because it derives from the Quake source code that id Software released under those terms. Porting from that code is what this project does.
- Do not copy code from projects that are GPL-2.0-only, such as BOOM (DOOM in Blood). You may read them to learn how something was solved.
- Never commit Quake's commercial game data, or art and sound taken from DOOM. The free game data is [LibreQuake](https://github.com/lavenderdotpet/LibreQuake).
- Credit everything that comes from somewhere else, with its source and licence.
