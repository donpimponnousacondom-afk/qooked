# Comparing Qooked with the C code

`tools/parity` builds QuakeSpasm's own C code as a program without window, sound or GPU: real server, real client, real QuakeC, a
loopback connection and the renderer with an OpenGL that draws nothing. It runs a fixed number of frames of a fixed length, takes
player input from a file, and writes down what happened. The Blood side writes the same text, and `compare.py` shows the first
difference.

```sh
tools/heavy tools/parity/build.sh                      # 5 seconds; result: build/parity/qsref
tools/parity/run.sh build/parity/out -map start -frames 200 -script tools/parity/scripts/walk.txt -detail 5,100-102
tools/heavy blood build qooked.headless.main --release -o build/headless
build/headless --parity --quiet --map start --frames 200 --script tools/parity/scripts/walk.txt \
  --trace build/mine.txt --detail 5,100-102 --detailout build/mine_detail.txt      # the same game in Blood
tools/parity/compare.py --skip gun build/parity/out/trace.txt build/mine.txt       # "the same: 417 lines"
tools/parity/compare.py --detail build/parity/out/detail.txt build/mine_detail.txt # "the same: 11147 values"
```

`build.sh` needs the QuakeSpasm source (`tools/deps/quakespasm.sh` gets it, `QS=<folder>` names another place) and the OpenGL headers. It
copies the source and changes the copy with `quakespasm.patch`. The results do not depend on the compiler: gcc `-O0`, gcc `-O2` and
clang `-O3` give the same traces for all nine plays, and the address and undefined behaviour sanitizers find nothing in them (shifts
and misaligned reads were not checked).

## The rules of a run

Both sides must follow these, or the first line already differs.

1. **Frame length** is one f64, by default `1.0 / 72.0`. Every host frame first does `realtime += dt` and `frametime = dt`; nothing is
   clamped or skipped. `SV_SpawnServer` sets `host_frametime = 0.1` for its two settling steps, and that 0.1 stays until the end of
   the host frame that ran `map`, so that frame's server step is 0.1 s long as well.
2. **Random numbers** are `seed = seed * 1103515245 + 12345`, result `(seed >> 16) & 0x7fff`: `q.Rand`. One stream for everything, but
   particles have a second one that starts at 77, so that their number does not decide what monsters do.
   The seed is 1 when frame 0 begins. `_Host_Frame` then throws one number away in every frame, before anything else.
3. **Settings**: all cvars have their default. No config file is read (`quake.rc` and `default.cfg` neither). Before frame 0 the command
   buffer holds `sv_protocol P`, `skill N`, then `map M` or `playdemo D`. The defaults are 666, 1 and seed 1.
4. **The script** has lines `frame command`; lines without a number are comments. Before frame F runs, the commands of F go to the end of
   the command buffer in the order of the file, so they are executed in frame F before the client sends its move. Frames count from 0.
5. **`viewangles p y r`** is a command only for this: it sets `cl.viewangles` and calls `V_StopPitchDrift`. All others are Quake's own.
   `setpos` turns noclip on, so the scripts say `noclip 0` after it.
6. **Sound** draws no random numbers. (`S_StartSound` calls `rand()` when the same sound starts twice in a frame, but that depends
   on the mixer, so both sides run without one.)
7. **The key destination** is the game, the console is closed, the window is 800 x 600.
8. In C, `steptrace` in `SV_WalkMove` can be used without a value. Here it starts as zero.
9. **A new map** takes the beams, lights, particles and the kick of the last hit of the old one away at once (`Host_ClearMemory`). In QuakeSpasm they stay for the
   one frame until the server's greeting arrives, and beams draw random numbers meanwhile. The
   reference also draws no picture under the loading plaque, because that moves view, tints and particles by an extra step.
