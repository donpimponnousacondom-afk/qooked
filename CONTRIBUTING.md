# Contributing

Thank you for looking. The most useful help right now:

- **Play it on a real graphics card** and tell us how it went, good or bad. So far two cards have drawn the picture, both from NVIDIA, made for servers and without a screen. `./qooked --measure -fullscreen` writes a report with most of what we want to know.
- **Play the original Quake with it,** if you own a copy.
- **Listen to it.** The sounds were measured, not heard.
- Take something from the [roadmap](docs/roadmap.md).

## Report a problem

Open an [issue](https://github.com/donpimponnousacondom-afk/qooked/issues/new/choose). Add the file `qooked.log`, or `server.log` if it was a server, from the folder `player` beside the program. If you have started it again since then, it is `qooked.previous.log`. It says what your computer is and what happened; a line that begins with `blood trap:` or `Fault:` is the most important one.

Holes in security do not belong in an issue. [SECURITY.md](SECURITY.md) says where they go.

## Change something

1. Set up your computer as in [docs/development.md](docs/development.md). It also explains how to add a setting, a command or a pass of the renderer.
2. For anything bigger than a fix, open an issue first and say what you have in mind.
3. Make a branch from `main` and keep the change small. One pull request, one thing.
4. Run the checks. Nobody else does it for you: GitHub only keeps the source here.

   ```sh
   tools/check.sh types test-server parity     # while you work: what your change touches
   tools/check.sh                              # before you send it: everything, about ten minutes with 12 threads
   ```

   Put the last lines into your pull request. If your computer cannot do all of it, say what you left out, and we run it.

5. Add a line to [CHANGELOG.md](CHANGELOG.md) if players will notice.

Two rules matter more here than elsewhere:

- **The game must stay the same as in C.** If `tools/parity/check.py` finds a difference, it is a bug, until somebody explains why it is not.
- **Know where things come from.** Qooked is GPL-2.0-or-later. Code under GPL-2.0-only, data of the original Quake, and art or sound from DOOM cannot go in. Name the source and licence of what you bring, in the file and in [CREDITS.md](CREDITS.md).

By sending a change you agree that it is published under the GNU General Public License, version 2 or (at your option) any later version.

AI agents are welcome. They follow [AGENTS.md](AGENTS.md), and whoever sends their work has read it and can answer for it.

Be kind to each other. We are here because a game from 1996 is still fun.
