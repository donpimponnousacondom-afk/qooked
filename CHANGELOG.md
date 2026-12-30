# Changelog

What changed, for people who play Qooked and for those who build on it. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), the numbers follow [Semantic Versioning](https://semver.org).

## [Unreleased]

## [0.3.0-alpha.12] - 2026-12-30

A trial version, for Linux and Windows 11: a log that says what a report needs, and a game that goes on when the graphics card gives up. For your settings and saved games move the folder `player` over from alpha 11.

### Added

- When the graphics card gives up while you play alone, your game is saved as "rescue". The page Load has a line of its own for it.
- The log says what a report needs: the version, the system, the processor and the memory, the graphics card with its driver, the screens, every setting that you have changed, and how long each map took to load. Instead of the name of your home folder it says `~`.
- Linux: `player/qooked.log`, as on Windows, and `player/server.log` for a server. They have the text of the console from the start on, and those of the start before stay as `qooked.previous.log` and `server.previous.log`.
- `-trail`: if the graphics card gives up, the log names the command that it was busy with. For hunting such faults; it costs speed.

### Changed

- A graphics card that stops answering has more time to come back: Qooked asks for up to 15 seconds, and its window answers meanwhile. A game with others goes on without a picture. The third time within a minute Qooked ends with a message that says what happened, where your saved game is, and which file belongs into a report. Before, it said that the card needs Vulkan 1.3, or tried again without end.

### Fixed

- Windows: `qooked.log` was nearly empty when the game was started with a double click on Windows 11. Now it is as full as after any other start, and what it says is on the disk within a moment.
- Windows: after a crash the game says so again, and where the log is. Before, it was just gone.

## [0.3.0-alpha.11] - 2026-12-30

A trial version, for Linux and Windows 11. The chainsaw works on AMD cards, your weapons and the dog have new skins, and the game writes only into its own folder.

### Added

- New skins for the weapons in your hand and for the dog, several times finer than the old ones. They were made from the old pictures with an image model and fitted by scripts. All of them together take at most an eighth of the graphics card's memory: with less than about 6 GB they are half as wide and high, below 1.5 GB a quarter. Graphics built into the processor share the memory of the computer, and there that one counts. The console says what was chosen. `r_newtextures 0` shows the old ones again.
- `-savedir FOLDER` keeps settings, saved games, pictures and logs in another folder, for a program that lies where you cannot write.

### Changed

- **Qooked writes only into its own folder.** Settings, saved games, demos, pictures and the log are in the folder `player` beside the program, on Windows and on Linux. Nothing goes into `%APPDATA%`, your home folder or the registry any more: delete the folder of the game, and everything is gone. For a newer version, move `player` over.
- The first start copies your settings, saved games, demos and pictures from the folder of the older version, and the console says so. The old folder stays as it was. `remove-old-files.bat`, on Linux `remove-old-files.sh`, shows what is in it, asks, and deletes it.
- If the game cannot write into its folder, in "Program Files" for example, it says so at once and ends.
- Linux: the archives no longer have a script for the menu of the desktop, because such an entry lies outside of the folder. `remove-old-files.sh` takes out an old one. `get-data.sh` puts LibreQuake beside the program.
- Linux: the drivers of Mesa and NVIDIA no longer keep the shaders of the game a second time in your home folder.
- Windows: old gamepads that speak only DirectInput are off, because Windows notes every program that uses it in its registry. With the variable `SDL_JOYSTICK_DIRECTINPUT=1` they work.
- Nothing is made anew on the graphics card any more when you take or fire a weapon for the first time, when a shot first leaves a mark, or when air first shimmers. All of it is ready with the map.
- Windows: the game needs only what is part of Windows 11. Nobody has to install `VCRUNTIME140.dll` any more.
- We build all downloads on computers of our own now, and no longer at GitHub. `SHA256SUMS` covers the zip for Windows too. The signed record that came with the downloads for Linux is gone; [Releases](https://github.com/donpimponnousacondom-afk/qooked/blob/main/docs/releasing.md#check-a-download) says how to check a file instead.

### Fixed

- The chainsaw no longer takes the graphics driver down with it on AMD cards. Where its running chain lay beside a puff of smoke, the driver's own code for that effect read from a wild address. The same trap is gone from flashes and lightning, from fences and fading things, and from the letters and pictures over the game.

## [0.3.0-alpha.10] - 2026-12-25

A trial version, for Linux and Windows 11. Games with others on Windows end as they should, and a server there goes on whatever happens in its window. Settings and saved games of 0.2.1 and of the other trial versions go on working.

### Changed

- Windows: a server opens its window also when its text goes into a file, so commands can be typed there. Before, such a server could only be killed. Only a program that reads its text and gives it commands does without the window, and `taskkill` ends that one.
- Windows: a second server at the same time writes `server-2.log`. Before, it took `server.log` away from the first.

### Fixed

- Windows: marked text in the window of a server, or the key Pause there, stopped the game for all its players, and the X then ended it without a goodbye. Now the game goes on.
- Windows: whoever signs out, or shuts the computer down, while others play on his server or in his game no longer leaves them waiting: they are told at once.
- Windows: started from PowerShell with `> server.txt`, a server had no window and its text was lost. Now it has its window and `server.log`. The file itself stays empty, because PowerShell gives a program with windows nothing to write to: `| Out-File server.txt` fills it.
- Windows: letters that Quake's font does not have, as ü, arrive as question marks when they are typed in the window of a server.
- ULTRAQOOKED: whoever jumps down onto a lift that sinks keeps his health in more cases. In the mode a lift goes half as fast again, and the landing did not count that.
- Linux: on a desktop with Wayland, two sizes of the window within a moment made it go to and fro between them without end.

## [0.3.0-alpha.9] - 2026-12-25

A trial version, for Linux and Windows 11: playing together, lifts and ferries that do no harm, and a manual in the menu. Settings and saved games of 0.2.1 and of the other trial versions go on working.

### Added

- "Manual" in the menu, or F1, shows your keys as you have set them, how ULTRAQOOKED is played, how to play together, and what to do if something is not right. Before, five of its six pages were empty.
- Online, Start Game shows the address that others in your network can type to join you. In the console `status` says it, also on a server without a picture.
- ULTRAQOOKED: in a network game you hear the others hop, from where they are.
- Windows: a server without a picture, `qooked.exe -dedicated 8 +ultraqooked 1 +map lqdm1`, opens a window for its text and your commands. `quit`, Ctrl+C or the X of the window end it, and the players are told. What it said stays in `%APPDATA%\qooked\server.log`.

### Changed

- Join Game: after a search that finds nothing, the cursor stands on the line for the address. The list no longer shows the game that you run yourself.
- Options, ULTRAQOOKED has a row for "View roll", and Controls has one for the chainsaw and one for the console.
- Windows: playing together is now tried with every version before it comes out. One of you starts a game under Online, Start Game; the others find it under Join Game, or type the address. The first time, the firewall of Windows asks the one who starts it: click "Allow", or nobody gets in from another computer.

### Fixed

- Coop: in a map with a single starting place, as lq_e0m1 is, everybody died on arrival, and again when two came back in the same moment. Whoever finds his place taken now stands beside it. Eight players have room in every map.
- A thunderbolt fired under water with quad damage, beside a secret door that was still shut, ended the game with "Program error". Now it opens the door, also in games that you saved before.
- The ferry of lq_e1m8 stopped under its passenger now and then, and cost him up to a quarter of his health. Quake itself does that too, at 60 pictures a second for example.
- The frame rate and the clock lay on the rows of an open menu. They also lay on the ammunition of the status bar with the largest menu size, and in the styles "corners" and "minimal" on the bar that comes with the scores.
- Options, Graphics: one step to the left of "auto" was "insane", the slowest quality. Now "auto" is the end of the row.
- The marks that show that a page of the menu has more rows covered the values of some of them.
- After playing with the mouse, the menu opened with its cursor on any row. Now it stays where you left it.
- `condump` did not say where it had put the text of the console.
- A screenshot of a very large picture, or a save on a slow disk, could make a short hole in the music.
- When somebody left a network game, the others read half a sentence too many. If a last rocket of that player still hit somebody, the message named no killer. Now it says "someone".
- ULTRAQOOKED: a jump through a window ended at its edge if it was deep behind it. You also slip round an edge now when the wall beside you is near, or when a bevelled step begins behind it.
- ULTRAQOOKED: slipping round an edge no longer puts you off the walkway that you hop along.
- ULTRAQOOKED: steep rocks are steep again. You glided up along them while you fell.
- ULTRAQOOKED: the view goes down in time before a beam that you reach while you still rise.
- ULTRAQOOKED: whoever held jump on a lift that goes down lost health with every hop.
- ULTRAQOOKED: whoever held jump under a leaning wall grunted up to 22 times a second.
- ULTRAQOOKED: the shots of the moving laser guns in lq_e4m1 came out of the wall beside them.
- ULTRAQOOKED: the speed counter can be read over lava too.
- ULTRAQOOKED: Online, Start Game begins with the mode and the number of players of the game that you are in.
- Network games: what a server says right before two quick changes of map still arrives.
- When a desktop keeps the window maximized, "Apply" in the video menu soon gives up, and your next pull at the window counts. When the desktop does not give the whole screen, or does not take it back, the console says so.
- Windows: a server that another program had started, with its commands through a pipe, stood still until a command came. And a server sent its messages to the players at uneven intervals.

## [0.3.0-alpha.8] - 2026-12-25

A trial version, for Linux and Windows 11: what testers found in alpha 7. Settings and saved games of 0.2.1 go on working.

### Changed

- ULTRAQOOKED: a door that opens by itself sees you coming, and is open when you get there. Before, most of them stopped every hop.

### Fixed

- ULTRAQOOKED: whoever came to the exit of a level with the jump key held down skipped the scores, and at the end of an episode most of the story. These pages now wait until you let go of the key and press again.
- ULTRAQOOKED: with the music off, the deep part of the wind crackled faintly.
- On a computer that draws only a few pictures a second, the music had holes.
- A server without a screen said "load failed." a minute after every change of map, although nothing had failed.

## [0.3.0-alpha.7] - 2026-12-25

A trial version, for Linux and Windows 11: the first with the second mode. Settings and saved games of 0.2.1 go on working.

### Added

- **ULTRAQOOKED**, a second mode beside the normal game. Alone: Solo, ULTRAQOOKED. With others: Online, Start Game, "Mode".
  - You run half as fast again. Hold jump, and you hop through the rooms without losing speed, a little faster with every hop. Strafing in the air works as in Counter-Strike 1.6.
  - Stairs, door frames, low beams and slopes do not stop you. Doors, lifts and trains keep up with you.
  - A view of 105 degrees that opens with speed, wind, hops and walls that you hear, and a counter that shows how fast you hop. At the exit of a level it shows your highest speed.
  - Nine electro and techno songs. They go round without a seam, and go on when you die.
  - Options, ULTRAQOOKED has its settings.
  - Saved games and demos know their mode. In a network game everybody plays along, also people with QuakeSpasm.

### Changed

- Music goes on while a map loads.
- The chainsaw has a deeper voice, and no more holes in it when its chain is in flesh.
- On an HDR screen, faint things in front of the picture are as faint as on any other: the see-through status bar, the console and its fading messages.

## [0.2.1] - 2026-12-25

Six faults less, four of them from our list of issues. Settings and saved games of 0.2.0 go on working.

### Fixed

- The shadow and the mirror image of your body no longer jump when you turn past the corner of a wall. Your body has to step back from a wall that its gun would stick in, and it did so from one picture to the next. Now it goes evenly ([#4](https://github.com/donpimponnousacondom-afk/qooked/issues/4)).
- After a violent death, the head that is left of you no longer throws its shadow over a large part of the picture ([#5](https://github.com/donpimponnousacondom-afk/qooked/issues/5)).
- In a pause the keys no longer turn your body.
- "Apply" in the video menu also works on a desktop that takes its time: the window could stay at its old size, and the settings then forgot the size that you had chosen. A resolution that you choose together with the whole screen now waits for the moment when you leave it ([#7](https://github.com/donpimponnousacondom-afk/qooked/issues/7)).
- Network games: when the map changed again while somebody was still on the way into it, that player could stay outside until the next map, or play on in the old one. This also happened in games with QuakeSpasm ([#6](https://github.com/donpimponnousacondom-afk/qooked/issues/6)).
- Windows: `qooked.log` is complete. When the game was started from a terminal or with `measure.bat`, the log could end as soon as SDL had something to say.

## [0.2.0] - 2026-12-24

You have a body now, and the menu fits large screens. Settings and saved games of 0.1.0 go on working.

### Added

- You have a body: it throws a shadow and shows in mirrors, wet floors and water, with the chainsaw in its hands when you hold it. Options, Graphics, "Own body" turns it off.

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

[0.3.0-alpha.12]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.12
[0.3.0-alpha.11]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.11
[0.3.0-alpha.10]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.10
[0.3.0-alpha.9]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.9
[0.3.0-alpha.8]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.8
[0.3.0-alpha.7]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.3.0-alpha.7
[0.2.1]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.2.1
[0.2.0]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.2.0
[0.1.0]: https://github.com/donpimponnousacondom-afk/qooked/releases/tag/v0.1.0
