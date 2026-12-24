# Roadmap

Where Qooked stands, what comes next and what will not come. The order is a plan, not a promise. If you want to take something on, open an [issue](https://github.com/donpimponnousacondom-afk/qooked/issues) first, so that nobody does it twice.

## Done

- The whole game: maps, physics, monsters, QuakeC, single player, saved games, demos, menus, console, status bar. In [scripted games](parity.md) it does the same as QuakeSpasm, bit for bit.
- Network games with the protocols 15, 666 and 999, and a dedicated server.
- A renderer with traced light, shadows, bounces and mirrors, and one without rays for other cards.
- Sound with echo and music from `.ogg` and `.wav`.
- A chainsaw.
- Linux on x86-64: tests on every push, releases built by GitHub.

## Next

1. **Real graphics cards.** So far a Vulkan driver for the CPU drew every picture. We need to know how fast it is on NVIDIA, AMD and Intel, where it looks wrong, and which driver refuses to start. The aim is 60 frames per second at 1920 x 1080 on an RTX 3060 or RX 6700 XT with `r_quality 2`.
2. **Windows.** The game code does not know which system it runs on. What is missing: SDL3 and the C parts built there, the folders of a Windows user, a build in CI, and an archive in the releases. Blood itself calls its Windows support experimental. In a first try a small Blood program with SDL3 opened a window on GitHub's Windows machines.
3. **HDR on a real screen.** The code for HDR10 and scRGB is there, and nobody has seen its picture.
4. **Real gamepads,** real sound cards, Wayland. Tests used stand-ins for all of them.
5. **Ears.** The sounds were measured, not heard: the mixer, the echo, the chainsaw.
6. **The original game and its mission packs.** We only have free data. Somebody who owns them should play them from start to end.
7. **Games against real QuakeSpasm players** over the internet. Until now both sides ran on one computer.

## Later

- Loading maps without a pause, and messages that keep a connection alive while a slow computer loads
- Replacement textures (`.tga`, `.png`) for those who want them
- Music as `.mp3`, `.flac` and `.opus`
- Upscalers such as FSR 2 and later, if they can be had without closed code
- ARM computers with Linux
- A package for Flathub

## Out of scope

- Other rules. Weapons, monsters and movement stay as they are. The chainsaw is the one exception, and `set saw_away 1` takes it away.
- QuakeWorld with its own protocol, and maps of Quake 64 or Half-Life
- Renderers for OpenGL or for cards without Vulkan 1.3
- Data of the original game. You need your own copy, or LibreQuake.
- Anything that watches players: Qooked opens no connection by itself.
