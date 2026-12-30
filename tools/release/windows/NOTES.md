**This is an alpha, made for testing. Expect faults.**

Qooked is Quake (1996), ported to the programming language [Blood](https://blood-lang.org), with ray traced light, HDR and a chainsaw.

| You have | Your file (under "Assets") |
|---|---|
| Windows 11 | `qooked-v@VERSION@-windows-x64.zip` |
| Linux | `qooked-@VERSION@-linux-x86_64-librequake.tar.gz` |
| Linux, and your own data of Quake | `qooked-@VERSION@-linux-x86_64.tar.gz` |

The first two hold everything: the game and the free game data of [LibreQuake](https://github.com/lavenderdotpet/LibreQuake).

### New in this version

@CHANGES@

Everything older is in the [changelog](https://github.com/donpimponnousacondom-afk/qooked/blob/v@VERSION@/CHANGELOG.md).

### New in alpha 10, if you come from an older one

- **Games with others on Windows end as they should.** Whoever signs out or shuts the computer down while friends play in his game or on his server no longer leaves them waiting.
- **A server on Windows goes on, whatever happens in its window.** Marked text there used to stop the game for everybody. A second server has a log of its own now.
- In ULTRAQOOKED you can jump down onto a lift that sinks, and it costs no health.
- Linux: a window on a Wayland desktop no longer goes to and fro between two sizes.

### New in alpha 9

- **Playing together.** The page Start Game shows the address that your friends can type, if their search does not find you. In coop, eight of them can come into any map in the same moment. In ULTRAQOOKED you hear the others hop. A server without a picture has a window on Windows, for its text and your commands.
- **Lifts and ferries** no longer cost health by accident, also when you hold jump on them. In ULTRAQOOKED you come through deep windows and round close corners without a stop, and the view goes down in time before a low beam.
- **A manual**: press F1. It shows your keys as you have set them, how ULTRAQOOKED is played, how to play together, and what to do if something is not right.

### ULTRAQOOKED, the second mode

It came with alpha 7 and is faster than the game of 1996 ever was. The normal game stays as it is. Watch the [trailer](https://github.com/donpimponnousacondom-afk/qooked/releases/download/v0.3.0-alpha.7/ULTRAQOOKED-trailer.mp4) (56 seconds, 189 MB).

**Alone:** Solo, ULTRAQOOKED. **With others:** Online, Start Game, and there the row "Mode".

- You run half as fast again. **Hold jump**, and you hop through the rooms without losing speed, a little faster with every hop. Strafe while you turn, as in Counter-Strike 1.6, and you pass 1000.
- Stairs, doors, low beams and slopes do not stop you. Lifts and trains keep up with you.
- A view of 105 degrees that opens with speed, wind and hops that you hear, and a counter that shows how fast you hop. At the exit of a level it shows your highest speed.
- Nine electro and techno songs. They go round without a seam, and go on when you die.
- Options, ULTRAQOOKED has its settings: field of view, sound of speed, counter.
- Saved games and demos know their mode.

Since alpha 7, in both modes: the chainsaw has a deeper voice, and no more holes in it when its chain is in flesh.

Weapons and monsters are still those of the normal game. We would like to hear from you: Is it fast enough? Where do you get stuck? Which songs do you want to hear again, and which not? They were made by measurement, and nobody has listened to all of them yet.

Your settings and saved games of older versions go on working.

### Start on Windows

You need Windows 11, 64 bit, a processor with AVX2, and a graphics card with a current driver that knows Vulkan 1.3. Ray traced light needs an NVIDIA RTX, AMD Radeon RX 6000, Intel Arc or something newer. Other cards play with the original light maps.

1. Download the zip and unpack all of it into one folder.
2. Double click `qooked.exe`.
3. Windows will warn you, because the program is not signed: click "More info", then "Run anyway".

The first start takes longer, because the graphics driver translates the shaders.

### Start on Linux

You need a 64-bit system from 2020 or later and the same kind of graphics card. Unpack the archive and start `./qooked` in its folder. `README.txt` there says the rest.

### Keys

WASD and the mouse, Space to jump, Escape for the menu, the key left of 1 for the console, key 1 for the chainsaw and again for the axe. The picture quality is in the menu under Options, Graphics, Quality.

### How fast is your card?

On Windows: update the graphics driver, double click `measure.bat` and wait about five minutes with the window in front. The game plays a demo at all five levels of quality. Then send us the folder that it opens. It holds a report, pictures and the log.

### Something is wrong?

Please [report it](https://github.com/donpimponnousacondom-afk/qooked/issues) with the name of your graphics card and the log. It is `qooked.log` in the folder `player` beside the program; your settings and saved games are there too, in the folder `id1`.

### What was checked

**Linux:** all tests, the comparison with the C program of 1996 for the normal game, network games of both modes, also with players who use QuakeSpasm, and the archives on two bare systems.

**Windows:** the game was compiled for Windows on a computer with Linux. There it started with Wine, which stands in for Windows, and with a software driver for Vulkan, which draws on the processor: the title and its demos, a map, ULTRAQOOKED from the menu with hops and its music, screenshots, saved games, settings kept for the next start, the messages when something is missing, and the first level of `measure.bat` in a small window. Two programs played ULTRAQOOKED together on one computer, in a game from the menu and on a server with a window of its own: they found it, went along to the next map, left and came back.

Wine is not Windows. How windows behave there, the question of the firewall and real drivers do not show in it, and the tests of the source code ran on Linux only. Nobody has played between two real computers with Windows yet, or over the internet.

The renderer also ran on two rented server cards under Linux, an NVIDIA L4 and an RTX PRO 6000 (the same generation as the GeForce RTX 50 series). A player tried the repaired chainsaw on Windows 11 with an AMD Radeon 780M, in the second experimental version, and it works there. This version has the same shaders for it and was not started on a player's graphics card before it came out. Nobody has listened to the sound from start to end.
