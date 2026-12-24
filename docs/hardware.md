# Which graphics cards Qooked runs on

Nobody who wrote this renderer had a graphics card at hand. It was drawn and checked on lavapipe, Mesa's Vulkan on the processor, and compiled for AMD cards with
Mesa's driver without a card behind it. What follows is what the program asks for, compared with what drivers offer according to their source code and the Vulkan
specification. If it does not start or looks wrong on your card, please report the text it prints.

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
- **Memory**: about 1.5 GB at 1080p and `r_quality 2`. Below 4 GB take `r_quality 1`, whose textures are half as large as those of 3 and 4.
- **Too slow?** `r_quality 1` or `r_renderscale 0.6`. `r_speeds 1` prints what each pass costs.

## What the program asks of Vulkan

"Checked" means: looked at when the program starts, with a message or another way if it is not there.

| What | Needed | Drivers | If not |
|---|---|---|---|
| Vulkan version | 1.3 | all of the table above | checked, message |
| Buffer addresses, scalar layout, timeline semaphores, dynamic rendering, synchronization2, 64-bit integers | yes | all | checked, message |
| Images in one table, bound late, index differs from pixel to pixel | 8192 sampled and 8192 writable | the specification asks for 500000 where descriptor indexing is offered | checked, message |
| Writing images without a format in the shader | yes | all | checked, message |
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

- **All images stay in the layout GENERAL.** On AMD cards before RDNA 3 the driver then keeps images that compute shaders write without colour compression (DCC), and depth is
  compressed only for as long as it is drawn. It costs memory traffic, by a rough guess 5 to 10 % of the passes that draw, and saves every mistake with layouts.
- **One barrier for everything** between passes (`gpu.Vk.barrier`): the card runs dry about 45 times a frame, some 0.2 ms in all. Passes that do not need each other could share one.
- **New memory is not empty.** Images that shaders write start black and buffers start with zeros; lavapipe hands out zeros anyway, so nobody would notice it is missing.
- **Numbers that are none** (NaN, infinite) spread through pictures that are gathered over time and never go away. `sane()` in `common.glsl` stands before every write into the past.
- **Shaders are written for registers.** A ray loop is several KB of machine code: a shader calls `trace()` and `light_gets()` in as few places as possible, writes results as
  soon as they are known, and holds nothing across a ray that it can fetch afterwards. The tool in [rendering.md](rendering.md) shows the numbers.
