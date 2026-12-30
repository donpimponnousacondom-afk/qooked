# How Qooked draws

The renderer turns the client's scene (`q.Scene`, `pkg/q/src/scene.blood`) and a list of 2D pieces into a picture. It is new code; nothing
of Quake's own renderers is left except the numbers that make things look right. It draws surfaces with the graphics pipeline and
gets shadows, bounced light and mirror images from rays (`VK_KHR_ray_query`). Without ray hardware it falls back to Quake's light
maps with the same materials, sky, fog and post processing.

Aims, in this order: the game stays readable and plays the same; it looks consistent, every object goes through the same materials and the
same light; it is fast: 60 frames a second at 1080p on an RTX 3060 or RX 6700 XT.

## A frame

| # | Pass | File | Reads | Writes |
|---|---|---|---|---|
| 1 | Geometry: camera, poses of models (compute), ray structures | `geometry.blood`, `pose.comp` | scene, models | tables, `tlas` |
| 2 | Lights: styles, moving lights | `lights.blood` | scene | `lights`, light grid |
| 3 | Sky as light | `sky.blood`, `sky_*.comp` | sky texture or `.hdr` file | `env` |
| 4 | Surfaces: nearest solid one, then nearest see-through one | `gbuffer.vert/.frag`, `front.vert/.frag` | tables, materials | `gb_*`, `fr_*` |
| 5 | Direct light with traced soft shadows, denoised | `direct.blood`, `direct_*.comp` | `gb_*`, light grid | `direct_diff`, `direct_spec` |
| 6 | Bounces, sky light, occlusion, mirrors, denoised | `indirect.blood`, `indirect_*.comp` | `gb_*`, light maps, `env` | `indirect_diff`, `indirect_spec` |
| 7 | Fog with light in it | `fog.blood`, `fog_*.comp` | lights, rays | `fog` |
| 8 | Compose: light times surface, sky, water and glass, fog | `compose.blood`, `compose.comp`, `water.glsl` | all of the above | `hdr` |
| 9 | Effects: particles, sprites, lightning, explosions | `effects.blood`, `fx_*` | scene, lights | `hdr` |
| 10 | Post: antialiasing over time (and upscaling), motion blur, bloom, exposure, tone mapping, grading | `post.blood`, `post_*.comp` | `hdr`, `gb_motion`, `gb_viewz` | `history`, `result` |
| 11 | 2D layer | `overlay.blood` | quads, pictures | `result` |

