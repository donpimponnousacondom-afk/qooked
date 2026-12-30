# Development

- [Set up a computer](#set-up-a-computer)
- [Every day](#every-day)
- [Tests](#tests)
- [Everything before a merge](#everything-before-a-merge)
- [The version for Windows](#the-version-for-windows)
- [Playing without a window](#playing-without-a-window)
- [Comparing with the C program](#comparing-with-the-c-program)
- [Shaders and pictures](#shaders-and-pictures)
- [Finding a fault](#finding-a-fault)
- [Adding things](#adding-things)
- [Good manners](#good-manners)

Read [architecture.md](architecture.md) first for the map of the code, and [porting.md](porting.md) before you change anything that comes from Quake. If you have never written Blood, start with its own guide in `.claude/skills/blood/SKILL.md`; it belongs to the version that this project uses. [blood.md](blood.md) lists the traps we fell into.

## Set up a computer

This was tried on Debian 13 and Ubuntu 24.04, on x86-64.

```sh
sudo apt install git curl unzip python3 build-essential clang cmake ninja-build pkg-config

# the Blood compiler, into ~/.blood
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh && sh install.sh
export PATH="$HOME/.blood/bin:$PATH"

git clone https://github.com/donpimponnousacondom-afk/qooked
cd qooked
tools/deps/sdl3.sh          # SDL3 as a static library: two minutes, 300 MB of temporary files
tools/deps/vulkan.sh        # Vulkan headers, shader compiler, validation layer: 15 MB
tools/shaders.sh            # the shaders, into assets/qooked/shaders
tools/get-data.sh           # LibreQuake for playing, into build/id1, beside the program
tools/get-data.sh --dev     # LibreQuake for the tests, and the link `data`
tools/get-skies.sh          # if you like: four photographed skies, 20 MB
```

`tools/deps/all.sh check` runs all of these scripts and fetches what the [checks](#everything-before-a-merge) need besides. `workspace.blood` names the version of Blood, and `blood` fetches it if yours is another one. The scripts check every download against a SHA-256 and install nothing outside of the checkout and `~/.cache/qooked`, where the data for the tests lie. `tools/deps/sdl3.sh` uses `apt` to fetch the headers of X11, Wayland, PipeWire and others; on a system without `apt` build SDL 3.4.22 as a static library yourself and put it into `pkg/plat/.deps/sdl3` in the same way.

The version for Windows is built on Linux as well, [see below](#the-version-for-windows).

Then build and play:

```sh
blood build qooked.main --release -o build/qooked
build/qooked
```

Settings and saved games of this program are in `build/player`. For a second player, or a trial that shall not touch them, there is `-savedir FOLDER`; our own scripts use it too.

If you share the computer with others, or run several builds at once, put `tools/heavy` in front of every build and test. [Good manners](#good-manners) says why.

## Every day

| Command | |
|---|---|
| `blood check` | types of everything, a few seconds at first and then a fraction of one |
| `blood check pkg/sv` | of one package |
| `blood test pkg/sv` | the tests of a package |
| `blood test pkg/sv -k monster` | those with "monster" in the name |
| `blood build qooked.main -o build/qooked` | the game, built fast for trying things |
| `blood build qooked.main --release -o build/qooked` | the game as players get it |
| `tools/shaders.sh` | after a change in `pkg/render/shaders` |
| `tools/ci/discard.sh` | after a change in `tools/shaders.sh`: does it still refuse what takes AMD's driver down? |
| `blood lint pkg/sv` | hints; not all of them fit a port of C |

Run commands from the top folder of the checkout, one Blood command at a time in each checkout. For a second branch use `git worktree`, and `cp -rl` for the folders `.deps` (Blood refuses links in the paths of C libraries).

> **A rebuild can link old code.** Blood 0.0.22 has a bug ([#2519](https://github.com/anomalyco/blood/issues/2519)): after some small changes the program still does what it did before. If an edit seems to have no effect, and before you believe any result that matters, compile everything anew: `BLOOD_QUERY_V2_COLD=1 blood build ...`. It takes about 10 seconds.

## Tests

Tests live beside the code in files that end in `_tests.blood`. They run in groups:

```sh
tools/ci/tests.sh --list       # which packages are in which group
tools/ci/tests.sh server       # one group, compiled anew. Several names run one after the other
```

- They read the game data through the link `data`. A missing file fails a test; it never skips it.
- `pkg/sv` and `pkg/cl` play whole games. Without `--release` they take minutes.
- `pkg/gpu` and `pkg/render` need a Vulkan 1.3 driver. Without a graphics card Mesa's lavapipe does it, also with ray queries: `sudo apt install mesa-vulkan-drivers`, then `export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json` (on Ubuntu the file may be called `lvp_icd.x86_64.json`).
- `--show-output` prints what a test prints, `--slowest 10` tells where the time goes.
- Some documents are tested too: every setting and default in `docs/playing.md` is compared with the code, and so are the traps in `docs/blood.md`.

What makes a good test here: real files, real maps, broken input, and numbers that came out of the C program.

Larger checks play whole games. `tools/check.sh` runs all of them except the last; run one alone when your change touches what it looks at.

| | |
|---|---|
| `tools/parity/check.py build/headless` | nine games and every map [against the C program](#comparing-with-the-c-program): ten seconds |
| `DATA=~/.cache/qooked/librequake/full tools/mpcheck.sh` | network games between Qooked and QuakeSpasm, also over bad lines and against attackers: five minutes with `JOBS=8` ([multiplayer.md](multiplayer.md)). A busy computer does not make them fail: whatever goes wrong has a reason |
| `tools/play-check.sh OUT` | starts the real program on a private display and plays it with real keys: menu, shooting, saving, the console, window sizes, a network game. Look at the pictures in the folder `OUT`. More parts have names, for example `late`: a window manager that takes two seconds for each answer. Needs Xvfb, xdotool, openbox, ffmpeg and lavapipe |
| `tools/release/own-folder.sh GAME OUT` | plays whole sessions with an unpacked release under `strace`, and fails if the game, the server or a script writes anywhere but into its own folder. `tools/windows/own-folder.sh` does it for the Windows program with Wine. Run them when you add a library, a file that the game writes, or a script for players |
| `build/soak --campaign` | goes from the first hall to the end of the last episode and writes a table: two minutes |
| `build/soak --minutes 60` | a player who presses keys at random, for an hour of game time on each map: does it crash, hang or eat memory? That takes half a minute a map. `--map lq_e1m1` plays only one |

`soak` is a program of its own: `blood build qooked.soak.main --release -o build/soak`. The top of `app/src/soak.blood` lists what else it can do.

## Everything before a merge

GitHub compiles and tests nothing here: whoever wants to bring a change into `main` runs all checks on a computer of his own, and says in the pull request what they said. One command does it:

```sh
tools/check.sh                      # all of it, side by side. Exit code 0 only if everything is good
tools/check.sh --list               # the parts, and what each of them looks at
tools/check.sh types test           # some parts: `test` means all whose name begins so
tools/check.sh --do keys-mode       # one part alone, right here, with everything that it says, when its program is built already
```

It writes one line for each part, with its time:

```
ok       parity             9 s
ok       network-1        150 s
WRONG    test-front        18 s   exit code 1, see out/check/test-front.log
```

- **What is missing on your computer** it says before anything runs, with the package of Debian that has it. `tools/deps/all.sh check` fetches what no package has.
- **The logs of the parts that went wrong** are in `out/check`, and what the parts keep: pictures of the game above all. Look at them, also when all is good.
- **`-j 2`** runs two parts at a time. Without it there are as many as a third of your processors, and one for every 4 GB of free memory. With 12 threads everything takes about ten minutes. On a computer that others use too: `CAP_MB=12000 CAP_TASKS=2000 tools/heavy tools/check.sh -j 2`.
- **The version for Windows** is built as well, and the parts that begin with `wine` [play it](#the-version-for-windows). Without Wine: `tools/check.sh -x wine`, and say so in the pull request.
- **Nothing gets lost.** The names of the tests, of the plays with real keys, of the trials with Wine and of the network games come from the scripts that run them, so a new one is in a part by itself.
- **Everything is compiled anew**, each part for itself, because of the bug above.
- **`music`** runs only by name: `tools/check.sh music`, after a change in `tools/music` or `assets/qooked/music`. It needs Rust and fetches its packages from crates.io.

The parts are in `tools/ci/parts.sh`: one line for what a part needs and one function for what it does. A check that has gone blind looks like a good one. So `tools/ci/spoil.sh` plants a fault for each kind of part and wants to see it turn red. Run it when you change a part.

A computer without network can do all this too. Run `tools/deps/all.sh` on one that has it, and copy the checkout with its folders `.deps`.

## The version for Windows

It is compiled on Linux. Blood makes code for Windows (`--target windows-x64`), the headers and libraries come from mingw-w64, and LLVM links it:

```sh
sudo apt install clang lld mingw-w64-x86-64-dev gcc-mingw-w64-x86-64-posix wine64 xvfb
tools/windows/build.sh                                       # dist/qooked.exe and dist/SDL3.dll, in half a minute
export QOOKED_DATA=~/.cache/qooked/librequake/full
tools/windows/wine.sh 60 dist/qooked.exe -window             # starts it for a minute with Wine, on a screen that nobody sees
```

`tools/windows/try.sh ZIP OUT` plays from the finished zip, as [make.sh](releasing.md) makes it, or from the unpacked folder: real keys, the menu, saved games, two games side by side, a server, and the messages when something is missing. It keeps pictures of everything. Each of its parts is also a part of `tools/check.sh`. Wine is not Windows, though, and the top of that script lists what does not show in it. For whoever has a computer with Windows, `tools/release/windows/try.ps1` does the same there, and more.

The tests of the source code run on Linux only.

## Playing without a window

`qooked.headless.main` is the whole game on a terminal. It plays as fast as it can:

```sh
blood build qooked.headless.main --release -o build/headless
build/headless --map lq_e1m1 --frames 720                    # ten seconds of game time
build/headless --demo demo1 --frames 100000 --quiet
build/headless --map start --script my.txt --trace trace.txt
build/headless --demo demo1 --frames 720 --pcm sound.f32      # what the player hears
```

A script has lines `frame command`, for example `72 impulse 7` and `80 +attack`. The first lines of `app/src/headless.blood` list all options. It plays the game data as they are, because the comparison with C needs that; `--own assets/qooked` adds Qooked's own files, the chainsaw above all.

A server on a terminal, which also needs no window: `build/qooked -dedicated 4 +map lqdm1`. Type `status`, `say hello` or `quit`.

If you start `build/qooked` from a script on a desktop, take the display away (`env -u DISPLAY -u WAYLAND_DISPLAY`). Otherwise a message such as "no game data" opens a small window that waits for a click.

## Comparing with the C program

[parity.md](parity.md) explains the method. The results of the C program are part of the repository, so the check needs nothing else:

```sh
blood build qooked.headless.main --release -o build/headless
tools/parity/check.py build/headless      # nine games and 54 maps, about ten seconds
```

It must say that everything is the same. **Run it after every change in `q`, `model`, `progs`, `sv`, `cl` or `host`.** If a difference is wanted, say so in `docs/parity.md` and in the commit.

For more you need the C program itself, exactly this version:

```sh
sudo apt install libgl-dev     # headers only, nothing is drawn
tools/deps/quakespasm.sh       # into .deps/quakespasm
tools/parity/build.sh
tools/parity/beside.sh build/beside random 1 400     # random play on every map, in both programs: under a minute
```

Whole network games, with players and servers of both programs in one game:

```sh
export DATA=~/.cache/qooked/librequake/full
tools/mpcheck.sh --list                              # the names of the games
tools/mpcheck.sh mix saw                             # some of them; all of them without a name
PART=2/4 tools/mpcheck.sh                            # the second quarter of them all
```

And for single parts:

| | |
|---|---|
| `OUT=$PWD/build/vmref tools/vmref/build.sh .deps/quakespasm/Quake` | the QuakeC machine of C, which the tests of `pkg/progs` have their numbers from. `build/vmref/vmref_gcc data/progs.dat fuzz 200` runs 200 random programs, the head of `tools/vmref/main.c` lists the rest. With `bench` behind it the script measures the speed of both. |
| `tools/parity/world/build.sh .deps/quakespasm/Quake build/world $PWD/data/maps/start` | physics and walking monsters of a map; the tests `world_ref_tests` and `world_odd_tests` of `pkg/sv` hold the same numbers |
| `tools/netcheck/run .deps/quakespasm/Quake` | network messages, in both directions |

## Shaders and pictures

[rendering.md](rendering.md) describes the passes and the conventions. `shot` draws single pictures into files, without a window and without a graphics card if need be:

```sh
tools/shaders.sh
blood build shot.main -o build/shot
build/shot --map lq_e1m1 --at "177 -471 217" --angles "26 269 0" --frames 32 --out out/fight.png
build/shot --help
```

`film` plays a map or a demo and writes every picture and the sound, for looking at movement:

```sh
blood build qooked.film.main --release -o build/film
build/film --map start --frames 120 --size 640x360 --out out/film --wav out/film.wav
ffmpeg -framerate 60 -i out/film/%05d.png -i out/film.wav -pix_fmt yuv420p film.mp4
```

[film.md](film.md) shows how to stage a scene for it: a camera that flies, monsters that follow a script, and the trailer.

Look at the pictures at full size before you call something good. `--validate` turns on the validation layer; a single message from it counts as a failure.

## Finding a fault

- `qooked.log` has the text of the console, and what a player would otherwise have to be asked: [architecture.md](architecture.md#the-log) says what stands where. `developer 1` in the console prints what usually stays silent.
- `edicts` lists all entities of the server, `edict 12` shows one with all its fields, `profile` which QuakeC functions take the time.
- `r_debug 1` to `24` show one image of the renderer instead of the picture; the list is in [rendering.md](rendering.md). `build/shot --speeds` prints the milliseconds of each pass.
- **Different from C, but where?** `tools/parity/compare.py` shows the first line that differs. `build/headless` with `--dump 512` prints every field of every entity in that frame, and [parity.md](parity.md) shows how to compare them with those of C. The file `calls` of the golden games tells in which order C worked inside the frame.
- `blood build ... --dev --symbols` keeps names and line numbers for `gdb` and `perf`. `ASAN_OPTIONS=detect_leaks=0 blood test pkg/gpu --asan` finds bad memory in the C parts (without the variable it also counts what the graphics driver forgets to give back).
- **The graphics card gives up** (`The graphics card is lost: vkWaitSemaphores: ...` in the log): the lines after it name the pass that the card was busy with. For the single command start with `-trail`. Then every command writes a number into memory when it begins and when it is done, and the log shows those around the place where the card stopped, with what the driver itself has to say (`VK_AMD_buffer_marker` with `VK_AMD_device_coherent_memory`, `VK_NV_device_diagnostic_checkpoints`, `VK_EXT_device_fault`). The markers of AMD are there in Mesa's drivers and in those for Windows. They keep the commands apart from each other, so the game gets slower, and a fault that needs two of them at once may stay away.
- **Try what happens after that** without such a card: `build/qooked --lose 20 +map start` pretends that it gives up after 20 seconds. `20+6` keeps the driver away for six more seconds, `20,30,40` does it three times, `20+hang` never comes back from closing the card, `20+crash` takes the program down. `tools/play-check.sh OUT lost hang` goes through these cases.
- When Blood stops a program it names the place, in release builds too: `blood trap: bounds_check in sv:sv.walk_move at pkg/sv/src/move.blood:120: index 7 out of bounds for len 3`. That is a mistake of ours, never of the player: a broken file must give a message instead.

## Adding things

**A setting (cvar)**

1. A new name in `enum Cv` and a row at the same place in `cvar_defs()`, both in `pkg/q/src/cvar.blood`. The row has the console name, the default, whether it is saved, and whether players are told about a change.
2. Read it with `cx.cv.f(.MyName)`, `.i()` or `.on()`.
3. If players should see it: a row in `pkg/ui/src/menu_rows.blood` with one sentence of help.
4. A line in `docs/playing.md`. A test compares name and default, and wants every row of the menu there.

**A console command**

1. A line `name|help` in `pkg/q/src/cmdnames.blood`, in alphabetical order. Completion, `cmdlist` and `apropos` use it.
2. The code where it belongs: a `match` arm in `pkg/host/src/commands.blood`, or in `command` of `ui`, `cl`, `snd` or `sv.console_command`. The first who knows the name wins.

**A function that QuakeC can call (builtin)**

1. A number in the `match` of `call_builtin` in `pkg/sv/src/builtins.blood`. Take the number that other engines use, if there is one.
2. The function `pf_name` beside the others: read parameters with `sv.vm.gf(progs.OFS_PARM0)` and its neighbours, write the result to `progs.OFS_RETURN`.
3. A test in `builtins_tests.blood`, also with entity 0, with a text that is too long, with numbers like NaN.

**A rule of ULTRAQOOKED**

1. On the server `sv.ultraqooked` says that the running game is ULTRAQOOKED. Ask it where the normal rule stands. `spawn_server` in `pkg/sv/src/main.blood` sets it from the setting `ultraqooked`, as it does with `skill`; the setting itself says only what the next map will be. QuakeC reads the setting with `cvar("ultraqooked")`: once, in `worldspawn`, where both are still the same.
2. The client knows it as `c.st.ultraqooked`, in network games and demos too: before the `svc_cdtrack` of every map the server sends the line `//ultraqooked 1` (`q.ULTRAQOOKED`) with `svc_stufftext`. A saved game has the same line at its end.
3. The normal game stays as it is, to the byte. Tests in `pkg/sv/src/ultraqooked_tests.blood` compare what clients are told and what is saved, `tools/parity/check.py` the rest.
4. How players move there is in `pkg/sv/src/ultra.blood`, how they see it in `pkg/cl/src/ultra.blood`, and what they hear of their own speed in `pkg/cl/src/rush.blood`. Constants with a name and a reason stand at the top of each.
5. Say in `docs/playing.md` what is different.

**A song of ULTRAQOOKED**

1. The file `assets/qooked/music/ID.ogg`: Ogg Vorbis, 48 kHz, stereo, whose last sample leads into the first. The mixer joins the two without a gap.
2. A variant, its title and its place in one of the tables: all of it is in `pkg/q/src/songs.blood`. The tests beside it say if two maps that follow each other would have the same song.
3. Who made it, and its licence, in `assets/qooked/CREDITS`. The scripts in `tools/release` refuse to pack a version that lacks a song of the table.

**A pass of the renderer**

1. A struct in a file of its own in `pkg/render/src` with `new` (pipelines), `resize` (images with the size of the picture) and `run`.
2. Shaders in `pkg/render/shaders` whose names start with that of the pass.
3. Images that others read: a handle in `Images` (`types.blood`) and in `common.glsl`, in the same place.
4. The call in `Renderer.frame`, with `gpu.Vk.mark()` after it so that its time is measured.
5. A setting that turns it off, a test that reads pixels back, a few lines in `docs/rendering.md`.

**QuakeC**

The game code is in `qc/`, LibreQuake's with our chainsaw, room for a party in coop, and a few repairs. `tools/assets/build_progs.sh` compiles it to `assets/qooked/progs.dat` with FTEQCC, which it fetches. Commit both together: `tools/check.sh quakec` compiles it again and compares. Mark every change to a file of LibreQuake with `// QOOKED`.

## Good manners

[AGENTS.md](../AGENTS.md) has the rules for everyone who works here, people and programs. Why they exist: on 24 December 2026 one command of a package manager started 838 `git` processes and froze the computer this project is built on. In short:

- `tools/heavy COMMAND` for builds, tests and renders. It waits for free memory and lets three run at once, counted over all terminals.
- `tools/capped COMMAND` for anything whose size you cannot predict. It holds the command to 6 GB and 600 processes and ends everything the command leaves behind. It needs systemd and `sudo` without a password; without them `tools/heavy` still works, only without that limit.
- Scratch files belong on the disk, not in `/tmp`, if yours is in memory. Delete them when you are done.
- Stop what you started, by its process number, and nothing else.

For everything that goes into the repository:

- Small commits with a message that says what changed and why. `tools/check.sh` is green before you push.
- No file of the original Quake, nothing from DOOM, no code under GPL-2.0-only. What comes from somewhere else is named in the file and in [CREDITS.md](../CREDITS.md).
- Comments say why, not what. Text is short, friendly English.
- `docs/` belongs to the change: if a command, a setting or a file name changes, change it there too.
