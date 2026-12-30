# Which graphics cards Qooked runs on

It has run on two real cards so far, both NVIDIA cards for servers, rented for the test, on Linux and without a screen: an L4 (72 W, driver 620.73.04) and an RTX PRO 6000
(Blackwell, the generation of the GeForce RTX 50 series). On the L4 all six test views at all five levels of `r_quality` came out equal to those of lavapipe, Mesa's
Vulkan on the processor, which it was written with; nothing hung, and on both cards the validation layer had nothing to say at levels 0, 2 and 4. On the L4 it also watched
from inside the shaders (GPU-assisted validation) for the 701 frames of a demo at level 3 and a fight at level 4, and found nothing. **AMD and Intel cards,
cards for players, Windows, and a real screen are still untested.** For AMD the shaders were compiled with Mesa's driver without a card behind it. The rest of what
follows is what the program asks for, compared with what drivers offer according to their source code and the Vulkan specification. If it does not start or looks wrong on
your card, please report the text it prints; on Windows `measure.bat` in the game's folder writes a report by itself.

## For players

| Card | Light | Remarks |
|---|---|---|
| NVIDIA GeForce RTX 20, 30, 40, 50 | rays | NVIDIA's own driver, 535 or newer |
| the same with NVK (Mesa's free driver) | light maps | NVK has no ray queries yet (Mesa 26.2) |
| NVIDIA GeForce GTX 900, 10, 16 | light maps | NVIDIA's driver offers rays on some of them but calculates them in shaders: far too slow, so they are not used |
| AMD Radeon RX 6000, 7000, 9000, Ryzen with Radeon 680M or newer | rays | Mesa (RADV) 23 or newer, or AMD's driver for Windows |
| AMD Radeon RX 400 to 5000, Vega | light maps | RADV has rays for some of them behind a switch, in shaders. Without Vulkan 1.3 in the driver nothing starts |
| Intel Arc | rays | |
| Intel Xe and UHD graphics from the 11th generation of Core on | light maps, with rays where the driver has them | start with `r_quality 0` |
| lavapipe, the processor | rays | for tests: seconds per picture |

- **What is needed**: Vulkan 1.3 and a driver from 2023 or later. If something is missing, the message names the card and what it lacks.
- **Without rays** the game takes the light of Quake's light maps, with the same materials, sky, fog, water and effects; shadows of monsters, bounced light and mirrors are
  left out or searched in the picture. `r_rt 0` gives the same on any card.
- **Without an HDR screen** the picture is shown as usual. `vid_hdr` turns HDR on where the screen and the system offer it.
- **Two cards**: the fast one is taken (a card of its own before one inside of the processor, with rays before without, more memory before less). `-gpu 2` takes the second.
- **Memory**: the game asks for 1.4 GB at 1080p and `r_quality 2`, 1.9 GB at 3 (LibreQuake's first level; at 3 and 4 textures are twice as large in each direction). 0.7 GB of
  that are the new skins. On a card with less than about 6 GB they take 0.2 GB, with less than 1.5 GB still less, and none with `r_newtextures 0`. With 2 GB on the card take
  `r_quality 2` or less.
- **Too slow?** `r_quality 1` or `r_renderscale 0.6`. `r_speeds 1` prints what each pass costs.

## What the program asks of Vulkan

"Checked" means: looked at when the program starts, with a message or another way if it is not there.

| What | Needed | Drivers | If not |
|---|---|---|---|
| Vulkan version | 1.3 | all of the table above | checked, message |
| Buffer addresses, scalar layout, timeline semaphores, dynamic rendering, synchronization2, 64-bit integers | yes | all | checked, message |
| Images in one table, bound late, index differs from pixel to pixel | 8192 sampled and 8192 writable | the specification asks for 500000 where descriptor indexing is offered | checked, message |
| Writing images without a format in the shader, also small formats like R16F and RG11B10F | yes | all | checked, message |
| Reading them the same way | no longer | missing on Intel before Arc (Linux: Mesa's `anv`; Windows: seen on UHD 750) | not used: shaders read through samplers |
| Push constants | 128 bytes | the least the specification allows; RADV, `anv` and NVIDIA have 256 | - |
| Rays: acceleration structures and ray queries | no | see above | light maps |
| Scratch memory for ray structures | aligned as the driver says | 64 to 256 bytes | asked for, not assumed |
| Anisotropic filtering | no | all, 16 | plain filtering |
| Colour images and their filters: RGBA16F, RG11B10F, R16F, RG16F, RGBA32F, RG32UI, D32F | yes | all | checked one by one when made, message with the format |
| Colour targets at once | 6 | 8 | checked, message |
| Allocations | fewer than 200, in blocks of 64 MB | at least 4096 | a smaller block, then the computer's memory |
| Memory written by the processor and read by the card | up to 8 MB per buffer in the card's own memory | without "Resizable BAR" 256 MB of it can be reached | the computer's memory |
| Memory that needs flushing (nonCoherentAtomSize) | never used | - | - |
| Group size in compute shaders | 64 | 1024 and more | - |
| Subgroups, 16-bit or 64-bit floats | not used | - | - |
| Queue | one that draws, computes and shows | all | checked; a card that cannot show to the window is passed over |
| Window: way to show | FIFO; MAILBOX or IMMEDIATE if vsync is off | FIFO everywhere | - |
| Window: format | any of 9 with 8, 10 or 16 bits | BGRA8 or RGBA8 | checked, message |
| Window: copying into its images | no | missing for some formats | the picture is drawn into it |

Limits that differ from driver to driver were read in the source code of Mesa (RADV, `anv`, NVK) or are the minimum of the specification. The numbers of NVIDIA's own driver and
of the Windows drivers were not checked against a card: vulkan.gpuinfo.org refuses programs, so somebody has to look there or run `vulkaninfo`.

## Choices that count on a real card

- **All images stay in the layout GENERAL.** That saves every mistake with layouts. On AMD cards before RDNA Mesa's driver then leaves out the compression of colours (DCC), which
  costs memory traffic, by a rough guess 5 to 10 % of the passes that draw. On later ones it does not (`radv_layout_dcc_compressed`). What AMD's own driver does was not looked up.
- **One barrier for everything** between passes (`gpu.Vk.barrier`). It waits for all that was sent before, some 45 times a frame. After compute shaders it says so, and the card
  leaves its caches for colour and depth alone. Passes that do not need each other could share one.
- **Drawn into, or written by compute shaders, or both.** Mesa's driver leaves an image that can be both without compression on AMD cards before RDNA, and on all of them if it is
  R32F. AMD's own guide speaks of cards before GCN 3. The validation layer warns of every one (`validate_best_practices_amd`). Eight images need both: `hdr` (compose writes it,
  the effects draw into it), `result` (post writes it, the 2D layer draws into it), and the four images of the surfaces, two of them twice, that take the marks of a fight. Without
  another copy of the whole picture that cannot change. Seven others are only drawn into, the three with depths in R32F among them, and say so when they are made.
- **New memory is not empty.** Images that shaders write start black and buffers start with zeros; lavapipe hands out zeros anyway, so nobody would notice it is missing.
- **Numbers that are none** (NaN, infinite) spread through pictures that are gathered over time and never go away. `sane()` in `common.glsl` stands before every write into the past.
- **Shaders are written for registers.** A ray loop is several KB of machine code: a shader calls `trace()` and `light_gets()` in as few places as possible, writes results as
  soon as they are known, and holds nothing across a ray that it can fetch afterwards. The tool in [rendering.md](rendering.md) shows the numbers.

## Measured on a real card

Measured on two server cards without a window. The NVIDIA L4 at 1920 x 1080 with `shot --speeds`, milliseconds of the card (state 24befa2 of 24 December 2026). `r_quality` 1 draws 60 % of the pixels in each direction, 2 draws
77 %, 3 and 4 all:

| Pass | start, 1 | start, 2 | start, 3 | start, 4 | gothic, 3 | lava, 3 | tech, 3 | outdoor, 3 | fight, 3 |
|---|---|---|---|---|---|---|---|---|---|
| Scene: ray structures, lamps | 0.30 | 0.33 | 0.39 | 0.34 | 0.28 | 0.29 | 0.25 | 0.22 | 0.24 |
| Surfaces | 0.18 | 0.27 | 0.57 | 0.50 | 0.58 | 0.74 | 0.58 | 0.51 | 0.51 |
| Direct light and its denoiser | 0.88 | 1.54 | 3.24 | 3.05 | 3.16 | 3.23 | 3.23 | 2.04 | 3.34 |
| Bounces, mirrors and their denoisers | 0.61 | 1.13 | 2.46 | 6.96 | 4.08 | 2.95 | 3.54 | 1.51 | 3.72 |
| Fog | 0.12 | 0.30 | 0.38 | 0.98 | 0.32 | 0.45 | 0.43 | 0.29 | 0.36 |
| Compose | 0.20 | 0.40 | 0.76 | 0.74 | 0.79 | 0.80 | 0.77 | 0.83 | 0.94 |
| Post | 0.96 | 1.06 | 1.32 | 1.17 | 1.20 | 1.28 | 1.29 | 1.16 | 1.17 |
| Together | 3.3 | 5.0 | 9.1 | 13.7 | 10.4 | 9.7 | 10.1 | 6.6 | 10.3 |

That is enough for 60 pictures a second (16.7 ms) at 1080p: at levels 1 to 3 in every view that was measured, at 4 in the only one. What the processor does for a frame, and showing it,
come on top. The views stand still, without sparks, smoke and
monsters on the move, and none has water all over the picture: a fight costs more. Level 0 took 4.2 ms at start, more than 1, because it computes every pixel; it is meant for cards
without rays. At 2560 x 1440 the same place took 9 ms at level 2, 14 at 3 and 26 at 4. After five maps the renderer held 0.6 GB of the card's memory at level 1 and 1.1 GB at 3
(there were no new skins yet).

Six places of a running game at level 4, with the gun in the hands, took 15 to 18 ms. The player's own body is nearly free in them: with `r_body` 1 and 0 the same
picture took between 0.2 ms less and 0.5 ms more.

The NVIDIA RTX PRO 6000 (state ee8e0bc, 120 frames), all passes together in milliseconds of the card:

| View and size | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| start, 1920 x 1080 | 1.13 | 1.16 | 1.43 | 1.88 | 2.87 |
| start, 2560 x 1440 | | | 2.08 | 2.92 | 4.63 |
| outdoor, 1920 x 1080 | | | | | 2.48 |
| outdoor, 2560 x 1440 | | | 1.87 | 2.59 | 4.03 |
| gothic, 1920 x 1080 | | | | | 3.44 |
| lava, 1920 x 1080 | | | | | 3.32 |
| tech, 1920 x 1080 | | | | | 3.36 |
| fight, 1920 x 1080 | | | | | 3.65 |

Of the 2.87 ms of start at level 4, bounces and mirrors take 1.25, direct light 0.54, post 0.41, fog 0.23, the scene 0.20, surfaces 0.11 and compose 0.11. This is one of the largest
cards there are: a GeForce RTX 5070 Ti, for example, has a bit more than a third of its computing units. Nobody has measured a card for players yet, so this is no promise for one.

The program needs 3.6 s from its start to the first picture on the RTX PRO 6000 and 3.3 s on the L4; maps load in 0.1 to 0.7 s.

How calm the picture is: with the world standing still, 1920 x 1080 and level 3 on the L4, a pixel changes from one picture to the next by 1.5 to 1.7 of 255 on average, film
grain and the noise of the rays together, and 1 to 10 of 10,000 pixels change by more than 8 (six views).

All these numbers come from `shot`, which draws single views without a window. The game itself has run on the L4 once, with `--measure` in a window of 1920 x 1080 on Xvfb, a screen that exists
only in memory. All five levels ran to the end and the pictures were right, but it showed only 12 to 13 of them a second, at every level. The main thread was busy 75 to 84 ms for each picture. Without a
window a whole picture takes 9 to 17 ms on this card, so most of that time must be the way to Xvfb, which cannot use the card. The card itself needed 17 to 26 ms, two to five times as
much as in the table; we think that it slows down to save power when it has to wait that long. A second run in a window of 640 x 360 fits that: 95 pictures a second at every level, the main thread busy
for 10.5 ms and the card for 4. So we do not know yet how fast the game is on a desktop with a real screen: please send us your report.

For AMD there is only a calculation. Mesa's compiler says how many cycles each shader keeps a processor of the RX 6700 XT busy (Mesa 25.0, `RADV_FORCE_FAMILY=navi22`; 80 of them at
2.42 GHz), and the size of the picture says how often. The compiler guesses that every loop runs eight times and that the caches always have what is asked for; a real card
needs more, one and a half to two times as much as a guess. Milliseconds at 1920 x 1080:

| Pass | r_quality 2 | r_quality 3 | 3 before the work on registers |
|---|---|---|---|
| Direct light: lamps, shadow ray | 1.2 | 2.1 | 3.4 |
| its denoiser (time, 4 blurs) | 0.4 | 0.6 | 0.7 |
| Bounces, one ray at half size | 0.4 | 0.7 | 0.8 |
| Mirrors, one ray at half size | 0.4 | 0.7 | 0.8 |
| their denoisers, up to full size | 0.6 | 1.1 | 1.1 |
| Fog, 160 x 90 x 64 cells | 1.1 | 1.1 | 1.4 |
| Compose | 0.2 | 0.4 | 0.6 |
| Post | 0.5 | 0.5 | 0.6 |
| Together, without drawing the surfaces and building ray structures | 5 | 7 | 9 |
| and where water fills the picture | 1.2 more | 2.0 more | 4.1 more |

With drawing and ray structures that would be 8 to 10 ms at `r_quality 2` and 12 to 15 ms at 3. The two cards cannot be compared directly, but the shares can: next to direct light,
which took a fifth more than was calculated for the other card, the L4 spent twice as much on compose and post, which move many large images, and a third on fog. For comparison, Quake II RTX, which traces more rays for each pixel, reached 44 to 57 pictures
a second at 1080p on that card in [a result that somebody uploaded](https://openbenchmarking.org/result/2311187-MVRK-RX6700X52).

The same count for the new skins, when a map loads: the smallest chip of AMD that traces rays, the one in Ryzen 7000 processors with two compute units (`raphael_mendocino`, 2.2 GHz), needs
0.02 s for a skin of 2048 x 2048, on a real one perhaps twice as much. All twelve together would be 0.25 to 0.5 s in one piece. Windows resets a card after two seconds. So each goes on its own.

What costs most, and what would still help:

1. **Bounces and mirrors at `r_quality 4`**: two rays for every pixel instead of one for four. Level 3 costs a third of it.
2. **Direct light.** Every lamp that reaches a place is added up exactly for every pixel, then one ray, then five passes against its noise at full size.
3. **Water**, but only where it is seen. Up to four rays for each pixel. At `r_quality 2` the ray through the surface could stay away where the picture already shows what lies behind.
4. **Fog** on AMD cards, if the calculation is right. Every one of the 921600 cells adds up all its lamps in every picture. Half of them in turn would do, as the shares are gathered over time anyway.
5. **Post** hardly depends on `r_quality`, as it works at the size of the window: nineteen steps in a row, and three images of 16 MB written and read again. Probably
   memory and waiting limit it, not calculation.