10. **One known difference**: the port's eye does not climb out of the floor when a map starts (`v_oldz`). Seen on `lqdm11`, frame 3.
11. **Another one, which no run here reaches**: in C a rider is in the way of his lift if his feet are in it by a rounding error, and the
    lift goes back and hurts him. The ferry of `lq_e1m8` does so at 57, 60 and 72 steps a second, among others. Here `push_move` looks a
    second time 1/32 unit higher, and if he is free there, he goes along, as in Ironwail. `sv_gameplayfix_elevators 0` turns that off.

## The trace

One line for each event, fields separated by one space. `f32` is written as 8 and `f64` as 16 hex digits of its bits, `hash` as 16
hex digits, `seed` as 8. Numbers are decimal. `sum` is `length:hash`.

The hash is **FNV-1a, 64 bit**: `h = 0xcbf29ce484222325`; for each byte `h = (h ^ byte) * 0x100000001b3`, wrapping. An `i32` or
`f32` goes in as 4 bytes, little endian. A text goes in as its bytes and one zero byte.

```
M frame map edicts seed seed                                    a map was loaded (SV_SpawnServer)
S frame time edicts globals entities datagram reliable seed seed        one server frame
N frame kind name entity channel volume attenuation x y z       a sound
C frame time signon x y z pitch yaw roll visible particles dlights styles blend stats gun seed      one client frame
```

**M** is written after `SV_SpawnServer`. `edicts` is `sv.num_edicts`, the seeds are those before and after it.

**S** exists for each frame in which a server runs.

- `time` (f64 `sv.time`), `edicts` (`sv.num_edicts`), `globals` and `entities` are taken after `SV_Physics` and before
  `SV_SendClientMessages`, because sending clears muzzle flashes, damage and `fixangle`.
- `globals`, a hash: all cells from 28 on that have a name, in the order of the cells. A cell counts if at least one global definition
  (number 1 and up, with a name, not of type void or pointer) covers it; a vector covers three cells. Constants and temporaries
  without a name are left out. A cell that is text for one definition and something else for another is left out too.
- `entities`, a hash: for each entity that is not free, its number as i32, then all `entityfields` cells in order.
- A cell goes in by its type: **text** as its content (`PR_GetString`), **entity** as its number, everything else as its 4 bytes. So a
  function is its number in `progs.dat`, and -0.0 is not 0.0.
- `ftos` and `vtos` return one of 16 buffers in turn (`PR_GetTempString`). A global can still point to one that was written again
  since, and then its text here is the new one.
- `datagram` (sum): the bytes given to `NET_SendUnreliableMessage` for client 0. `reliable` (sum): the same for `NET_SendMessage`, all
  messages since the last S line. Nothing sent is `0:cbf29ce484222325`.
- The first seed is that at the start of `Host_ServerFrame`, the second that after `SV_SendClientMessages`. No client code runs in
  between. **So the server can be tested without a client**: set the seed from the line before each server frame, and feed it the
  messages of `clc.txt`. The commands `map`, `changelevel`, `restart`, `save` and `load` do not come as messages: take them from the script
  and the M lines.

**N** lines appear where they happen. `kind` is `start` (`S_StartSound`), `static`, `stop` (name `-`), `local` or `music` (the name is
the track number). Volume is 0 to 1 as f32. A missing sound file changes nothing.

**C** exists for each frame that ends connected (`cls.state == ca_connected`), demos included.

- `time` is the f64 `cl.time`; `signon` 0 to 4; then `r_refdef.vieworg` and `r_refdef.viewangles` as f32. While the loading picture
  hides the screen no view is computed and they keep their old values.
- `visible` (count:hash): the list `cl_visedicts` after `CL_ReadFromServer`: moved entities, then beams, in this order. Each goes in as
  model name, frame, skin, alpha byte (i32), origin (3 f32), angles (3 f32). Entities made by `makestatic` are not in it.
- `particles` (count:hash): after `CL_RunParticles`. Hash each particle alone, starting anew: origin, colour, velocity, ramp (types 3 to 5 only), die as
  f32, type as i32 (`ptype_t`; 2 counts as 1, both fall alike). The result is the wrapping **sum** of these hashes, so the order does not matter.
