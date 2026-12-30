# Security

## Report a hole

Please do not open an issue for it. Write to us in private through GitHub: [report a vulnerability](https://github.com/donpimponnousacondom-afk/qooked/security/advisories/new). Tell us how to repeat it; a small file or packet that shows it helps most. We answer there, and we name you in the fix if you like.

Only the newest version gets fixes.

## What counts

Quake reads files and network packets of strangers. These are the places that matter:

- a map, model, demo, saved game, sound or pak file that makes the program read or write memory it should not, or write files outside of its own folder
- a packet from a server or a player that does more than end the connection
- a server or a demo that reaches more of your computer than the game needs. In Quake both may type commands into the player's console, and mods need that. Qooked runs such text only if nothing of it is left at the next start of the program: flashes, sounds, music, sky, fog, buttons, weapons, and settings of view and movement that are not saved. The one exception is the colour of the player. What a server asks with `cmd` goes back to that server and nowhere else. Such text cannot touch files, keys, aliases or saved settings, start or save games, or lead the player to another server. [The list is in the source](pkg/host/src/strangers.blood); anything beyond it counts.

A mod that you installed yourself runs in your own program. As in Quake it may use the whole console, but whatever it writes lies inside the folder of the game.

A broken file that ends the program with `blood trap:` is a bug and belongs in an ordinary issue. The program stops there before it touches the wrong memory.

## How the program protects itself

- All game code is Blood without `Unsafe`: every index is checked, also in release builds.
- About 4,000 lines of C talk to SDL and Vulkan. They see no file of the game, only the numbers that Blood gives them.
- Tests feed broken files and packets to the loaders, the QuakeC machine and the network code.
- We build the files of a release on a computer of our own and publish their checksums. They are not signed. The same source gives the same files, byte for byte, so anybody can make them again and compare: [docs/releasing.md](docs/releasing.md#check-a-download) says how.
