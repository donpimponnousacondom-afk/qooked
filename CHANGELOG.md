# Changelog

What changed, for people who play Qooked and for those who build on it. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), the numbers follow [Semantic Versioning](https://semver.org).

## [0.2.0] - 2026-12-24

You have a body now, and the menu fits large screens. Settings and saved games of 0.1.0 go on working.

### Added

- You have a body: it throws a shadow and shows in mirrors, wet floors and water, with the chainsaw in its hands when you hold it. Options, Graphics, "Own body" turns it off.

### Added

- You have a body: it throws a shadow and shows in mirrors, wet floors and water, with the chainsaw in its hands when you hold it. `r_body 0` turns it off.

### Changed

- Menu, console, status bar and crosshair fit the window from the first start on. LibreQuake used to fix them at a size that is small on a large screen. If you have chosen a size, it stays.

### Known limits

- Only two real graphics cards have drawn it so far, both from NVIDIA, made for servers and without a screen. Nobody has listened to its sound, tried it on an HDR screen or with the original game data. Please [tell us](https://github.com/donpimponnousacondom-afk/qooked/issues) how it went.
- Linux first. For Windows 11 there is only an alpha, for trying it.
- No replacement textures, no music as `.mp3`, `.flac` or `.opus`, no QuakeWorld.

## [0.1.0] - 2026-12-24

The first version: all of Quake, for Linux.

### Added

- The complete game, ported from C to Blood: every map, monster and weapon, single player, saved games, demos, console and menus. In scripted games it does the same as QuakeSpasm, bit for bit.
- Ray traced light from torches, lava, explosions and the sky, with soft shadows, bounced light and mirrors. Cards without ray queries use the light maps of the original.
- Water, fog, sky, sparks and smoke made for that light, and relief for the old textures. A photographed sky can take the place of the map's own.
- HDR output for screens and desktops that can show it.
- A chainsaw, next to the axe on key 1.
- Sound with echo in halls and tunnels, dull under water. Music from `.ogg` and `.wav`.
- Network games for up to 16 players with the protocols 15, 666 and 999, and a dedicated server.
- Protection against strangers: in Quake a server or a demo may type commands into your console. Here such text can flash the screen, play sounds and the like, but it cannot touch your files, keys and saved settings. Only the colours of your player may change.
- Gamepads.
- Five levels of quality. The game finds the one that your graphics card can keep up with. A menu for every important setting.

### Known limits

- Only two real graphics cards have drawn it so far, both from NVIDIA, made for servers and without a screen. Nobody has tried it on an HDR screen or with the original game data. Please [tell us](https://github.com/donpimponnousacondom-afk/qooked/issues) how it went.
- Linux first. For Windows 11 there is only an alpha, for trying it.
- You have no body of your own yet: you cast no shadow, and mirrors do not show you.
- No replacement textures, no music as `.mp3`, `.flac` or `.opus`, no QuakeWorld.

[0.2.0]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.2.0
[0.1.0]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.1.0