- `dlights` (count:hash): the slots with `die >= cl.time` and a radius that is not 0, before `CL_DecayLights`: key (i32), origin,
  radius, die, decay, minlight, colour (3 f32).
- `styles` (hash): `d_lightstylevalue[0..64]` as i32. `blend` (hash): `v_blend`, 4 f32.
- `stats` (hash): the 32 numbers of `cl.stats`, then `cl.items`, `cl.intermission`, `cl.onground`, `cl.inwater` as i32.
- `gun` is `model:frame:statics`: the weapon in view (`-` for none), its frame, and how many static entities the view reached. The last
  depends on the visibility code of the renderer; ignore it if yours differs.
- The seed at this moment.

`compare.py --only MS` compares only the server, `--skip gun,rng` leaves fields out, `--more 5` shows more.

## The Blood side

`pkg/parity` writes these lines and reads the golden files: `server_state` before sending and `server_line` after it, `map_line`,
`sound_line`, `ClientFrame.line`, `detail_server`, `call_line`, `move_line`; `read_lines`, `read_messages`, `read_script`,
`first_difference`. Its tests build the state of some frames from the golden detail and arrive at the hashes that C wrote, so the hashes
of both sides are known to agree.

## The client's messages

`clc.txt` has one line for each message from the client to the server: `R frame hex` (reliable: `NET_SendMessage`) or
`U frame hex` (unreliable: the moves). `frame` is the server frame that reads it, so a message sent after the server ran has the number
of the next frame. The order of the lines is the order of sending.

## Detail

`-detail 5,100-102` writes everything behind the hashes of these frames to `detail.txt`, as `name = value` lines:

```
== server 5 time 3ff5e93e93e93e94 edicts 56
g34.mapname = "start"                           global in cell 34; those with a name, in the order of the definitions
e1.origin = c4900000 c4280000 41008000          entity 1, fields in the order of the definitions
e1.enemy = entity 12
e1.think = function player_stand1
datagram 0720...                                the bytes sent to client 0
reliable ...
== client 5 time 3ff5e93ea0000000 visible 0
v0 = progs/soldier.mdl frame 3 skin 0 alpha 0 origin x y z angles x y z
== view 5 time 3ff5e93ea0000000
vieworg, viewangles, blend, gun0, static0.., stat0.., items, intermission, onground, inwater, style0.., dlight0.., particle
```

Floats and vectors are hex bits, text is quoted with `\n`, `\"`, `\\` and `\xNN`, other types are `int N`. Values that are all zero bits,
empty texts and floats whose name ends in `_x`, `_y` or `_z` (parts of vectors) are left out. `compare.py --detail` prints floats as decimal
numbers, accepts small differences with `--eps`, and does not care about the order of particles.

Blood writes less than C: its view has no `blend`, `static`, `items`, `intermission`, `onground`, `inwater`, `style` and `dlight`.
`compare.py --detail` passes over them then. The hashes of the trace cover them, all but `static`.

## Calls

For the same frames `calls.txt` tells in which order the server worked, for finding the first wrong step inside a frame:

```
X frame function self other time seed        PR_ExecuteProgram begins; time is the QuakeC global (f32), the seed the one before
V frame start mins maxs end type pass fraction endpos normal flags entity        SV_Move and its result
P frame entity hit                           SV_TestEntityPosition; hit is 1 when the entity is stuck
```

Vectors are three f32. `flags` are those of `trace` below, `entity` is -1 for none. The `SV_Move` inside `SV_TestEntityPosition` has no line of
its own. Frame 0 also has all calls of the loading map.

## Golden files

All in `tools/parity/golden`, made by `tools/parity/record.sh`, gzipped. The input scripts come from `tools/parity/plays.py`.