`Renderer.frame` in `renderer.blood` calls them. Every pass is a struct with `new` (pipelines), `resize` (images of the frame's size) and
`run`.

## Conventions

- **Space.** Quake's: x forward, y left, z up, one unit is about 2.5 cm. Angles in degrees: pitch (down is positive), yaw, roll.
- **Depth** is reversed: `gb_depth` = near / view depth, 1 near the eye, 0 far away, compared with GREATER_EQUAL. For everything else use
  `gb_viewz`: the distance along the view direction in units, `SKY_Z` for the sky. `view.glsl` turns pixels into places and back.
- **The gun** has its own depth range so that it never sticks in walls: its `gb_viewz` is true, its `gb_depth` is not. Rays never hit it
  (mask GUN). Rays that start on it start half way to the eye, otherwise it goes dark when it pokes into a wall.
- **The player's own body** (`Scene.body`, and `Scene.body_saw` in its hands) is there for rays alone (mask BODY) and never drawn: the eye
  is in its head. Shadow rays from surfaces, bounces and mirrors meet it. Rays from the eye, also through water, those that start on the gun,
  those of the fog and those to the player's own lights pass through it. `LIGHT_OWN` are his flash, his powerups, his saw, his lightning, and
  whatever shines from inside of him: a rocket that he fires, a lamp that he walks through. `body_mask()` and `shadow_mask()` in `rays.glsl`
  decide. `r_body 0` leaves it out.
  - The client lets it step back from a wall that its gun would stick in. When the gun points past a corner, that wall is there or gone from
    one picture to the next. So the body goes evenly, and its shadow with it: back in 1/20 s at most, because the gun is in the wall until
    then, and forward again in 1/10 s. A turn of the view counts like time, 29 degrees for the whole way. Without that he would see his own
    dark outline on a wall right before him when he turns to it quickly, and while everything turns nobody sees the shadow jump. For the same
    reason the body never follows him towards a wall, not even when an explosion throws him. After a cut it stands where it belongs at once:
    a new map, a loaded game, a new life, a teleporter, the chase camera, an intermission.
  - A rocket can leave only the head of the player (`h_player.mdl`; every `h_*.mdl` counts). The eye is inside of it then, and its shadow
    would lie on most of the picture: no body until the next life. Every other model stays, also one that a mod gives him, and the eyes
    (`eyes.mdl`) that are all one sees of him with the Ring of Shadows. Their shadow is too faint to notice.
- **Jitter.** The picture is drawn shifted by `jitter` pixels. `px_uv()` takes that out again, `gb_motion` holds none.
- **Colour.** Textures are display values; `to_linear()` is a 2.2 power, as Quake's palette wants, not sRGB. All light is linear, with the
  primaries of sRGB. 1.0 is paper white: a white wall with a light map value of 128.
- **Light.** Diffuse light is passed around as irradiance / pi, so `light * base colour` is what one sees. Shine is radiance.
- `out = base * (1 - metal) * (direct_diff + indirect_diff) + direct_spec + indirect_spec * (F0 * x + y) + glow`, with x, y from `env_brdf()`.
  The cavity of the material darkens indirect light only.
- **Light maps** (`lightmap()` in `rays.glsl`) already hold all lights of the map with their bounces. They light what rays hit, so a bounce or a
  mirror image costs one ray and is free of noise. The surfaces one sees directly get their light from the lamps themselves.
- **Noise.** `blue()` for the first random numbers of a pixel, `rnd()` for more.
- **Shaders** start with `#version 460` and `#extension GL_GOOGLE_include_directive : require`, then `common.glsl`, then `PUSH(...)`, then the other headers
  they need (`rays.glsl` last but `material.glsl` and `lights.glsl` before it). Groups of 8 x 8. Push constants: at most 30 numbers.
  Names start with the pass: `direct_shadow.comp`, `post_bloom_down.comp`.
- **`discard`** stands only in `main()`, as `if (...) discard;`, outside of every other branch, loop and switch and before the first `return` inside
  of one. `tools/shaders.sh` refuses any other, and `tools/ci/discard.sh` tests that it does. AMD's cards run pixels in groups of 64. When the last
  pixel at work in a group is thrown away while others have returned before or wait in another branch, the code of AMD's compiler goes on with
  nobody, reads the address of the next image out of old registers, and the graphics driver goes down. Effects return with a colour of 0
  instead, which leaves the picture as it was (`fx_saw.frag`).
- `tools/shaders.sh` compiles everything into `assets/qooked/shaders/`; the game loads `shaders/<name>.spv` from its game files. `check_headers.comp`
  uses every shared header, so a broken header shows at once.
- **Nothing new in the middle of a fight.** To make an image, a buffer or a ray structure takes time just when a player has none to spare. So images are
  made with the size of the picture (`resize`), and with the map come the materials of all that it may show, the room for posed corners, and ray
  structures for the player's own body and for what flies. `gpu.Vk.stats` counts everything that was ever made in `made`; `build/shot --play --made`
  names each picture that made something. `renderer_made_tests.blood` takes and fires every weapon and wants nothing new. What is left: a ray
  structure for a monster that comes into sight, the skin of a player who joins with other colours, and tables that a mod outgrows.
- **Buffers** that change every frame have one part for each `gpu.Vk.frame_index()`, or are GPU buffers filled with `put_*`.
- Images stay in one layout; call `gpu.Vk.barrier()` after a pass whose results the next one reads (`over()` does).

## Images that passes share

Handles are in `fr.d.img` and `F.img`. Formats and meaning stand in `common.glsl`. Who writes them:

| Image | Written by | Size |
|---|---|---|
| `gb_*`, `prev_*`, `fr_*` | geometry | rendered size |
| `direct_diff`, `direct_spec` | direct | rendered size |
| `indirect_diff`, `indirect_spec` | indirect | rendered size (traced at half size, brought up to full size by its denoiser) |
| `env`, `env_mips` | sky | cube, 256, all mips |
| `fog` | fog | 3D grid |
| `noise` | direct | 128 x 128 |
| `hdr` | compose, then effects | rendered size |
| `history`, `result` | post | window size |

A pass that finds a handle 0 leaves that part out (no light: use `lightmap` or a plain guess), so that every pass can be worked on while others are
not finished.

## The passes in more detail

**Surfaces.** One draw per thing and part (solid, fence, liquid, sky). The fragment shader calls `material_sample()` and `material_parallax()`. Textures
of maps move by `tex_now`. Liquids that are opaque (lava, or water when the map was not made for clear water) go into the `gb_` images, others and glass into
the `fr_` images. Models are blended between two poses in `pose.comp` with positions of this frame and the last, so that they have true motion. Models with
alpha are drawn with a noise pattern that antialiasing smooths out.

Without rays (`FRAME_RAYS` is off) `gbuffer.frag` adds the light map to `gb_glow`, already multiplied with the colour: the passes for light then leave the
light of the map alone. After the front surfaces are drawn `gb_depth` holds the nearest of both; `gb_viewz` stays with the solid one.

**Rays.** One structure per map part and door (built once, compact), one per monster (moved every frame). Things that hold a light (torches, flames) have
the mask LAMPS and throw no shadows. The sky is its own part: rays that reach it see the sky, and the sun's shadow rays end there.

**Lights.** Every entity with a `light` key or a class name that starts with `light` is a lamp: a ball of radius 8 whose brightness follows from its level
(`lights.glsl`). `wait`, `delay`, `_color`, `mangle`, `angle`, `_softangle`, `_surface`, `_sunlight`, `_sunlight2`, `_sun_mangle`, `_sunlight_penumbra` of the light tools
are read too. A grid over the map lists the lamps that can reach each cell, sorted out with the map's visibility data.

**Direct light** adds up all lamps of the cell without shadows, exactly and without noise. Then it picks one lamp by its share of that sum and traces one ray to a random
point on its ball. The share of the light that arrives (a number for each colour, at most 3) is all that is noisy. It is denoised over time and space and multiplied
with the exact sum. Flickering lamps therefore flicker at once.

**Indirect light.** One ray per pixel into the hemisphere, at half size: what it hits is lit by its light map, the moving lights and its own glow (`hit_light()`), or it
sees the sky. One ray into the shine of the surface for all that is smoother than `mirror_rough`; rougher surfaces take `env` and the bounces. Both are
denoised over time and space.

**Compose** works in three steps. `compose_solid.comp` puts light and solid surfaces together in a picture of its own. `water_prep.comp` finds out, once for 8 x 8
pixels, what a liquid must know about its surroundings: the light on it, how far the walls are, its average colour, and where lava heats the air. `water_front.comp`
looks through liquids and glass at the solid picture, adds the air and writes `hdr`. `hdr.a` tells antialiasing how much a pixel changes by itself: 0 not at all, 1 so
much that its past is worthless.

**Water** bends what lies behind it, takes light away with depth in the colour of its texture, scatters some, mirrors with Fresnel's law and gathers light in moving lines
on the ground. Its waves (`water_wave()` in `water.glsl`) keep Quake's swing of 8 units, 128 units long, 6.4 seconds; waves finer than a pixel become roughness. A pixel of
water costs a ray through it (from r_quality 2 on; else it searches the picture), one mirrored ray and one for each of at most two lamps that glint. How clear it is: `r_wateralpha`
if that is below 1 (0.99 is opaque), else the map's `_wateralpha`, `_slimealpha`, else 0.6 and 0.85. In maps whose visibility data was not made for clear water it is opaque and belongs to the
solid surfaces. Lava glows and lights its room: its glow is changed by a drifting crust. Slime is thick and slow, teleporters are windows into a deep place.

**Post** keeps Quake's darkness: exposure moves within narrow limits (see Balance), bloom only comes from what is really bright, motion blur is short and never touches the gun
while the camera rests. Settings can turn each part off. With HDR output, paper white stays at `r_sdr_white` nits and only highlights go up to `r_hdr_peak`.

## Balance

The numbers that decide how everything looks together, and why they are what they are. The yardstick was the original game from the same places:
mean light between 1.1 and 2 times as much, at least 0.9 times as colourful, black where it is black.

- **Exposure** (`post_exposure.comp`) leaves the picture as the mapper lit it around a middle brightness of 2^-7 (a dim hall). Darker places are opened, a
  cave at 2^-10 by one stop, a black duct by one and a half: one has to see the floor. Lit places get a third of a stop, which gives back what relief and small shadows take from the light
  map. Glare is taken back by half a stop at most.
- **Toe** (`post_curve.glsl`): what is nearly black gets blacker, but a wall at a thousandth of white stays a wall.
- **Haze** (`fog_sum.comp`) shows as halos and shafts where light is strong and leaves the dark alone. Quake's walls send back one to five hundredths of
  the light; an even haze is as bright as they are and turns every dim room grey. It ends after about 900 units, so that a night sky stays black.
- **A map's fog** takes the brightness of the sky one sees, not of the light the mapper gave the sky: that can be many times stronger, and the mist became a
  white sheet. Above the horizon most of the fog leaves the clouds alone.
- **Sky** (`sky_look.blood`, `sky.glsl`): the light it gives is the mapper's, but what one sees is on average as bright as the texture. Soft edges and noise cost half of the
  clouds' contrast, so the shader gives it back. A black sky stays black: only its stars shine.
- **Lamps** (`lights_fit.blood`) are fitted to 14,000 places of the light map and to a few more around each lamp. A lamp starts with the strength of its entity and the colour of the light map
  around it and leaves that only as far as the places demand (`TRUST`), so that torches of one kind stay alike and none dies because the only place that knows it lies in
  the shadow of its own bowl. Spots without `_softangle` have soft edges, as in the light maps.
- **Light that no lamp explains** (`light_rest()`, `LightGrid.add_rest`) is kept per cell of 64 units. Places in glaring light count less in it than dark ones, the ground of
  slime and lava pools not at all, and a surface reads it half a cell in front of itself: otherwise a walkway above a pool shines green.
- **Lamps near glowing textures** (`lights_color.blood`) take a part of the texture's colour only when the texture is a light: a third of it glows, or its name says
  so. Buttons and screens with a few bright pixels tint nothing.
- **Explosions and flashes** (`moving_entry`) are as strong as in Quake and care little for angles: they light the whole room, not a spot below them.
- **Metal** (`mat_make.comp`) mirrors in the hue of its picture. A grey share, however small, is more than the colour of Quake's dark brown and green iron.
  Tiles are polished stone: as metal the floors of the base lost their brown.
- **Lava** is shown at 3.3 times white, so that its crust still has a pattern. What it lights gets a little more, and yellower (`LAVA_HEAT`), or everything around
  it turns one flat red.
- **Liquids** keep a trace of light of their own, because Quake never lit them; slime more, with scum that drifts on it. From inside, water hides half
  of what is 600 units away, no more: Quake's water was only a tint. Its murk gives back up to a fifth of the light in it and a little of its own, and the eye opens one and a half times as wide,
  because the original lifts the darkest places with a brown veil over the whole view: without that, half of its lakes are black.
- **Without rays** (`r_rt 0`, `r_quality 0`) the picture has to stay within a fifth of the ray traced one. Joints of the relief darken the light map (`direct_flat.comp`), a
  map's fog is lit a little everywhere (`BLIND`), liquids take the light of the ground below them and glitter only with lamps that one can see. Halls with large lava pools miss the fifth: there
  the light map gives the walls more than our bounced light, and the picture is up to a half brighter.
  At the start of six maps it was 0.84 to 1.09 times as bright in four, 0.7 in front of a wall of `lq_e3m1`, and 1.5 in the nearly black room of `lq_e4m3`. Water and slime that one cannot see through get at least a quarter of the light of a normal wall:
  no light map covers them. A map without any light data is evenly lit in every mode, as bright as Quake shows it.
- **The gun** never gets less light than Quake gives it (24 of 255), or it is a black shape in a dark room.
- **Ammo and health boxes** (`ITEM_GLOW`) keep a third of the light map that Quake gives them wherever they lie. With rays alone a box in a corner without a lamp
  was a black hole with bright edges.

## Settings

`r_quality` chooses a level; the other `r_` cvars (`pkg/q/src/cvar.blood`) refine it.

| r_quality | Rendered size | Shadow rays | Bounces and mirrors | Mirrors up to roughness | Fog grid | Textures |
|---|---|---|---|---|---|---|
| 0 | full | none, light maps | none, sky only | - | small | 2x |
| 1 | 60 % | 1 | half size, 1 ray | 0.35 | small | 2x |
| 2 | 77 % | 1 | half size, 1 ray | 0.45 | medium | 2x |
| 3 | full | 1 | half size, 1 ray | 0.55 | medium | 4x |
| 4 | full | 2 | full size, 2 rays | 0.7 | large | 4x |

New skins (`assets/qooked/textures/list.txt`, `r_newtextures`) are as large as their files, 2048 x 2048 at the most, and below level 2 four times as wide as the old
ones. All of them together may take an eighth of the card's memory, `Info.memory_mb`. If that is too little they are half as wide and high, a quarter of the bytes, and
so on: twelve skins take 736 MB at full size (on cards with 5.8 GB and more), 184 MB at half and 35 MB at a quarter. The console says what came of it when the first map
loads. Materials are made in portions: one submission has no more pixels than one such skin (`AT_ONCE` in `materials_make.blood`), and the next one waits for it, so that the working images
of one skin at a time are alive and not those of a dozen, 0.7 GB.

`r_skyhdr NAME` puts the panorama `gfx/env/NAME.hdr` in the place of every map's sky (menu: Graphics, Sky); `0` draws the sky from the map's texture.
`tools/get-skies.sh` fetches four: `moon`, `night_clouds`, `storm`, `dusk`. Its sun or moon becomes the map's sun with real shadows and is taken out of the cube,
so that it counts once. The whole is as strong as the drawn sky and the map's sun were for a floor in the open, so rooms stay as the mapper lit them. The ground of
the photo turns into haze. `sky_pano.blood` has the maths. A panorama with the name of a map's own sky replaces only that one, without any setting. The name can also
come from the map's `sky` key, from the server (`svc_skybox`) or from the command `sky NAME`, at any time. Sky boxes of six pictures cannot be shown; the console says so.

`r_fog 0` takes away the haze, but not the fog of a map and not the colour of the water around the eye. `r_slimealpha` between 0 and 1 is for slime what `r_wateralpha`
is for water. These settings of QuakeSpasm can be set, but change nothing: `r_lavaalpha` (lava is never clear), `r_telealpha`, `r_skyfog` (see Balance).

`r_debug` shows one image instead of the picture (1 base colour, 2 normal, 3 roughness and metal, 4 motion, 5 depth, 6 direct light, 7 indirect light, 8 mirrors, 9 fog,
10 glow, 11 light map, 12 number of lamps, 20 colour times light map, 21 normal of the face, 22 what a ray through the pixel hits, 23 its error in depth, 24 the front
surface). `r_reference 1` traces full paths and gathers them while the camera rests: the truth to compare with, and good for
pictures. `r_speeds 1` prints the milliseconds of each pass.

Bounced light: `r_gi 0` turns it off, `r_gi_scale` multiplies it. `r_bounce_scale` says how bright textures count when light bounces off them: 0 as painted (two to
five hundredths for most stone, so bounces hardly show), 1, the default, as bright as real stone (a mean of 0.18) in the texture's own hue. `r_reference 2` shows what the bounces and
mirrors aim at (one ray each, without a denoiser); `build/lab aim FILE` gathers that and `build/lab try FILE` measures how far off they are.

## Working on it

```sh
tools/shaders.sh                                   # after every change in pkg/render/shaders
tools/heavy blood build shot.main -o build/shot    # draws pictures without a window or a graphics card
build/shot --map lq_e1m1 --at "177 -471 217" --angles "26 269 0" --size 640x360 --frames 32 --out out/fight.png
build/shot --play --map lq_e1m1 --script "10 god; 20 impulse 9; 34 +attack" --pics "40 60" --out out/play.png    # the running game
blood test pkg/render -k "scene:"                  # rays meet what is drawn, maps leave nothing behind
```

How a shader fares on a real card can be seen without one: Mesa's driver for AMD compiles for any of its chips and tells how many instructions and registers it took. No
shader may use scratch memory or more than 132 vector registers.

```sh
blood build pipelines.main -o build/pipelines
RADV_FORCE_FAMILY=navi22 VK_DRIVER_FILES=/usr/share/vulkan/icd.d/radeon_icd.json build/pipelines    # also navi21, navi31, navi33, navi10, polaris10
```

Which cards the game runs on, and what it does on those that lack something: [hardware.md](hardware.md).

`shot` lies in `pkg/shot`, with `lab.main` (bounced light against the truth) and `proof.main` (lamp light against the truth), which take the same options.
`--validate` fails on any message of the validation layer, `--also "lq_e2m4 lq_e2m5"` loads maps one after the other and tells what stays in memory, `--dump FILE`
writes the depth of each pixel.

Six views are the yardstick (field of view 90 across, time 1.0): `lq_e1m4` -2544 -3984 -114 / 0 90 0 (start, with the gun); `lq_e4m3` 968 -2568 1288 / 15 150 0 (gothic
hall); `lq_e1m7` 544 -1072 -840 / 15 90 0 (lava); `lq_e3m1` -328 360 232 / 0 -45 0 (tech base); `lq_e3m2` -1592 -1104 616 / 0 60 0 (outdoors); `lq_e1m1` 177 -471 217 /
26 269 0 (fight, an explosion light of radius 350 at 173 -696 107).

What a good picture is: dark where Quake is dark (indoors 0.4 to 2 % of white on average) but never a black hole, lamps that light their surroundings the way the
mapper meant, stone that looks like stone, shine only where something is wet, polished or metal, crisp edges, no crawling noise, no ghosts behind monsters.

## Sources

Light formulas and many choices come from [Hexenlicht](https://github.com/zerga/hexenlicht) and [Quake II RTX](https://github.com/NVIDIA/Q2RTX), both
GPL-2.0-or-later. Every file that ports code says so at its top.
