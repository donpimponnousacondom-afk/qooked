**This is an alpha, made for testing. Expect faults.**

Qooked is Quake (1996), ported to the programming language [Blood](https://blood-lang.org), with ray traced light, HDR and a chainsaw. The zip holds everything: the game and the free game data of [LibreQuake](https://github.com/lavenderdotpet/LibreQuake).

### New in alpha 6

Repairs, and nothing else:

- The shadow and the mirror image of your body no longer jump when you turn past the corner of a wall.
- After a violent death, the head that is left of you no longer throws its shadow over half the picture.
- In a pause the keys no longer turn your body.
- "Apply" in the video menu: the window takes the size that you chose, also when the desktop takes its time. A resolution that you choose together with the whole screen now waits for the moment when you leave it. A window as large as the screen has no room for its title bar, so Windows makes it a little smaller; the console tells you the size.
- Network games: when the map changed again while somebody was still on the way into it, that player could stay outside until the next map.
- `qooked.log` is complete, also when the game was started with `measure.bat`.

Your settings and saved games of alpha 5 go on working.

### What alpha 5 brought

- You have a body: it throws a shadow and shows in mirrors, wet floors and water, with the chainsaw in its hands when you hold it. Options, Graphics, "Own body" turns it off.
- Menu, console and status bar fit the window from the first start on. They were small on 1440p and 4K screens. If you have chosen a size in the menu, it stays.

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

It was built on a Windows computer of GitHub and started there with a software driver for Vulkan, which draws on the processor: the title and its demos, a map, screenshots, a saved game, settings kept for the next start, other sizes of the window and the whole screen with real keys, the messages when something is missing, and the first level of `measure.bat` in a small window. Nobody listened to the sound. The renderer also ran on two rented server cards under Linux, an NVIDIA L4 and an RTX PRO 6000 (the same generation as the GeForce RTX 50 series), in all five levels of quality and without a complaint of Vulkan's validation layer. **We did not start it on a real graphics card under Windows ourselves.** The test suites were not run on Windows. Servers without a window and games over the network were not tried on Windows.