| Files | What |
|---|---|
| `maps/<map>` | `trace` and `clc` of every map, 200 frames standing still, skill 1; for start, lq_e1m1, lq_e1m3 and lq_e2m4 also `detail` and `calls` of frames 0 to 3 and 50 |
| `maps/table.txt` | one line for each map with short SHA-256 sums of its M+S and C+N lines |
| `plays/walk` | the hub, teleporters, two level changes |
| `plays/fight` | lq_e1m1 on skill 2: every weapon, quad damage, killed by its own rocket, god, notarget, fly |
| `plays/swim` | lq_e1m3: swims and drowns; then lq_e1m7: burns in lava and starts again |
| `plays/die` | lq_e1m1 on skill 3: shot by soldiers, blown up, `kill`, three starts |
| `plays/bsp2` | lq_e2m4, the one BSP2 map: all weapons, noclip, an ogre, a zombie and a shambler nearby |
| `plays/saveload` | saves in frame 500, loads in frame 900; `parity.sav` is the file |
| `plays/demo1` to `demo3` | the plays that recorded our demos, protocols 666, 15 and 999 |
| `demos/parity1.dem` to `parity3.dem` | these demos, and the client's trace of playing them back |
| `demos/demo1`, `demo2`, `demo3` | the client's trace of LibreQuake's own demos |
| `oracle/` | single functions, see below |

Each play has `args.txt` (how it was started), `trace`, `clc`, and `detail` and `calls` for some frames. The deathmatch maps `lqdm*` are not in
`data/`: they are in the folder `full/id1/maps` of LibreQuake, and `demo3` needs `lqdm3`.

## Single functions

Binary files, little endian, records without gaps, no header. Points are random, in the bounds of the map, three out of four not in a
wall. `trace` is: fraction f32, endpos 3 f32, plane normal 3 f32, plane dist f32, flags u8 (1 allsolid, 2 startsolid, 4 inopen, 8 inwater).
Everything but `start_*` was made on lq_e1m1 at the beginning of frame 10.

| File | Record |
|---|---|
| `hulls.bin` | 20,000 of 58 bytes: start 3 f32, end 3 f32, hull u8, trace. `SV_RecursiveHullCheck (hull, hull->firstclipnode, 0, 1, ..)` on the world, with the trace prepared as `SV_ClipMoveToEntity` does: all zero, fraction 1, allsolid 1, endpos = end |
| `moves.bin` | 6,000 of 63 bytes: start, end, box u8, type u8, trace, entity i32 (-1: none). `SV_Move` past all entities, passedict 1. Boxes: 0 a point, 1 (-16 -16 -24)..(16 16 32), 2 (-32 -32 -24)..(32 32 64) |
| `contents.bin` | 20,000 of 16 bytes: point, then four i8: `SV_PointContents`, `SV_TruePointContents`, `SV_HullPointContents` of hull 1 and hull 2 |
| `fatpvs.bin` | 1,000 of 28 bytes: point, number of the leaf (i32), bits set in `SV_FatPVS` (i32), FNV-1a of its `(numleafs + 7) / 8` bytes (u64). Bits after the last leaf count too |
| `light.bin` | first 64 i32 `d_lightstylevalue`, then 4,000 of 28 bytes: point, `R_LightPoint` (i32), `lightcolor` 3 f32 |
| `anglevectors.bin` | 4,000 of 48 bytes: angles, forward, right, up |
| `vectoangles.bin` | 4,000 of 44 bytes: vector a, `vectoangles(a)`, `VectorNormalize` of a (length, then the vector), `anglemod(a[0])` |
| `floats.txt` | 2,000 lines: bits, `%5.1f`, `%f`, `%g`, `(int)` of the float, with a bar between them |
| `start_0.txt`, `start_150.txt` | the map `start` right after it was loaded and in frame 150: time, `ED_WriteGlobals`, `ED_Write` of every entity, as in a saved game |

In the program, `oracle <folder>` and `oracle_edicts <file>` write these files for the map that runs.

## Where files come from

`tools/parity` contains no file of QuakeSpasm, only a patch with a few lines of it. QuakeSpasm is GPL-2.0-or-later, copyright id
Software, John Fitzgibbons, the QuakeSpasm developers and others. The traces were made with the game data of LibreQuake.
