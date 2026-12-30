# Roadmap

Where Qooked stands, what comes next and what will not come. The order is a plan, not a promise. If you want to take something on, open an [issue](https://github.com/donpimponnousacondom-afk/qooked/issues) first, so that nobody does it twice.

## Done

- The whole game: maps, physics, monsters, QuakeC, single player, saved games, demos, menus, console, status bar. In [scripted games](parity.md) it does the same as QuakeSpasm, bit for bit.
- Network games with the protocols 15, 666 and 999, and a dedicated server.
- A renderer with traced light, shadows, bounces and mirrors, and one without rays for other cards.
- Sound with echo and music from `.ogg` and `.wav`.
- A chainsaw.
- A second mode, [ULTRAQOOKED](playing.md#ultraqooked), in both menus, in network games, saved games and demos: faster, with bunny hops, a wide view, a display of your speed, and songs and sounds of its own.
- Linux on x86-64: everything is tested before a change comes in, and releases are built and tried, all of it on computers of our own.

## Next

1. **More graphics cards.** Two have drawn it so far, an NVIDIA L4 and an RTX PRO 6000, both made for servers and without a screen ([their numbers](hardware.md#measured-on-a-real-card)). A player has it running on Windows with an AMD Radeon 780M, which is built into the processor. We need to know how fast it is on the cards that players have, those of Intel above all, where it looks wrong, and which driver refuses to start. The aim is 60 frames per second at 1920 x 1080 on an RTX 3060 or RX 6700 XT with `r_quality 2`.
2. **Windows.** There is an [alpha](playing.md#the-alpha-for-windows) for Windows 11. It is built on Linux and played with Wine and a Vulkan driver for the CPU, also with others. What is missing: more people who play it with real graphics cards and with sound. Blood itself calls its Windows support experimental.
3. **HDR on a real screen.** The code for HDR10 and scRGB is there, and nobody has seen its picture.
4. **Real gamepads,** real sound cards, Wayland. Tests used stand-ins for all of them.
5. **Ears.** Most of the sound was measured, not heard: the mixer, the echo, the songs of ULTRAQOOKED from their first to their last bar.
6. **The original game and its mission packs.** We only have free data. Somebody who owns them should play them from start to end.
7. **Games against real QuakeSpasm players** over the internet. Until now both sides ran on one computer.

## Later

- Other weapons and more monsters in ULTRAQOOKED
- Loading maps without a pause, and messages that keep a connection alive while a slow computer loads
- Replacement textures (`.tga`, `.png`) for those who want them
- Music as `.mp3`, `.flac` and `.opus`
- Upscalers such as FSR 2 and later, if they can be had without closed code
- ARM computers with Linux
- A package for Flathub

## Out of scope

- Other rules for the normal game. Weapons, monsters and movement stay as they are there. The chainsaw is the one exception, and `set saw_away 1` takes it away. New things belong into the mode ULTRAQOOKED.
- QuakeWorld with its own protocol, and maps of Quake 64 or Half-Life
- Renderers for OpenGL or for cards without Vulkan 1.3
- Data of the original game. You need your own copy, or LibreQuake.
- Anything that watches players: Qooked opens no connection by itself.
