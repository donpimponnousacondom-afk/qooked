# Playing Qooked

    qooked                              the title, with its menu
    qooked +map lq_e1m1                 straight into a level
    qooked -dedicated 8 +map start      a server on the terminal
    qooked --help                       all options

It needs Vulkan 1.3. A graphics card without ray tracing plays too, with the light maps of the original.

## Game data

Qooked needs a folder that holds `id1` with `pak0.pak`. [LibreQuake](https://github.com/lavenderdotpet/LibreQuake) is free. The program looks here, in this order, and says where it looked when it finds nothing:

1. `-basedir DIR`, then `QOOKED_DATA`. Both are orders: if there is no game, it does not look anywhere else.
2. Beside the program, and in `share/qooked` next to its `bin`.
3. `~/.local/share/qooked` (`$XDG_DATA_HOME/qooked`), `/usr/share/qooked`, `/usr/share/games/quake`.
4. Quake from Steam: the version of 1996 and the one of 2021, also in Flatpak and Snap.

Capital letters in the names do not matter. Mods are folders beside `id1`: `-game NAME`, or `game NAME` in the console.

Qooked's own files (the chainsaw, the shaders) lie over `id1` in every game, and the files of a mod lie over them. The program finds them in `qooked.game` or `assets/qooked` beside itself, in `share/qooked/assets` next to its `bin`, or where `QOOKED_ASSETS` says.

## Your files

Everything that the program writes goes to `~/.local/share/qooked/id1`, or the name of the mod instead of `id1`. The folder of the game data is never written to; settings and saved games that another Quake left there can be read.

| file | what |
|---|---|
| `config.cfg` | settings and keys |
| `*.sav`, `*.dem` | saved games, recorded demos |
| `qooked0000.png` | pictures (`screenshot`, F12) |
| `qconsole.log` | the text of the console, with `-condebug` |
| `bench.txt` | the last report of `--bench` |

`history.txt`, the last lines of the console, lies beside these folders, because all games share it. A mod without a `config.cfg` begins with the one of `id1`.

The files of a game are read once, when the program starts or when `game` changes to it. A map, a config file or a demo that somebody puts into the folder later is there in the next start; what the program itself writes is there at once.

## Window

Alt+Enter changes between window and whole screen. A window can be drawn larger by hand; it opens with that size again. The same by console: `vid_width`, `vid_height` and `vid_fullscreen`, then `vid_restart`. `host_maxfps` limits the frame rate exactly, whether `vid_vsync` is on or not. Without focus the game draws 30 pictures a second and is silent; minimised it draws none. A server that others play on goes on at full speed.

`vid_hdr 1` uses HDR when the desktop shows HDR, `vid_hdr 2` always.

## Gamepad

The left stick walks, the right one looks, and the buttons are keys that can be bound. Options, "Mouse and gamepad", has the speeds and dead zones; `joy_deadzone_trigger` (0.2) says how far a trigger must go before it counts, for one that is worn. If a gamepad does nothing, SDL does not know it: put a `gamecontrollerdb.txt` with a line for it into the folder that holds `id1` or into `~/.local/share/qooked`. [This list](https://github.com/mdqinc/SDL_GameControllerDB) has most of them.

## Picture quality

The first start begins with a level that fits the kind of graphics card. In the first seconds of play it measures how long the card needs for a picture and goes down or up until `r_targetfps` (60) is met with a tenth in reserve; then it says what it found on the console and stays there. It measures again only for another card, another version or a window of another size class. Choosing a quality in the menu or by `r_quality` ends that; "auto" in the menu begins it again. A `config.cfg` that sets `r_quality` counts as a choice.

## How fast is it?

    qooked --bench                      demo1, demo2 and demo3, with the settings you play with
    qooked --bench demo1 -fullscreen    one of them on the whole screen

The report tells the average and the slowest hundredth of the pictures, how long the graphics card needed for each part of a picture, and how long the processor worked. It appears in the terminal and in `bench.txt`. Leave the window in view while it runs. During the game `r_speeds 1` shows the same numbers once a second.

## Exit codes

0 fine, 1 the game could not go on, 2 wrong options, 3 no game data. SIGINT and SIGTERM end the game and the server like `quit`: settings are saved.
