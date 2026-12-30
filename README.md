<img src="assets/icon.svg" width="96" height="96" alt="The letter Q, its tail is a chainsaw">

# Qooked

Qooked is Quake, the shooter from 1996, ported to the programming language [Blood](https://blood-lang.org). It plays like the original, its light is ray traced, and you carry a chainsaw.

![The player holds a chainsaw in a dark control room. Runes glow on its bar, its two exhaust pipes are red hot, and a guard bleeds in front of it.](docs/images/chainsaw.jpg)

| | |
|---|---|
| ![A grenade explodes beside a dome of red glass under a starry sky, sparks fly in all directions.](docs/images/arena.jpg)<br>The grenade of an ogre goes off among knights. | ![A hall full of bright windows, guards fall, others shoot back, and the shotgun fires.](docs/images/fight.jpg)<br>The first level. The water on the floor mirrors the windows. |
| ![A giant of black rock and fire rises from a pool of lava with one arm raised.](docs/images/boss.jpg)<br>The first boss. Lava is a lamp too, it fills this hall with red light. | ![A castle wall in the moonlight with a sharp shadow on the tower.](docs/images/castle.jpg)<br>One of the skies in the menu. Its moon lights the castle. |
| ![A shadow with legs, body and a raised saw falls on a wall of pale marble. In front of it is the chainsaw itself.](docs/images/shadow.jpg)<br>Your own shadow in the light of the moon. | ![A monster seen from behind on dark tiles between white walls, the chainsaw is right at its back.](docs/images/behind.jpg)<br>This one has not heard the chainsaw yet. |

These are pictures of the game, drawn by a graphics card with the quality "insane". The [trailer](https://github.com/donpimponnousacondom-afk/qooked/releases/download/v0.1.0/qooked-trailer.mp4) shows it in motion (58 seconds, 87 MB).

## ULTRAQOOKED

1996 is too slow for you? ULTRAQOOKED is a second mode, alone or with others. The normal game stays as it was.

| | |
|---|---|
| [![The word ULTRAQOOKED in burning letters with a saw chain through them. Behind it somebody flies over a pool, and a counter shows 806 units a second.](docs/images/ultraqooked.jpg)](https://github.com/donpimponnousacondom-afk/qooked/releases/download/v0.3.0-alpha.7/ULTRAQOOKED-trailer.mp4)<br>Click for the trailer (56 seconds, 189 MB). | ![A shambler with lightning between its raised hands, the running chainsaw is already at its belly. The counter shows 638.](docs/images/shambler.jpg)<br>A shambler has a visitor at 638 units a second. Quake runs at 320. |

- **Half as fast again** as Quake, and that is only the start: hold jump, and every hop is faster than the last.
- **Nothing in the way:** no stair, no beam and no door frame stops you.
- **A wide view,** wind in your ears, and a counter that shows how fast you are.
- **Nine pieces of electro and techno,** made for this mode.

It is the red line in the menu below New Game, and the row "Mode" for games with others. [How it plays](docs/playing.md#ultraqooked). It is in the [latest release](https://github.com/donpimponnousacondom-afk/qooked/releases/latest), for Windows 11 and Linux.

## Play it

1. Open the [latest release](https://github.com/donpimponnousacondom-afk/qooked/releases/latest) and download one file under "Assets". It holds the program and [LibreQuake](https://github.com/lavenderdotpet/LibreQuake), a free game with its own maps, monsters and music.
   - **Windows 11:** the one that ends in `-windows-x64.zip`
   - **Linux:** the one that ends in `-linux-x86_64-librequake.tar.gz`
2. Unpack all of it into one folder and start `qooked.exe`, on Linux `./qooked`. There is nothing to install, and everything that the game writes stays in this folder: delete it, and Qooked is gone. Windows warns you, because the program is not signed: click "More info", then "Run anyway".
3. Choose Solo, New Game, or the red line ULTRAQOOKED. (With the data of the original, Solo is called Single Player.)

**You own Quake?** On Linux take the smaller file without LibreQuake. Qooked finds the Quake of Steam by itself. For any other copy, name the folder that holds `id1`:

```sh
./qooked -basedir ~/games/quake
```

For now every version is an alpha, made for testing, so expect faults. The commands in these documents are those for Linux; [what differs on Windows](docs/playing.md#the-alpha-for-windows).

The [guide for players](docs/playing.md) explains the settings, network games, saved games and mods.

## Controls

| Key | |
|---|---|
| W A S D, mouse | walk, look |
| left mouse button | attack |
| space | jump |
| 1 | chainsaw, and again for the axe |
| 2 to 8, mouse wheel | the other weapons |
| F6, F9 | quick save, quick load |
| F1 | the manual: your keys as you have set them, the mode ULTRAQOOKED, playing together |
| F12 | picture of the screen |
| ` (left of 1) | console |
| Alt+Enter | whole screen or window |
| Esc | menu, where you can change all of this |

These are the keys that LibreQuake sets. The original has keys of its own: Ctrl attacks, the arrow keys walk.

## What is special

- **The rules of 1996.** Given the same input, the game does the same as QuakeSpasm, a well kept C version of Quake, down to the last bit.
- **Light from its source.** Torches, lava, explosions and the sky light the room with traced rays: soft shadows, your own among them, light that bounces, mirrors in water and metal.
- **The old textures as real materials.** Qooked works out relief, roughness and metal from Quake's 256 colours when a map loads, so you need no pack of new textures.
- **It also runs without ray tracing.** Then the light comes from the maps as in 1996, with the same materials, sky, fog and effects.
- **HDR.** On a screen and desktop that can show it, lava and explosions are brighter than white.
- **A chainsaw.** You have it from the start, next to the axe. [This page](docs/chainsaw.md) tells what it can do.
- **Rooms you can hear.** Halls echo, tunnels boom, and under water everything sounds dull.
- **Network games** for up to 16 players, together or against each other, also with QuakeSpasm at the other end, and a server that needs no window.
- **Almost all of it is Blood:** about 73,000 lines, more than a third of them tests. C appears in two places, where the program talks to SDL and to Vulkan. [What the port says about the language](docs/blood.md) is a result of its own.

## What your computer needs

- a 64-bit PC with Linux and glibc 2.31 or newer: Debian 11, Ubuntu 20.04, Fedora 32 or anything later
- a graphics card that knows Vulkan 1.3, with a driver from 2023 or later
- for the full picture: ray queries, which NVIDIA RTX, AMD Radeon RX 6000, Intel Arc and newer cards have ([list of cards](docs/hardware.md))

The first time you play, Qooked measures for some seconds and picks a quality that your card can keep up with. At 1920 x 1080 an NVIDIA L4, a small card for servers, draws single views in 5 milliseconds with the quality "high" and in 7 to 10 with "ultra" ([more numbers](docs/hardware.md#measured-on-a-real-card)). How fast the game is on a desktop, nobody has measured yet. We aim at 60 frames per second on a GeForce RTX 3060 or Radeon RX 6700 XT. Windows is on the [roadmap](docs/roadmap.md).

## How close it is to the original

Our yardstick is [QuakeSpasm](https://github.com/sezero/quakespasm). Its code and ours run without a window, get the same input and write down in every frame what the server knows and what the player sees and hears. Nine games with 18,800 frames, the start of all 54 maps of LibreQuake and random play on each of them come out equal, and every change is tested against that. In a few small places Qooked differs on purpose: particles roll random numbers of their own, and when a map starts, the sparks of the old one are gone and the eye is in its place at once. [docs/parity.md](docs/parity.md) lists them, explains how the comparison works and how to repeat it.

What you notice as different is the picture, the echo of rooms, the chainsaw, and the rhythm above 72 frames per second, where the picture runs faster than the world, as in vkQuake.

## Build it

On Debian 13 or Ubuntu 24.04. [Development](docs/development.md) has the details, also for other systems.

```sh
sudo apt install git curl unzip build-essential clang cmake ninja-build pkg-config
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh && sh install.sh
export PATH="$HOME/.blood/bin:$PATH"

git clone https://github.com/donpimponnousacondom-afk/qooked
cd qooked
tools/deps/sdl3.sh        # builds SDL3, about two minutes
tools/shaders.sh          # compiles the shaders, fetches the tools for it
tools/get-data.sh         # fetches LibreQuake into build/id1
blood build qooked.main --release -o build/qooked
build/qooked
```

## Documents

| | |
|---|---|
| [Playing](docs/playing.md) | game data, controls, every setting, network games, mods |
| [The chainsaw](docs/chainsaw.md) | what it does, its settings, how to use it in a mod |
| [Architecture](docs/architecture.md) | how the parts fit together, and a frame from the key to the picture |
| [Development](docs/development.md) | set up, build, test, debug, add things |
| [Hardware](docs/hardware.md) | which graphics cards it runs on, and what it asks of them |
| [Rendering](docs/rendering.md) | how the picture is made |
| [Films](docs/film.md) | how a scene is staged and filmed, and the trailer made |
| [Parity](docs/parity.md) | how Qooked is compared with the C program |
| [Multiplayer](docs/multiplayer.md) | how network games are tested, and what differs from QuakeSpasm |
| [Porting](docs/porting.md) | rules for turning Quake's C into Blood |
| [Blood](docs/blood.md) | what this port says about the language |
| [Roadmap](docs/roadmap.md) | what is done, what comes next, what does not |
| [Releasing](docs/releasing.md) | how a version is made and checked |
| [Changelog](CHANGELOG.md), [Credits](CREDITS.md) | what changed, and whose work this is |
| [Contributing](CONTRIBUTING.md), [Security](SECURITY.md) | how to help, how to report a hole |

## Status

Qooked is young. AI agents wrote it, the game on 24 December 2026 and ULTRAQOOKED on the day after, and nobody has played it for long. The whole game is there. What we know to be missing or untested:

- **Two real graphics cards have drawn it so far,** an NVIDIA L4 and an RTX PRO 6000, both made for servers and without a screen. Nobody has played it on a real card yet, and AMD and Intel are untested. We wrote it with Mesa's lavapipe, a Vulkan driver for the CPU. If your card shows something odd, please [tell us](https://github.com/donpimponnousacondom-afk/qooked/issues).
- HDR output, gamepads and Wayland have only been tried with stand-ins, and network games only inside one computer.
- Ears have heard the trailers and a few samples. All other sounds and songs have only been measured.
- We only have free data. The original Quake and its mission packs should work, but we could not try them.
- No QuakeWorld, no replacement textures, no music as mp3 or flac.

The [roadmap](docs/roadmap.md) has the full list.

## Credits and licence

Qooked derives from the source code of Quake, copyright (C) 1996-1997 Id Software, Inc., and of QuakeSpasm by its many authors. It is free software under the GNU General Public License, version 2 or (at your option) any later version, see [LICENSE](LICENSE). Quake is a trademark of its owner; this project has no connection to id Software. [CREDITS.md](CREDITS.md) names everything we build on.

Created in [T3 Code](https://t3.codes).
