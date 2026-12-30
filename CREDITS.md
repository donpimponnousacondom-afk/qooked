# Credits

Qooked stands on other people's work. This page names it, with its licence. Files that contain or follow the work of others say so at the top as well.

Qooked itself is free software under the GNU General Public License, version 2 or (at your option) any later version ([LICENSE](LICENSE)). Its own code comes from the contributors to this repository. Most of it was written by Claude, an AI made by Anthropic; the commits say so.

## The game

| What | By | Licence |
|---|---|---|
| [Quake](https://github.com/id-Software/Quake), the source code of 1996 and 1997 | id Software: copyright (C) 1996-1997 Id Software, Inc. | GPL-2.0-or-later |
| [QuakeSpasm](https://github.com/sezero/quakespasm), the C program that Qooked is ported from and compared with (version of 22 December 2026, commit `45ceb518`) | copyright (C) 1996-2001 Id Software, Inc., 2002-2009 John Fitzgibbons and others, 2007-2008 Kristian Duske, 2010-2026 QuakeSpasm developers, O. Sezer and others | GPL-2.0-or-later |
| [vkQuake](https://github.com/Novum/vkQuake): how to run the picture faster than the server | Axel Gneiting and others | GPL-2.0-or-later |
| [DarkPlaces](https://github.com/DarkPlacesEngine/darkplaces): numbers and behaviour of the functions that mods look for with `checkextension`, some of them first in ZQuake | copyright (C) 2000-2021 DarkPlaces contributors | GPL-2.0-or-later |
| [Ironwail](https://github.com/andrei-drexler/ironwail): whoever has his feet in a lift by a rounding error goes along (`sv_gameplayfix_elevators`) | Andrei Drexler and others | GPL-2.0-or-later |
| [Quake III Arena](https://github.com/id-Software/Quake-III-Arena): the idea that a wall which a player meets twice pushes him away a little | copyright (C) 1999-2005 Id Software, Inc. | GPL-2.0-or-later |
| [LibreQuake](https://github.com/lavenderdotpet/LibreQuake): the free game data that we play and test with (v0.09-beta), its QuakeC in the folder `qc`, the frames of the chainsaw's icons, the letters of the menu's title and of its line ULTRAQOOKED, and the skins of its weapons and dog, out of which the finer ones in `assets/qooked/textures` are made | contributors to LibreQuake, with parts of [Freedoom](https://github.com/freedoom/freedoom) | art, sound and maps BSD-3-Clause; QuakeC, `progs.dat` and `pop.lmp` GPL-2.0-or-later |
| Recordings of wind, cloth, leather, wings, boots, jets of air and passing cars, out of which `tools/assets/make_rush_sounds.py` makes the sound of speed: clips of [FSD50K](https://zenodo.org/records/4060432) by Eduardo Fonseca and others, first published on [Freesound](https://freesound.org). [SOURCES.tsv](assets/qooked/sound/ultra/SOURCES.tsv) names every clip | 1histori, 961_Studios, ani_music, Caitlin_100, carrigsound, ciaranm758, Claudio3R, dersinnsspace, ghettovan, Iamgiorgio, otreck, Ownederd, Planet-Leader, qubodup, Ryding, SamuelGremaud, sturmankin, Tomycatts | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| Recordings of chainsaws, chains, meat, steel and stone, out of which `tools/assets/make_saw_sounds.py` makes the voice of the chainsaw: clips of [FSD50K](https://zenodo.org/records/4060432) by Eduardo Fonseca and others, first published on [Freesound](https://freesound.org). [saw_SOURCES.tsv](assets/qooked/sound/weapons/saw_SOURCES.tsv) names every clip | Alexbuk, anim4tion564, esperri, fkurz, gprosser, Infernus2, ivolipa, Jedo, ldezem, melliug, mickyman5000, ProductionNow, spookymodem, Stefan021, thomaspettigrew, wjoojoo | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |

The finer skins in `assets/qooked/textures` were made from the old ones (LibreQuake's, and our own for the chainsaw) with OpenAI's image model gpt-image-2.6-sunburst and then aligned and colour matched by scripts. [assets/qooked/CREDITS](assets/qooked/CREDITS) says so for the files.

Pictures in `docs/images`, demos and recorded games for the tests show and hold parts of LibreQuake too.

The chainsaw, its model and QuakeC, was made from nothing for Qooked: no picture or model of anybody else, nothing from DOOM either; only the frames around its icons are LibreQuake's. Its voice comes from recordings of real chainsaws, see the table. [assets/qooked/CREDITS](assets/qooked/CREDITS) has the details for every file there.

Quake is a trademark of its owner. This project has no connection to id Software, ZeniMax or Microsoft, and contains no data of the original game.

## The picture

| What | By | Licence |
|---|---|---|
| [Quake II RTX](https://github.com/NVIDIA/Q2RTX): light formulas | copyright (C) 2018 Christoph Schied, 2019 NVIDIA Corporation | GPL-2.0-or-later (as its renderer's files say) |
| [Hexenlicht](https://github.com/zerga/hexenlicht): the strength of moving lights, fitting lamps to light maps | its authors | GPL-2.0-or-later |
| [ericw-tools](https://github.com/ericwa/ericw-tools), which continue id Software's light tool: what the light keys of a map mean, and how a lamp fades | copyright (C) 1996-1997 Id Software, Inc., Eric Wasylishen and others | GPL-2.0-or-later |
| [FidelityFX Super Resolution 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR): the sharpening filter RCAS; the idea of EASU for enlarging textures | Advanced Micro Devices, Inc. | MIT |
| [Baking Lab](https://github.com/TheRealMJP/BakingLab): tone curve 4 (ACES), fitted by Stephen Hill | MJP and David Neubelt | MIT |
| [Minimal AgX](https://web.archive.org/web/2024/https://iolite-engine.com/blog_posts/minimal_agx_implementation): tone curve 3, after [AgX](https://github.com/sobotka/AgX) by Troy Sobotka | Benjamin Wrensch | MIT |
| [stb_image](https://github.com/nothings/stb): the numbers of the integer inverse DCT in the JPEG reader, a transform of Loeffler, Ligtenberg and Moschytz; colours as [libjpeg](https://ijg.org) computes them | Sean Barrett and others | public domain |

Ideas came from these papers and talks:

- Bruce Walter and others, "Microfacet Models for Refraction through Rough Surfaces" (2007), for GGX; Christophe Schlick, "An Inexpensive BRDF Model for Physically-based Rendering" (1994)
- Brian Karis, "Real Shading in Unreal Engine 4" (2013), "Physically Based Shading on Mobile" and "High Quality Temporal Supersampling" (2014); Dimitar Lazarov, "Getting More Physical in Call of Duty: Black Ops II" (2013)
- Sébastien Lagarde and Charles de Rousiers, "Moving Frostbite to Physically Based Rendering" (2014)
- Eric Heitz, "Sampling the GGX Distribution of Visible Normals" (2018); Jaroslav Křivánek and Mark Colbert, "GPU-Based Importance Sampling", GPU Gems 3 (2007)
- Michael Toksvig, "Mipmapping Normal Maps" (2005)
- Tomasz Stachowiak, "Stochastic Screen-Space Reflections" (2015)
- Christoph Schied and others, "Spatiotemporal Variance-Guided Filtering" (2017)
- Jorge Jimenez, "Next Generation Post Processing in Call of Duty: Advanced Warfare" (2014) and "Filmic SMAA" (2016); Jimenez and others, "Practical Realtime Strategies for Accurate Indirect Occlusion" (2016)
- Morgan McGuire and others, "A Reconstruction Filter for Plausible Motion Blur" (2012)
- Marco Salvi, "An Excursion in Temporal Supersampling" (2016); Lei Yang and others, "A Survey of Temporal Antialiasing Techniques" (2020)
- Timothy Lottes, "FXAA" (2009); John Hable's film curve of Uncharted 2 (2010)
- Robert Ulichney, "The void-and-cluster method for dither array generation" (1993); Martin Roberts, "The Unreasonable Effectiveness of Quasirandom Sequences" (2018), for the sequence R4
- Melissa O'Neill, "PCG" (2014), in the form of Mark Jarzynski and Marc Olano, "Hash Functions for GPU Rendering" (2020); Ken Perlin, "Improving Noise" (2002)
- Tom Duff and others, "Building an Orthonormal Basis, Revisited" (2017)
- L. G. Henyey and J. L. Greenstein, "Diffuse radiation in the galaxy" (1941), for light in mist
- Greg Ward, "Real Pixels", Graphics Gems II (1991), and the notes of Radiance on its file format `.hdr`

### Photographed skies

They come from [Poly Haven](https://polyhaven.com) and are in the downloads, but not in this repository; `tools/get-skies.sh` fetches them. Licence: [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

| Name in the game | Panorama | By |
|---|---|---|
| moon | [Kloppenheim 02 (Pure Sky)](https://polyhaven.com/a/kloppenheim_02_puresky) | Greg Zaal; sky edits by Jarod Guest |
| night clouds | [Kloppenheim 07 (Pure Sky)](https://polyhaven.com/a/kloppenheim_07_puresky) | Greg Zaal; sky edits by Jarod Guest |
| storm | [Overcast Soil (Pure Sky)](https://polyhaven.com/a/overcast_soil_puresky) | Sergej Majboroda; sky edits by Jarod Guest |
| dusk | [Belfast Sunset (Pure Sky)](https://polyhaven.com/a/belfast_sunset_puresky) | Dimitrios Savva (photography), Greg Zaal (processing); sky edits by Jarod Guest |

## The music of ULTRAQOOKED

The nine songs in `assets/qooked/music` were written for Qooked and are part of it (GPL-2.0-or-later): by Claude, like most of the code. Every note is text in [tools/music](tools/music), and that program plays them. It uses the work of these people:

| What | By | Licence |
|---|---|---|
| [Pulsefern](https://github.com/intra-secdsm/pulsefern) 0.2.0, which plays the notes. `tools/music/src/notation.rs` is its notation with our additions | copyright (c) 2026 Pulsefern contributors | [MIT](tools/music/LICENSE-PULSEFERN) or Apache-2.0 |
| [Big Rusty Drums](https://github.com/sfzinstruments/karoryfer.big-rusty-drums): single strokes of its drums and cymbals. [SOURCES.tsv](tools/music/samples/cc0/SOURCES.tsv) names every file | Karoryfer Lecolds | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [Versilian Community Sample Library](https://github.com/sgossner/VCSL): claps, clash cymbals, an anvil, a brake drum. The same list names the files | Versilian Studios and contributors | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| Recordings of pans, steel, knives, doors, clocks, fire and steam: clips of [FSD50K](https://zenodo.org/records/4060432) by Eduardo Fonseca and others, first published on [Freesound](https://freesound.org). [SOURCES.tsv](tools/music/samples/kitchen/SOURCES.tsv) names every clip | 13FPanska_Novotny_Stepan, Adam_N, AlaskaRobotics, davidh4976, Denys, editor_adp, egolessdub, Glitchedtones, Jbricker1997, Joedozer, joseph.larralde, kellyconidi, kretopi, ldezem, megashroom, Necrosensual, PlayPauseAndRewind, ryancacophony, scalywhale, suzenako, toiletrolltube, wilhellboy | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [eSpeak NG](https://github.com/espeak-ng/espeak-ng), which speaks the words of the robot | its authors | GPL-3.0-or-later; it is a tool, no part of it is here |

## The trailers

`tools/film` makes it out of pictures and sounds of our own engine. Maps, monsters, sounds and the music (`track02`) are LibreQuake's: BSD-3-Clause, copyright (c) 2019-2023 contributors to the LibreQuake project. Its credits name Futuretime23, Markie Music and John S. Weekley (PRIMEVAL) as musicians, but not who made which track. The letters are [Cantarell](https://gitlab.gnome.org/GNOME/cantarell-fonts), SIL Open Font License 1.1; the font is not part of this repository. The sky over the castle is `moon` from the table above.

`tools/film/ultra` makes the trailer of ULTRAQOOKED in the same way, with the maps, monsters and sounds of LibreQuake. Its music and the sounds between the scenes come out of `tools/music` and the recordings named above. The large letters are drawn by the program, the small ones are Cantarell.

## In the program

| What | Licence |
|---|---|
| [Blood](https://github.com/anomalyco/blood), the language with its standard library, copyright (c) 2026 Anomaly. Its guide for writing Blood is in `.claude/skills/blood` | MIT, with parts by others |
| [SDL 3](https://github.com/libsdl-org/SDL): window, input, sound card, copyright (C) 1997-2026 Sam Lantinga and others | zlib, with parts by others |
| [mingw-w64](https://www.mingw-w64.org), only in the version for Windows: the first steps of the program and a few functions of its C library, copyright (c) 2009-2013 by the mingw-w64 project | [its own](tools/release/windows/mingw-w64.txt), much like BSD, with parts by others |

The folder `licenses` of every download holds their full texts. The decoder for music was written from the [Vorbis I specification](https://xiph.org/vorbis/doc/Vorbis_I_spec.html) of the Xiph.Org Foundation.

## Tools

They help to build and test Qooked and are not part of it.

| What | Used for | Licence |
|---|---|---|
| [FTEQCC](https://github.com/fte-team/fteqw) | compiles the QuakeC | GPL-2.0-or-later |
| [glslang](https://github.com/KhronosGroup/glslang), [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools), [Vulkan headers](https://github.com/KhronosGroup/Vulkan-Headers), [validation layer](https://github.com/KhronosGroup/Vulkan-ValidationLayers) by Khronos and LunarG | shaders, checks of Vulkan | BSD-3-Clause and others, Apache-2.0, the headers also MIT |
| [Mesa](https://mesa3d.org) with lavapipe | draws the test pictures on the CPU | MIT |
| [ShellCheck](https://github.com/koalaman/shellcheck) | checks the scripts | GPL-3.0 |
| [Wine](https://www.winehq.org) | stands in for Windows in the trials | LGPL-2.1-or-later |

Created in [T3 Code](https://t3.codes).

## Notices

Qooked is a translation of the C sources of QuakeSpasm into Blood, with changes, made in December 2026. [docs/porting.md](docs/porting.md) says which package comes from which files, and the first lines of a translated file name its own. Skins, animated textures, models and particles in `pkg/render` follow those sources too, and the programs in `tools` that compare Qooked with them contain or change pieces of them. They carry these notices:

    Copyright (C) 1996-2001 Id Software, Inc.
    Copyright (C) 1999-2005 Id Software, Inc.
    Copyright (C) 2002-2009 John Fitzgibbons and others
    Copyright (C) 2007-2008 Kristian Duske
    Copyright (C) 2005-2019 O. Sezer <sezero@users.sourceforge.net>
    Copyright (C) 2010-2026 QuakeSpasm developers

    This program is free software; you can redistribute it and/or
    modify it under the terms of the GNU General Public License
    as published by the Free Software Foundation; either version 2
    of the License, or (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.

    See the GNU General Public License for more details.

LibreQuake's art, sound and maps are copyright (c) 2019-2023 contributors to the LibreQuake project, its parts from Freedoom copyright (c) 2001-2023 contributors to the Freedoom project. Both have the BSD-3-Clause licence, whose text is in [assets/qooked/CREDITS](assets/qooked/CREDITS).

The parts under the MIT licence named in "The picture" come with these notices:

    Copyright (c) 2021 Advanced Micro Devices, Inc. All rights reserved.
    Copyright (c) 2016 MJP
    Copyright (c) 2024 Missing Deadlines (Benjamin Wrensch)

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the "Software"), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
