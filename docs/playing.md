# Playing Qooked

- [Start](#start)
- [ULTRAQOOKED](#ultraqooked)
- [Game data](#game-data)
- [Controls](#controls)
- [Console](#console)
- [Settings](#settings)
- [Multiplayer](#multiplayer)
- [Saved games, demos and pictures](#saved-games-demos-and-pictures)
- [Mods](#mods)
- [Command line](#command-line)
- [When it does not work](#when-it-does-not-work)

## Start

You need a 64-bit PC with Linux and a graphics card that knows Vulkan 1.3, with a driver from 2023 or later. For the full picture the card has to know ray queries: NVIDIA RTX, AMD Radeon RX 6000, Intel Arc and newer ones do. On others Qooked uses the light that is stored in the maps. [Hardware](hardware.md) has a list of cards. For Windows 11 there is an [alpha](#the-alpha-for-windows).

Take one of the two archives from the [releases](https://github.com/donpimponnousacondom-afk/qooked/releases), unpack it and start the program:

```sh
tar -xf qooked-*-linux-x86_64-librequake.tar.gz
cd qooked-*-linux-x86_64-librequake
./qooked
```

There is nothing to install. Qooked writes only into its own folder, so unpack it where you may write, for example in your home folder. Settings, saved games and pictures are in the folder `player` there ([your files](#saved-games-demos-and-pictures)). To remove Qooked, delete its folder.

Then choose Solo and New Game. The first map is a hall: three gates set the skill, the gates behind them lead to the episodes. The red line below New Game starts the same game as [ULTRAQOOKED](#ultraqooked).

The words of the big menus are pictures of the game data. With the original it says Single Player instead of Solo, Multiplayer instead of Online, and Help instead of Manual. There, Start Game is New Game, and Join Game is Join a Game.

**Manual**, or F1, shows this page in short: your keys as you have set them, the mode ULTRAQOOKED, playing together, and what to do if something is not right. The help pages of the game data follow, as far as they show something.

### A newer version

Unpack it and move the folder `player` from the old version into the new one.

Versions up to 0.3.0-alpha.10 kept your files elsewhere: in `~/.local/share/qooked`, on Windows in `%APPDATA%\qooked`. The first start of a newer one copies settings, saved games, demos and pictures from there, and the console says what it took along. It changes nothing in the old folder and writes nothing there any more. What it does not copy is what you had added yourself: move maps and skies into `player/id1`, and the folders of mods into `player`. The script `remove-old-files.sh`, on Windows `remove-old-files.bat`, deletes the old folder. It shows what is there and asks first.

### The alpha for Windows

It is for trying, and only for Windows 11. Take the file of the [latest release](https://github.com/donpimponnousacondom-afk/qooked/releases/latest) that ends in `-windows-x64.zip`; LibreQuake is inside. Unpack all of it into one folder of your own, not into "Program Files", and start `qooked.exe`. Windows warns you, because the program is not signed: click "More info", then "Run anyway".

This page is written for Linux, but most of it holds for Windows too. What differs:

- There is no terminal: what the program says stands in the [log](#saved-games-demos-and-pictures) only.
- `measure.bat` does what `--measure` does, and opens the folder with the report.
- Qooked writes nothing outside of its folder, but the driver of the graphics card keeps translated shaders in a store of its own, as for every game, and Windows takes notes of every program that runs, for the firewall for example. A program cannot prevent that.
- The processor needs AVX2.
- Of Steam it finds only the usual folders on drive C. For any other copy of Quake use `-basedir`.
- When you let others join your game, the firewall of Windows [has a question](#multiplayer).
- The [roadmap](roadmap.md) says what is missing.

## ULTRAQOOKED

A mode of its own, for playing alone and with others. You run half as fast again as in the normal game, hop through the rooms without losing speed, and no stair stops you. The view is wide, the wind roars past your ears, and nine pieces of electro and techno play instead of the tracks of the game. Monsters and weapons are still those of the normal game.

- **Alone:** Solo, ULTRAQOOKED. The line New Game always starts a normal game.
- **With others:** Online, Start Game, and there the row "Mode". Who starts the game decides for all, and everybody moves this way, whatever program they play with. The wide view, the wind and the songs need Qooked; other programs go on playing the tracks of the maps.
- **In the console:** `ultraqooked 1`, and then for example `map start`. Like `skill` it counts when a map is loaded: a change in the middle of a map waits for the next one, or for `restart`. It is not saved, so after the next start of the program you play the normal game again.

In the lists of saved games these games have a `UQ` in front of the level. A saved game knows its mode, and so do demos: it does not matter what you played before.

### Movement

You run at 480 units a second instead of 320. That is only where it starts:

- **Hold jump.** You leave the floor again the moment you touch it, and no landing costs speed. Every hop makes you a little faster, up to about 950.
- **Strafe for more.** Let go of forward, hold left, and turn the view slowly to the left while you fly; then the same to the right. This is the bunny hopping of Quake and of Counter-Strike 1.6, with twice as much room for the angle. On a long way it takes you past 1000 units a second, and further with a rocket under your feet.
- **Steer in the air.** Forward alone bends the flight to where you look, without making you slower.
- **Stairs do not stop you.** You glide over whatever is no higher than 24 units, on the ground and in the air, and it costs no speed. Slopes do not brake you either, not even when you land on them, and lift you a little.
- **Doors do not stop you.** A door that opens by itself sees you coming and is open when you get there. Where your eyes get through at full speed, your shoulders do too: you slip round the frame of a door or a pillar. In a hop you also duck under a beam. Doors, lifts and trains keep up with you: they move half as fast again as well, and close as much sooner. Lifts and trains that carry a gun keep their old pace. You still have to wait for a door that wants a key, a button or a shot.
- **A late jump counts.** For a tenth of a second after a landing the floor does not brake.

The view is 105 degrees wide and opens by up to 8 more when you are fast. It leans into the curves, and follows steps, edges and beams softly. If that is too much for your stomach, turn "Speed opens view" and "View roll" down to 0 under Options, ULTRAQOOKED.

You also hear how fast you are. Wind sets in above 400 units a second and roars at 1400, every hop and every landing has its own sound, and walls and pillars rush past your left or right ear. The first time you pass 700, 1000 and 1300, you hear that too; get slower than 400, and you can earn it again. In a network game you hear the others hop as well, from where they are.

And you see it. As soon as a hop is faster than running, your speed stands at the bottom right: white at first, orange from 700, red from 1000. The number jumps at every new hundred, and the bar under it is full at 1500. When you stop hopping, it goes away. At the exit of a level it comes back once more, with your highest speed.

![A hop past the pool of a marble temple, at a speed that blurs grass and walls. At the bottom right stands 956 in orange, above a thin bar.](images/hop.jpg)

You can change these under Options, ULTRAQOOKED:

| Setting | Default | |
|---|---|---|
| `ultra_fov` | 105 | field of view in the mode, unless your own `fov` is wider |
| `ultra_fov_speed` | 8 | how many degrees speed adds, 0 keeps the view still |
| `cl_rollangle` | 2 | how far you lean into the curves, in the normal game too |
| `ultra_rush` | 1 | how loud your own speed is, from 0 to 1 |
| `ultra_speed` | 1 | shows your speed while you hop, 0 does not |

### Songs

| Song | Plays |
|---|---|
| ULTRAQOOKED | in the hall where a game begins, and at the end of an episode |
| Preheat | in the first level of each episode |
| Overcooked, Acid Bath, Cast Iron, Rocket Jump, Pressure Cooker | in the levels between |
| Flambe | in the last level of each episode and of the game, in three others, and in five of the arenas for deathmatch |
| Well Done | while you look at the scores after a level |

When a song begins, its title is at the top of the screen for a moment. It goes on without a break when you die, when you load a saved game and when the next map has the same song. Maps of others get their song by the number of the track that they ask for, or by their name.

## Game data

Qooked is a program. Levels, monsters, sounds and pictures are separate files, in a folder with the name `id1`.

**LibreQuake** is free and complete: 40 maps for the story, 13 for deathmatch, all monsters and weapons, music. It lies in the larger archive. If you took the smaller one or built Qooked yourself, a script fetches it (116 MB) and puts it into the folder `id1` beside the program:

```sh
./get-data.sh           # in the archive
tools/get-data.sh       # in the source code, for build/qooked
```

**Your own Quake** works too. Qooked finds the one of Steam by itself, as long as no other data comes first in the list below. For any other copy, name the folder that holds `id1`:

```sh
./qooked -basedir ~/games/quake        # holds id1/pak0.pak and id1/pak1.pak
```

Capital letters do not matter: `Id1/PAK0.PAK` is fine. Music is played from `id1/music/track02.ogg` and so on, as `.ogg` or `.wav`. We only have free data to test with, so please tell us when something looks wrong with the original.

Qooked takes the first of these places that holds a game:

1. the folder after `-basedir`, or else the one in the variable `QOOKED_DATA`. If one of them is given and holds no game, Qooked stops and says so
2. the folder of the program, and `../share/qooked` beside it
3. the folder `player`
4. `~/.local/share/qooked`, where older versions had it, on Windows `%APPDATA%\qooked`
5. `/usr/share/qooked`, `/usr/share/games/quake`
6. the Quake of Steam, the old version or that of 2021, also when Steam comes from Flatpak or Snap

The chainsaw comes along with every one of them. Its files lie in `assets/qooked` beside the program and go over those of `id1`; files of a mod go over both.

## Controls

LibreQuake's keys, which you can change under Options, Controls:

| Key | |
|---|---|
| W A S D, mouse | walk, look |
| left mouse button | attack |
| space, right mouse button | jump, swim up |
| E, C or Ctrl | swim up, swim down |
| Shift | walk slowly while held |
| 1 | chainsaw, and again for the axe |
| 2 to 8 | the other weapons |
| Q or wheel up, wheel down | next weapon, the one before |
| mouse button 5 | takes the chainsaw, or the axe when you press it again, and attacks at once |
| Tab | scores |
| T | talk to other players |
| F6, F9 | quick save, quick load |
| F2, F3, F4, F5, F1 | save, load, options, multiplayer, manual |
| F12 | picture of the screen |
| + and - | size of the view |
| Pause, Esc | pause, menu |
| ` (left of 1), or Shift+Esc | console |
| Alt+Enter | whole screen or window |

There is no key for the zoom until you choose one: Options, Controls, "zoom".

**Gamepad:** left stick walks, right stick looks. Right trigger attacks, left trigger, A and B jump. The shoulder buttons change the weapon, the directional pad picks a kind of weapon
(up shotguns, right nail guns, left explosives, down lightning). Pressing the left stick walks slowly, pressing the right one takes the chainsaw or the axe and attacks at once. Y saves, X loads.
If it does nothing, SDL does not know it: put a `gamecontrollerdb.txt` with a line for it into the folder that holds `id1` or into `player`. [This list](https://github.com/mdqinc/SDL_GameControllerDB) has most of them.
On Windows some old gamepads speak only DirectInput. Windows notes every program that uses it in its registry, so Qooked does without. If you need it, start Qooked with the variable `SDL_JOYSTICK_DIRECTINPUT=1`.

With your own copy of Quake its `default.cfg` counts at the first start: Ctrl attacks, the arrow keys walk. Keys that you have used before stay as they are.

In the console a key is changed like this:

```
bind f "impulse 7"        // F takes the rocket launcher
bind mouse2 "+zoom"       // a command with + works while the key is held
bindlist                  // all keys that do something
unbind f
```

## Console

The key left of 1 opens it. Type a command or the name of a setting. Tab completes the word, or lists what fits. The arrow keys bring back earlier lines, Page Up and Page Down scroll.

| Command | |
|---|---|
| `cmdlist`, `cvarlist` | all commands, all settings |
| `find fog` | commands and settings with "fog" in the name |
| `map lq_e1m1` | start a map |
| `maps` | all maps that are there |
| `skill 2` | 0 easy, 1 normal, 2 hard, 3 nightmare; counts from the next map on |
| `restart` | the same map again |
| `god`, `noclip`, `fly`, `notarget` | no damage, walk through walls, fly, monsters do not see you |
| `give 7` | the rocket launcher, and so on; `give r 100` rockets, `give h 200` health, `give a 200` armour |
| `impulse 9` | all weapons, ammunition and keys |
| `impulse 210` | puts a chainsaw in front of you |
| `toggle r_rt` | switches a setting between 0 and 1 |
| `reset fov` | back to the default, `resetall` does it for all |
| `alias` | makes a command of others: `alias sharp "fov 60; sensitivity 1"` |
| `wait` | in an alias: go on in the next frame |
| `exec my.cfg` | runs a file of commands |
| `writeconfig` | saves keys and settings now; it also happens when you quit |
| `condump` | writes the text of the console into a file, and says where it lies |
| `viewpos`, `setpos 0 0 100` | where you are, go somewhere |
| `net_stats`, `soundinfo` | numbers about network and sound |

Cheats do not work in deathmatch.

## Settings

Everything here can be typed in the console, for example `fov 100`. Without a value the console tells you the current one. Most settings are also in the menu under Options. Qooked keeps them in `player/id1/config.cfg`. Put your own lines into a file `autoexec.cfg` beside it: it runs after `config.cfg` at every start.

LibreQuake sets some of them itself before that. With its data you begin with 1 for `scr_sbaralpha` and `r_viewmodel_quake`, 0.2 for `r_waterwarp`, and with the name "LQ Player". What it says about the size of menu, console, status bar and crosshair does not count: they fit the window until you choose a size under Options, Video, Menu size.

### Picture

The first time you play, Qooked looks for the quality that your graphics card can keep up with. For some seconds it measures how long the card needs for a frame, goes a step down or up, and stays where 60 frames a second are safe. The console says what it found. It never goes beyond ultra by itself. It measures again when you change the card, make the window much larger or install a new version.

You can also choose yourself: Options, Graphics, Quality. That turns the switches of the table below on or off, too, so that you get what this table says. "auto" measures again. Typed in the console, `r_quality 3` leaves the switches as they are.

| `r_quality` | Pixels computed | Light |
|---|---|---|
| 0 low | all | light maps, no rays |
| 1 medium | 60 % | rays for shadows |
| 2 high | 77 % | and for bounced light and mirrors |
| 3 ultra | all | the same, more surfaces mirror, finer textures |
| 4 insane | all | twice the rays, finer fog |

Fewer pixels does not mean a small picture: the missing ones come from the frames before.

| Setting | Default | |
|---|---|---|
| `r_quality` | 2 | 0 to 4, see above. At the first start Qooked takes what fits your card |
| `r_renderscale` | 0 | part of the pixels that is computed, 0.33 to 1; 0 leaves it to `r_quality` |
| `r_autoquality` | 1 | finds the two above by itself. Choosing one of them turns it off |
| `r_targetfps` | 60 | the frames per second it wants to reach |
| `r_rt` | 1 | ray tracing; 0 uses the light stored in the map |
| `r_shadows` | 1 | shadows of everything that light falls on |
| `r_contact` | 1 | without ray tracing: fine shadows where things touch. With it the rays draw them |
| `r_ao` | 1 | darkness in corners and under things |
| `r_gi` | 1 | light that bounces from wall to wall |
| `r_gi_scale` | 1 | how strong it is |
| `r_bounce_scale` | 1 | how much light the walls give back: 1 as real stone does, 0 as they are painted. Quake's textures are darker than stone |
| `r_reflections` | 1 | mirrors in water, metal and wet stone |
| `r_body` | 1 | with ray tracing: your own body throws a shadow and shows in mirrors; 0 leaves you without one, as in 1996 |
| `r_ibl` | 1 | light and shine from the sky |
| `r_skyhdr` | 0 | the name of a photographed sky for every map, see below; 0 keeps the sky of the map |
| `r_fog`, `r_fog_density` | 1 | air that catches the light, and how thick it is |
| `r_pom` | 1 | gaps between stones look deep |
| `r_newtextures` | 1 | true-colour pictures from `textures/` in the place of the old ones, where there are any; 0 keeps the old ones. The new skins are smaller on a card with less than about 6 GB of memory, and the console says how large they are |
| `r_taa` | 1 | clean edges from several frames. Without it a low `r_renderscale` looks coarse |
| `r_sharpen` | 0.4 | makes up for the softness of that |
| `r_motionblur` | 0.5 | smears what moves fast, 0 is off |
| `r_bloom` | 0.35 | glow around bright things, 0 is off |
| `r_autoexposure` | 1 | eyes get used to dark and bright rooms |
| `r_exposure` | 1 | how much light the camera takes in |
| `r_grain` | 0.25 | fine noise as on film, 0 is off |
| `r_vignette` | 0.3 | darker corners of the picture, 0 is off |
| `r_aberration` | 0.15 | colour at the edges as from a cheap lens, 0 is off |
| `r_dof` | 0 | blurs what you do not look at |
| `gamma` | 1 | lower values lift the dark parts |
| `r_contrast`, `r_saturation` | 1 | contrast and strength of the colours |
| `r_light_scale` | 1 | strength of the lamps |
| `r_lampcolor` | 1 | torches shine orange, neon tubes bluish; 0 leaves them white as in 1996. Counts from the next map on |
| `r_wateralpha` | 1 | how solid water and slime look: from 0 to 0.99 you choose, 1 leaves it to the map. In a map that was not made for clear water they are always solid |
| `r_slimealpha` | 0 | the same for slime alone; 0 and 1 are like water |
| `r_waterwarp` | 1 | the picture sways under water |
| `r_particles`, `r_particle_scale` | 1 | sparks, smoke and blood, and how many of them |
| `r_decals` | 1 | burns, bullet holes and blood on the walls |
| `r_lerpmodels`, `r_lerpmove` | 1 | monsters move smoothly; 0 is jerky as in 1996 |
| `r_dynamic` | 1 | explosions and muzzle flashes light the room |
| `r_reference` | 0 | for still pictures: 1 follows the light along all its ways and gathers it while nothing moves and no lamp flickers (`pause` helps). Needs ray tracing, is slow |
| `r_speeds` | 0 | 1 prints once a second how many milliseconds the graphics card needs for each part of the picture |

**Photographed skies.** A panorama can take the place of the sky, and its sun or moon then lights the map. The downloads bring four: moon, night clouds, storm and dusk. Choose one under Options, Graphics, Sky. For another one put a file `NAME.hdr` (Radiance's format, twice as wide as high) into `player/id1/gfx/env`; [Poly Haven](https://polyhaven.com/hdris) gives away many of them. If you built Qooked yourself, `tools/get-skies.sh` fetches the four.

These have a name, but they change nothing yet:

| Setting | Default | |
|---|---|---|
| `r_classic` | 0 | flat light as in 1996. The row "Classic look" of the menu sets it, and turns off the switches above |
| `r_lavaalpha`, `r_telealpha` | 0 | how solid lava and teleporters look |
| `r_skyfog` | 0.5 | how much of the map's fog lies over the sky |

### Window and HDR

Resolution and mode change with Options, Video, Apply, or with `vid_restart` in the console. A window that you make larger or smaller by hand keeps its size for the next start. The whole screen always has the resolution of the screen; if that is too much for your card, lower `r_renderscale`. The resolution in the settings is that of the window, and Alt+Enter brings it back.

If your desktop does not grant what you apply, for example because the window with its title bar would be larger than the screen, the console says so, and the settings keep your choice. A desktop that lays its windows out as tiles decides itself how large they are: when a tile changes, its size becomes the resolution in the settings.

While you work in another window, Qooked draws 30 frames a second and is silent. A server that others play on keeps its full speed.

| Setting | Default | |
|---|---|---|
| `vid_width` | 1280 | width of the window |
| `vid_height` | 720 | height of the window |
| `vid_fullscreen` | 0 | 1 for the whole screen |
| `vid_vsync` | 1 | 1 waits for the screen, so that the picture never tears. -1 shows the newest finished picture, without tearing and with less delay. 0 does not wait |
| `host_maxfps` | 250 | most frames per second |
| `vid_hdr` | 1 | 1 uses HDR when the desktop shows it, 0 never, 2 always (for desktops that do not tell) |
| `r_tonemap` | 1 | how the range of the light is fitted to a screen without HDR: 1 our curve, 2 Hable, 3 AgX, 4 ACES, 0 cuts off what is too bright |
| `r_sdr_white` | 203 | HDR: brightness of menus and white walls in nits |
| `r_hdr_peak` | 1000 | HDR: the brightest your screen can show in nits |

For HDR on Linux you need a Wayland desktop with HDR turned on in its settings, and a graphics driver that passes it on (Debian 13's own is too old). Under X11 the picture is always SDR. The line of the console that begins with `Vulkan` says at the start what your screen gets. Then set `r_hdr_peak` to what your screen can do; its data sheet or a review tells you. If white menus blind you, lower `r_sdr_white`.

### View and status bar

| Setting | Default | |
|---|---|---|
| `fov` | 90 | field of view in degrees, for a picture of 4:3 |
| `fov_adapt` | 1 | wide screens see more at the sides instead of less at the top |
| `zoom_fov` | 30 | field of view of `+zoom` |
| `zoom_speed` | 8 | how fast the zoom moves |
| `viewsize` | 100 | 110 hides the weapons in the status bar, 120 all of it, less makes the view smaller |
| `crosshair` | 1 | mark in the middle |
| `scr_crosshairscale` | 0 | its size, 0 fits the window |
| `scr_hudstyle` | 0 | status bar: 0 classic, 1 in the corners, 2 minimal |
| `scr_sbaralpha` | 0.75 | how solid its background is |
| `scr_menuscale`, `scr_conscale`, `scr_sbarscale` | 0 | size of menu, console and status bar, 0 fits the window |
| `scr_conalpha` | 0.75 | how solid the console is |
| `con_notifytime` | 3 | seconds that messages stay at the top |
| `scr_showfps` | 0 | frames per second in the corner |
| `scr_clock` | 0 | time spent in the map |
| `scr_demomessages` | 1 | texts of the game while a demo runs |
| `r_drawviewmodel` | 1 | the weapon in your hands |
| `r_viewmodel_quake` | 0 | 1 holds it as high as in 1996 |
| `cl_gun_fovscale` | 1 | keeps its shape when `fov` is wide |
| `cl_bob` | 0.02 | how much the view sways while you walk |
| `cl_rollangle` | 2.0 | how far you lean when you step sideways |
| `v_gunkick` | 2 | how the view jumps when you shoot: 0 off, 1 classic, 2 smooth |
| `v_sawshake` | 1 | how much it shakes while the chainsaw bites: from 0, if it makes you sick, to 1 |
| `gl_polyblend` | 1 | tints the view for damage, items and water |
| `chase_active` | 0 | 1 shows you from behind |

### Mouse, keyboard and gamepad

| Setting | Default | |
|---|---|---|
| `sensitivity` | 3 | speed of the mouse |
| `m_pitch`, `m_yaw` | 0.022 | the same for up and down, and for left and right; a negative `m_pitch` turns it around |
| `m_filter` | 0 | smooths the mouse, and makes it slower to react |
| `freelook` | 1 | the mouse looks up and down |
| `lookspring`, `lookstrafe` | 0 | old habits: level the view, step sideways with the mouse |
| `cl_alwaysrun` | 1 | run without a key |
| `joy_enable` | 1 | use a gamepad |
| `joy_sensitivity_yaw` | 240 | degrees per second to the sides |
| `joy_sensitivity_pitch` | 130 | and up and down |
| `joy_deadzone_look`, `joy_deadzone_move` | 0.175 | how far a stick moves before it counts |
| `joy_deadzone_trigger` | 0.2 | how far a trigger must go before it counts, for one that is worn |
| `joy_outer_threshold_look`, `joy_outer_threshold_move` | 0.02 | the edge of the stick that counts as full |
| `joy_exponent`, `joy_exponent_move` | 2 | higher values make small movements finer |
| `joy_invert`, `joy_swapmovelook` | 0 | turn up and down around, swap the sticks |

### Sound

| Setting | Default | |
|---|---|---|
| `volume` | 0.7 | effects |
| `bgmvolume` | 0.7 | music |
| `ambient_level` | 0.3 | wind and water around you |
| `snd_reverb` | 1 | halls echo, tunnels boom |
| `snd_waterfx` | 1 | sounds get dull while your head is under water |

[ULTRAQOOKED](#ultraqooked) has settings of its own for the view, the sound and the display of speed.

### Rules of the game

They count on the computer that runs the server, that is yours in single player.

| Setting | Default | |
|---|---|---|
| `skill` | 1 | 0 easy to 3 nightmare |
| `sv_aim` | 1 | 1 shoots exactly where you look; Quake's 0.93 helps to aim up and down |
| `sv_gravity` | 800 | |
| `sv_maxspeed` | 320 | how fast players run |
| `sv_friction` | 4 | |
| `nomonsters` | 0 | 1 leaves the monsters out |
| `deathmatch`, `coop` | 0 | all against all, or together against the monsters |
| `ultraqooked` | 0 | 1 plays the next map in the mode ULTRAQOOKED. Like `skill` it counts when a map is loaded; it is not saved |
| `teamplay` | 0 | 1 you cannot hurt your team, 2 you can |
| `fraglimit`, `timelimit` | 0 | frags or minutes until the next map, 0 for no limit |
| `samelevel`, `noexit` | 0 | 1 stays on the same map, 1 punishes who leaves it |
| `pausable` | 1 | players may pause the game |
| `cl_startdemos` | 1 | recorded games run behind the first menu |

`set saw_away 1` before a new game takes the chainsaw away from the start. [The chainsaw](chainsaw.md) has a page of its own.

## Multiplayer

Up to 16 players, over a local network or the internet, together against the monsters or against each other. Everybody needs the same maps and the same game folder.

**Start a game:** Online, Start Game. The row "Mode" there chooses between the normal game and [ULTRAQOOKED](#ultraqooked). Or in the console:

```
disconnect          // if a game is running
maxplayers 8        // this also sets deathmatch to 1; for coop: deathmatch 0, then coop 1
map lqdm1
```

The page Start Game shows the address that others in your network can type. `status` in the console says it too, and who plays.

**Join:** Online, Join Game. "Search for local games" finds games in your network. It asks the addresses that differ from yours only in the last number, so in a large network it may miss some. If it finds none, or the game is elsewhere, type the address under "Join game at", or `connect 192.0.2.7` in the console. `slist` searches there.

**In the game:** `say hello` or the key T talks to all, `say_team` to your team. The one who runs the server can `kick NAME`, or `ban 192.0.2.7` to keep an address out.

The game uses UDP port 26000; `port 27000` in the console or `-port 27000` at the start changes it. Friends on the internet need the address that your router has there, and the router has to forward that port to your computer. Only IPv4 works.

On Windows the firewall asks when you start a game for others, or a server, for the first time: click "Allow". Until then nobody on another computer finds you. After "Cancel" it does not ask again. Then open Windows Security, Firewall & network protection, "Allow an app through firewall", and tick `qooked`. Who only joins is not asked.

QuakeSpasm and other programs that speak Quake's own protocol (15), FitzQuake's (666) or that of the remaster (999) can join, and you can join them. To join you, they need the files of the chainsaw: copy `assets/qooked` beside `id1` there and start the other program with `-game qooked`. In our [tests](multiplayer.md) whole games ran between Qooked and QuakeSpasm's code, both ways and with all three protocols, up to 16 players, also over lines that lose packets. Nobody has tried it over the internet yet. `sv_protocol 666` helps with older programs, the default is 999. Qooked does not speak to QuakeWorld servers.

### A server without a picture

```sh
./qooked -dedicated 8 +map lqdm1
```

It needs no graphics card and no desktop. Commands come from the terminal: `status`, `say hello`, `changelevel lqdm2`, `kick NAME`. `quit` or Ctrl+C ends it and says goodbye to the players. If you start it with `nohup`, it goes on when its terminal is closed. If the port is in use, it says so and ends.

What it said stays in [`player/server.log`](#saved-games-demos-and-pictures), and what the server before said in `server.previous.log`. A second server at the same time writes `server-2.log`.

On Windows it opens a window for its text and your commands, whether a terminal, a `.bat` file or a shortcut starts it. Close that window and the server ends, as with `quit`; it also says goodbye when you sign out of Windows. You can lead its text into a file as well (in PowerShell with `| Out-File server.txt`, because `>` leaves the file empty there), and commands may come from one. Only when another program reads the text and gives the commands does no window open: `quit` ends that server, or `taskkill /PID` with its number.

Without `+map` it takes the map `start`. For a game against the monsters:

```sh
./qooked -dedicated 4 +deathmatch 0 +coop 1 +skill 2 +map start
```

With `+ultraqooked 1` before `+map` it plays the mode [ULTRAQOOKED](#ultraqooked).

It reads `autoexec.cfg`, too, but not `config.cfg`: what you have set for yourself does not count there. `sys_ticrate` is the time between two steps of the game in seconds, 0.05 at first; `sys_ticrate 0.0139` gives 72 a second.

## Saved games, demos and pictures

- `save name` and `load name`, the menu with its 20 places, or F6 and F9. Qooked also loads what QuakeSpasm saved, if both have the same game data. The other way round QuakeSpasm needs the files of the chainsaw (see [Multiplayer](#multiplayer)), or it shows wrong models.
- `record name` writes everything from now on into `name.dem`, piece by piece while you play, `record name lq_e1m1` starts that map first, `stop` ends it. `playdemo name` plays it, `timedemo name` plays it as fast as possible and tells the frame rate. Demos of Quake and QuakeSpasm work.
- `screenshot` or F12 writes a PNG file.

All of it lies in the folder `player` beside the program, in `player/id1`, and for a mod in the folder with its name beside that:

| File | |
|---|---|
| `config.cfg`, `autoexec.cfg` | settings and keys, and your own additions |
| `NAME.sav`, `NAME.dem` | saved games and demos |
| `qooked0000.png` and so on | pictures of the screen |
| `condump.txt`, `qconsole.log` | the text of the console: what `condump` wrote, or all of it if you started with `-condebug` |
| `bench.txt`, `measure/` | the last report of `--bench`, and what `--measure` found |

In `player` itself lies what all games share. You may delete these files:

| File | |
|---|---|
| `qooked.log` | what the program said since its last start, and what we need to know when something goes wrong: version, computer, graphics card, settings. `qooked.previous.log` is that of the start before |
| `server.log` | the same for a [server](#a-server-without-a-picture) |
| `history.txt` | what you typed in the console |
| `shaders.bin` | makes the next start faster |

When the graphics card stops answering while you play alone, Qooked saves your game as `rescue`. The page Load shows it below the 20 places; `load rescue` in the console does the same. If there was one from an earlier start, that is `rescue-2` then, or the next free number, and `load rescue-2` brings it back.

Qooked writes nowhere else, neither in your home folder nor in one for temporary files. On Linux it also tells the drivers of Mesa and NVIDIA not to keep the shaders of this game in stores of their own, for `shaders.bin` does the same. (If you want them all the same, set `MESA_SHADER_CACHE_DISABLE=false` or `__GL_SHADER_DISK_CACHE=1`.) What other libraries of the system would leave in your home folder lies in `player` too, a folder `fontconfig` for example, which belongs to the frame of the window on some desktops.

`-savedir FOLDER` names another place for all this, if the program has to lie where you cannot write. That folder is used as it is: from an older version nothing is copied then, but you may name the old folder itself.

Saved games that another Quake left in the folder of the game show up in the menu too.

## Mods

A mod is a folder with files that replace those of the game or add to them. Put it beside `id1`, or into `player`. Start with it, or change to it in the console:

```sh
./qooked -game mymod
```

```
mods              // which folders are there
game mymod
game id1          // back
```

A mod begins with your settings of `id1` and keeps its own from then on. What you put into your own folder for `id1`, maps for example, is there in every mod too. Qooked reads the files of a game when it starts, or when `game` changes to it. What you put into a folder later is there the next time. A mod that still lies in the folder of an older version (`~/.local/share/qooked`, on Windows `%APPDATA%\qooked`) is found there too.

The mission packs of the original are such folders, too: `./qooked -hipnotic` starts the first, `./qooked -rogue` the second. A mod that builds on one of them needs both: `./qooked -hipnotic -game mymod`, or `game mymod -hipnotic` in the console, also with `-rogue` and `-quoth`.

Mods for QuakeSpasm that need its extensions should work: more entities, big maps (BSP2, 2PSB), coloured light (`.lit`), fog and skies, transparent things, the builtins that QuakeSpasm has. A mod with its own `progs.dat` has no chainsaw. Music as `.mp3`, `.flac` or `.opus`, replacement textures and maps of Half-Life or Quake 64 do not work.

## Command line

```sh
./qooked [options] [+command ...]
```

| Option | |
|---|---|
| `-basedir DIR` | the folder with the game data: it holds `id1` |
| `-game NAME` | play a mod; may be there more than once, the last one wins |
| `-hipnotic`, `-rogue`, `-quoth` | play a mission pack, or a mod of `-game` that builds on it |
| `-width N`, `-height N` | size of the window |
| `-window`, `-fullscreen` | start in a window, or on the whole screen with all its pixels |
| `-gpu N` | use graphics card number N, 1 is the first; otherwise Qooked takes the fastest |
| `-nosound` | no sound |
| `-condebug` | write the text of the console into `qconsole.log` |
| `-savedir DIR` | keep settings, saved games, pictures and logs in this folder instead of `player` |
| `-listen N` | play, and let up to N players join |
| `-dedicated N` | a server for N players without a picture; 8 if you leave out the number |
| `-port N` | the network port, 26000 |
| `-skill N` | 0 easy to 3 nightmare |
| `+command` | what follows is a line for the console, up to the next `+` or `-`: `+map lq_e1m1 +fov 100` |
| `--bench [DEMO]` | measures the speed, see below |
| `--measure [DEMO]` | measures it at every level of quality, see below |
| `-trail` | when [the graphics card stops answering](#when-it-does-not-work), the log says at which command. Costs speed |
| `--validate` | for developers: the validation layer checks how Qooked uses Vulkan |
| `--lose S` | for developers: pretends after S seconds that the graphics card stops answering |
| `--help`, `--version` | |

Two variables help packages and scripts: `QOOKED_DATA` names the folder of the game data, `QOOKED_ASSETS` that of Qooked's own files when they do not lie beside the program.

The program ends with 0 when all was well, 1 when the game could not go on (no window, no Vulkan, a graphics card that stopped answering, a folder that it cannot write to), 2 for a wrong option and 3 without game data.

**How fast is it?** `./qooked --bench` plays LibreQuake's three demos without a limit, then prints frames per second, the slowest hundredth, and the time of every part of the picture. `./qooked --bench demo1 -fullscreen +r_quality 3` measures one of them your way. Your settings stay as they are.

`./qooked --measure -fullscreen` plays the first demo at all five levels of quality. That takes some minutes and leaves a report and some pictures in the folder `measure`, beside your settings. We would like to [see it](https://github.com/donpimponnousacondom-afk/qooked/issues/new/choose), whatever your card.

## When it does not work

- **"Qooked found no game data":** the message lists the folders where it looked. See [game data](#game-data).
- **"Qooked cannot write into the folder":** it keeps your files and its log in its own folder and takes no other place by itself. Move the whole folder of the game to a place of your own. On Windows "Program Files" is none.
- **It says something about Vulkan:** install the Vulkan driver of your card (package `mesa-vulkan-drivers`, `vulkan-radeon`, `vulkan-intel` or `nvidia-utils`, depending on the distribution). The program `vulkaninfo` tells whether it works and which version it has; you need 1.3.
- **There are two graphics cards.** Qooked takes the one that is not built into the processor, and names it in the console at the start. `./qooked -gpu 2` takes the second one.
- **It is too slow:** choose a lower quality under Options, Graphics. A smaller "Render scale" there helps most at high resolutions. `./qooked --bench` shows what takes the time.
- **"The graphics card stopped answering":** its driver gave up. Qooked opens the card again and goes on, but the third time within a minute it ends, and so it does when the driver does not come back within 15 seconds. If you played alone, your game is saved as [`rescue`](#saved-games-demos-and-pictures). Try a lower quality or the newest driver, and please send us the log: this should not happen. If it happens again and again, one more start with `-trail` tells us much more.
- **It ends with `blood trap:` or "Qooked crashed"**, or does something odd: that is our fault. [Send us `qooked.log`](https://github.com/donpimponnousacondom-afk/qooked/issues/new/choose), or `server.log` if it was a server. They lie [in the folder `player`](#saved-games-demos-and-pictures). After the next start it is `qooked.previous.log`. The name of your home folder is not in it, but the address of a server that you joined is, and what the players said.
