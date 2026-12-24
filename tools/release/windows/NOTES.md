**This is an alpha, made for testing. Expect faults.**

Qooked is Quake (1996), ported to the programming language [Blood](https://blood-lang.org), with ray traced light, HDR and a chainsaw. The zip holds everything: the game and the free game data of [LibreQuake](https://github.com/lavenderdotpet/LibreQuake).

### New in alpha 3

- The game starts faster: several processor cores translate the shaders at the same time, and the result is kept in `shaders.bin` for the next start. On our test card the renderer now starts in about 3 seconds instead of 9.
- Better light in corners and from the sky, finer reflections in water and wet floors, better blood, smoke and muzzle flashes, and a louder chainsaw.
- Repairs in saved games, the menus and network games.

### What you need

- Windows 11, 64 bit, and a processor with AVX2
- a graphics card with a current driver that knows Vulkan 1.3. Ray traced light needs an NVIDIA RTX, AMD Radeon RX 6000, Intel Arc or something newer. Other cards play with the original light maps.

### Start

1. Download the zip and unpack all of it into one folder.
2. Double click `qooked.exe`.
3. Windows will warn you, because the program is not signed: click "More info", then "Run anyway".

If Windows says that `VCRUNTIME140.dll` is missing, install <https://aka.ms/vs/17/release/vc_redist.x64.exe>. The first start takes longer, because the graphics driver translates the shaders.

WASD and the mouse, Escape for the menu, the key left of 1 for the console, key 1 for the chainsaw and again for the axe. The picture quality is in the menu under Options, Graphics, Quality.

### How fast is your card?

Update the graphics driver, double click `measure.bat` and wait about five minutes with the window in front: the game plays a demo at all five levels of quality. Then send us the folder that it opens. It holds a report, pictures and the log.

### Something is wrong?

Please [report it](https://github.com/donpimponnousacondom-afk/qooked/issues) with the name of your graphics card and the file `qooked.log`. Press Windows+R and open `%APPDATA%\qooked`: it is there, with your settings and saved games in the folder `id1`.

### What was checked

It was built on a Windows computer of GitHub and started there with a software driver for Vulkan, which draws on the processor: the title and its demos, a map, screenshots, a saved game, settings kept for the next start, the messages when something is missing, and the first level of `measure.bat` in a small window. Nobody listened to the sound. The renderer also ran on a rented NVIDIA L4 under Linux, in all five levels of quality and without a complaint of Vulkan's validation layer. **We did not start it on a real graphics card under Windows ourselves.** The test suites were not run on Windows. Servers without a window and games over the network were not tried on Windows.
