# Playing Qooked

- [Start](#start)
- [Game data](#game-data)
- [Controls](#controls)
- [Console](#console)
- [Settings](#settings)
- [Multiplayer](#multiplayer)
- [Saved games, demos and pictures](#saved-games-demos-and-pictures)
- [Mods](#mods)
- [Command line](#command-line)

## Start

Qooked needs a computer with Linux (x86-64) and a graphics card with a driver for Vulkan 1.3. The full picture needs ray queries as well (Nvidia RTX, AMD from the RX 6000 series, Intel Arc).
Without them Qooked uses the light that is stored in the maps. Windows comes later, see the [roadmap](roadmap.md).

Then choose Single Player and New Game. The first map is a hall: one of four gates sets the skill, the gates behind it lead to the episodes.

## Game data

Qooked is a program. Levels, monsters, sounds and pictures are separate files, in a folder with the name `id1`.

**LibreQuake** is free and complete: 41 maps for the story, 13 for deathmatch, all monsters and weapons, music. A download of Qooked brings it along. If you built Qooked yourself, this fetches it (116 MB):

```sh
tools/get-data.sh
```

**Your own Quake** works too. Copy `pak0.pak` and `pak1.pak` from the folder `id1` of your copy (Steam: right-click on Quake, Manage, Browse local files) into a folder `id1` and start Qooked
with the folder above it:

```sh
qooked -basedir ~/games/quake        # holds id1/pak0.pak and id1/pak1.pak
```

The names must be written in small letters, because Linux makes a difference. Steam's `Id1/PAK0.PAK` has to become `id1/pak0.pak`. Music comes from `id1/music/track02.ogg` and so on;
`.ogg` and `.wav` are played. We only have free data to test with, so tell us when something looks wrong with the original.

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
| mouse button 5 | hit with axe or chainsaw without putting the weapon away |
| Tab | scores |
| T | talk to other players |
| F6, F9 | quick save, quick load |
| F2, F3, F4, F5, F1 | save, load, options, multiplayer, help |
| F12 | picture of the screen |
| + and - | size of the view |
| Pause, Esc | pause, menu |
| ` (left of 1), or Shift+Esc | console |
| Alt+Enter | whole screen or window |

There is no key for the zoom until you choose one: Options, Controls, "zoom".

**Gamepad:** left stick walks, right stick looks. Right trigger attacks, left trigger, A and B jump. The shoulder buttons change the weapon, the directional pad picks a kind of weapon
(up shotguns, right nail guns, left explosives, down lightning). Pressing the left stick walks slowly, pressing the right one hits with axe or chainsaw. Y saves, X loads.

With your own copy of Quake its `default.cfg` counts: Ctrl attacks, the arrow keys walk.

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
| `condump` | writes the text of the console into a file |
| `viewpos`, `setpos 0 0 100` | where you are, go somewhere |
| `net_stats`, `soundinfo` | numbers about network and sound |

Cheats do not work in deathmatch.

## Settings

Everything here can be typed in the console, for example `fov 100`. Without a value the console tells you the current one. Most settings are also in the menu under Options. Qooked keeps them in `config.cfg`.
Put your own lines into `autoexec.cfg` beside it: it runs after `config.cfg` at every start.

LibreQuake's `default.cfg` sets a few of them itself before that (your name to "LQ Player", for example).

### Picture

`r_quality` is the one to start with. In the menu it is Options, Graphics, Quality, and there it also turns the switches of the table below on or off.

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
| `r_quality` | 2 | 0 to 4, see above |
| `r_scale` | 0 | part of the pixels that is computed, 0.33 to 1; 0 leaves it to `r_quality` |
| `r_rt` | 1 | ray tracing; 0 uses the light stored in the map |
| `r_shadows` | 1 | shadows of everything that light falls on |
| `r_contact` | 1 | fine shadows where things touch |
| `r_ao` | 1 | darkness in corners and under things |
| `r_gi` | 1 | light that bounces from wall to wall |
| `r_gi_scale` | 1 | how strong it is |
| `r_reflections` | 1 | mirrors in water, metal and wet stone |
| `r_ibl` | 1 | light and shine from the sky |
| `r_fog`, `r_fog_density` | 1 | air that catches the light, and how thick it is |
| `r_pom` | 1 | gaps between stones look deep |
| `r_detail` | 1 | fine structure on walls when you stand close |
| `r_classic` | 0 | big pixels and flat light, as in 1996 |
| `r_taa` | 1 | clean edges from several frames; needed for `r_scale` below 1 |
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
| `r_light_scale`, `r_emissive_scale` | 1 | strength of the lamps, and of what glows by itself |
| `r_wateralpha` | 1 | lower values let you see through the surface of water |
| `r_slimealpha`, `r_lavaalpha`, `r_telealpha` | 0 | the same for slime, lava and teleporters; 0 takes the value of water |
| `r_waterwarp` | 1 | the picture sways under water |
| `r_skyfog` | 0.5 | how much of the map's fog lies over the sky |
| `r_particles`, `r_particle_scale` | 1 | sparks, smoke and blood, and their size |
| `r_lerpmodels`, `r_lerpmove` | 1 | monsters move smoothly; 0 is jerky as in 1996 |
| `r_dynamic` | 1 | explosions and muzzle flashes light the room |

### Window and HDR

Resolution and mode change with Options, Video, Apply, or with `vid_restart` in the console.

| Setting | Default | |
|---|---|---|
| `vid_width` | 1280 | width of the window |
| `vid_height` | 720 | height of the window |
| `vid_fullscreen` | 0 | 1 for the whole screen |
| `vid_vsync` | 1 | waits for the screen so that the picture never tears; -1 is adaptive, 0 off |
| `host_maxfps` | 250 | most frames per second |
| `vid_hdr` | 1 | HDR output, if screen and desktop offer it |
| `r_tonemap` | 1 | fits the range of the light to the screen |
| `r_sdr_white` | 203 | HDR: brightness of menus and white walls in nits |
| `r_hdr_peak` | 1000 | HDR: the brightest your screen can show in nits |

For HDR on Linux you need a Wayland desktop with HDR turned on in its settings, and a graphics driver that passes it on (Debian 13's own is too old). Under X11 the picture is always SDR. Then set `r_hdr_peak` to
what your screen can do; its data sheet or a review tells you. If white menus blind you, lower `r_sdr_white`.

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
| `teamplay` | 0 | 1 you cannot hurt your team, 2 you can |
| `fraglimit`, `timelimit` | 0 | frags or minutes until the next map, 0 for no limit |
| `samelevel`, `noexit` | 0 | 1 stays on the same map, 1 punishes who leaves it |
| `pausable` | 1 | players may pause the game |
| `cl_startdemos` | 1 | recorded games run behind the first menu |

`set saw_away 1` before a new game takes the chainsaw away from the start.

## Multiplayer

Up to 16 players, over a local network or the internet, together against the monsters or against each other.

**Start a game:** Multiplayer, New Game. Or in the console:

```
maxplayers 8        // this also sets deathmatch to 1; for coop: deathmatch 0, then coop 1
map lqdm1
```

**Join:** Multiplayer, Join a Game. "Search for local games" finds games in your network. For others type the address, or `connect 192.0.2.7` in the console. `slist` searches there, `status` shows
who plays, `kick` throws somebody out.

The game uses UDP port 26000, which `port 27000` or `-port 27000` changes. If others can't reach you from the internet, open that port in your router. Only IPv4 works.

QuakeSpasm and other programs that speak Quake's own protocol (15), FitzQuake's (666) or that of the remaster (999) should be able to join and to be joined; every message was compared with QuakeSpasm's code,
but nobody has tried it with the real program yet. Qooked does not speak to QuakeWorld servers. `sv_protocol 666` helps with older programs, the default is 999.

Everybody needs the same maps and the same game folder.

## Saved games, demos and pictures

- `save name` and `load name`, the menu with its 20 places, or F6 and F9. The files are `name.sav` in the folder of the game. QuakeSpasm can read them, and the other way around, as long as both have the same game data.
- `record name` writes everything from now on into `name.dem`, `record name lq_e1m1` starts that map first, `stop` ends it. `playdemo name` plays it, `timedemo name` plays it as fast as possible and
  tells the frame rate. Demos of Quake and QuakeSpasm work.
- `screenshot` or F12 writes a PNG file.

## Mods

A mod is a folder beside `id1` with files that replace or add to it. Start with it, or change to it in the console:

```sh
qooked -game mymod
```

```
mods              // which folders are there
game mymod
game id1          // back
```

Saved games and settings of a mod stay in its folder. Mods for QuakeSpasm that need its extensions work as far as we know which ones they use: more entities, big maps (BSP2, 2PSB), coloured light (`.lit`),
fog and skies, transparent things, the builtins that QuakeSpasm has. Music as `.mp3`, `.flac` or `.opus`, replacement textures and maps of Half-Life or Quake 64 do not work.
