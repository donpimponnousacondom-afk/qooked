**This is an experiment. It may break.** It tries new, much finer pictures for the weapons in your hand and for the dog. It is not the next version of Qooked: for playing, [0.3.0 alpha 10](https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.10) stays the one we stand behind.

| You have | Your file (under "Assets") |
|---|---|
| Windows 11 | `qooked-v0.3.0-alpha-experimental.1-windows-x64.zip` |

There are no Linux files in this one.

### What is new

- **New skins for every weapon that you hold, and for the dog**, several times finer than before: at 2560x1440 one dot of them is about one dot of your screen. Shotgun, double shotgun, nailgun, super nailgun, grenade launcher, rocket launcher, lightning gun, chainsaw and axe.
- **Compare old and new at any time:** open the console (the key left of 1) and type `r_newtextures 0` for the old pictures, `r_newtextures 1` for the new ones. The map is loaded again when you do, so it takes a moment, and the game remembers your choice.
- They were painted by an image model from the old ones and then fitted to the models by scripts. Some may look wrong: a seam, paint that sits a little off, a part that is too smooth or too busy. **Please tell us which weapon and what you see.**
- Loading a map takes a little longer, and the graphics card needs about 0.8 GB more memory.

Everything else is as in alpha 10, and your settings and saved games go on working.

### Start on Windows

You need Windows 11, 64 bit, a processor with AVX2, and a graphics card with a current driver that knows Vulkan 1.3. Ray traced light needs an NVIDIA RTX, AMD Radeon RX 6000, Intel Arc or something newer. Other cards play with the original light maps.

1. Download the zip and unpack all of it into one folder.
2. Double click `qooked.exe`.
3. Windows will warn you, because the program is not signed: click "More info", then "Run anyway".

If Windows says that `VCRUNTIME140.dll` is missing, install <https://aka.ms/vs/17/release/vc_redist.x64.exe>. The first start takes longer, because the graphics driver translates the shaders.

### Keys

WASD and the mouse, Space to jump, Escape for the menu, the key left of 1 for the console, key 1 for the chainsaw and again for the axe.

### Something is wrong?

Please [report it](https://github.com/donpimponnousacondom-afk/qooked/issues) with the name of your graphics card and the log, `qooked.log` in `%APPDATA%\qooked` (press Windows+R and open that).

### What was checked

The game was built on a Windows computer of GitHub and started there with a software driver for Vulkan, which draws on the processor. **Nobody has started this version on a real graphics card.** The new pictures were judged from such pictures of the game, not from a screen at 1440p.
