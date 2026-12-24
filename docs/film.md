# Films with Qooked

`build/film` plays a map without a window, as slowly as it needs to, and writes every picture and the sound to files. So a slow
computer makes a smooth film. `tools/film/make.py` makes the trailer with it.

    tools/heavy blood build qooked.film.main --release -o build/film
    build/film --help

## A single scene

    build/film --map lq_e1m7 --script play.txt --camera fly.txt --fps 24 --from 48 --to 192 --size 1280x720 --out out/a --wav out/a.wav

The same command always gives the same scene: chance starts from `--seed`. Pictures before `--from` are played but not drawn. Several
programs can draw parts of one scene (`--from`, `--to`); marks on walls and blood that were made before the drawn part are missing then.
Another number of pictures a second, or a change in the code of the game, can give a fight another course: look at it again.

**The script** has one line per command: the number of the picture, then a command of the console.

    10 god
    20 impulse 9        all weapons; impulses work from about picture 15 on
    28 impulse 1        the chainsaw
    97 +attack

Lines with `@` are for the director. It tells the monsters whom to hunt; how they do it is up to them.

| Line | What happens |
|---|---|
| `@list` | prints every monster, door and lift with its number and place; try it with `--dry` |
| `@put A x y z [yaw]` | thing A stands there, on the floor below. 1 is the player |
| `@hunt A B`, `@fight A B` | A goes for B; both go for each other. B = 1 is the player or the camera |
| `@walk A`, `@stay A`, `@away A` | A goes on its way, stands still, leaves the scene |
| `@use A`, `@fire NAME` | presses a button or opens a door; the same for all things of this name |
| `@aim A,B [K] [UP]` | the player turns to A and stays with it, then to B when A is dead. K = how fast (8), UP = units above its middle |
| `@look PITCH YAW [K]`, `@free` | the player turns to a direction; the script has the view again |

**The camera** has one line per key place: picture, x y z, pitch yaw roll, field of view (as the setting `fov`).

    ease 24 48
    48   968 -2568 1288   15 150 0   90
    -    900 -2400 1250   12 140 0
    240  700 -2300 1200   10 120 0   70

It flies through all places on a smooth curve. `-` as picture leaves the time to the length of the way. `ease` says in how many pictures
it gets going and comes to rest; `ease 0 0` is for cuts into a movement. The invisible player flies with it, so one hears what one
sees. With `+attack` in the script he shoots from there, for example a rocket into the picture. If the way leads through a wall, or
closer than 5 units to one, the program stops and says where. In the game, `setpos` prints your place in the form that fits here.
`--dry` tries a scene in a second, without drawing.

## The trailer

Everything is in `tools/film/scenes.json`: the shots, where they are cut, letters, music. `make.py` needs ffmpeg, Python with numpy,
scipy and Pillow, the font Cantarell (Debian: `fonts-cantarell`), the game data of LibreQuake in `data`, with its music, and a photographed
sky over the castle (`tools/get-skies.sh moon`).

    tools/film/make.py --preview          the whole film small, with cheap light: a few minutes
    tools/film/make.py --list             the parts of the work
    tools/film/make.py --draw --jobs 2    draws; stop it when you like, the same command goes on
    tools/film/make.py --join             cuts, letters and sound: out/trailer/.../qooked-trailer.mp4
    tools/film/make.py --stills           the pictures for the README, 1920x1080

Two computers share the work with `--part 1/2` and `--part 2/2`; `--part 1-3/5` gives the first one more. Then bring the files in `parts/`
together and join. A shot whose camera, script or settings change is drawn again by itself. **After a change of the renderer delete the
folder `parts/`**, the program cannot know about it. `--scale` is the setting `r_renderscale`: 0.5 draws half the width and height and lets the
renderer scale it up over time.

A shot has a `name`, a `map` (or `demo`), `from` = its first picture in the scene, and `end` = the second of the film where the next shot
begins. In cameras and scripts `start` and `end` stand for the first and last picture of the shot, also `start+20` or `end-6`. More fields:

| Field | What it does |
|---|---|
| `script`, `camera` | the lines, or the name of a file in `tools/film`; `script_fps` says for how many pictures a second that file was written |
| `sets` | settings for this shot, for example `r_exposure 1.5` where a map is very dark |
| `seed` | another number is another course of the same fight |
| `dissolve` | so many seconds before its beginning the shot mixes with the one before |
| `every` | 2 draws only each second picture and mixes those between: for very slow ones |
| `sound` | `gain` in dB, and `in`, `out`, `tail` in seconds: fades, and how long the sound goes on under the next shot |

For all shots: `settings`, and `wide` = the shape of the picture (2.353 is that of cinemas; above and below it stays black, and the engine
does not draw it).

Before you accept a shot, look at its preview:

    tools/film/make.py --preview --shots saw       only this one; the sheet lies beside the film

**Music.** The cuts sit on the beats of `track02` of LibreQuake: 160 beats a minute, one beat is 9 pictures. It has a heavy hit every 16 beats,
at 48, 54, 60 s and so on, and a second one three beats after it, and it is nearly silent between 54 and 72 s: that is where the chainsaw has its moment. `pieces` are the parts of the
track that are used; they join just before a hit. `levels` turns the music down for some seconds, and it steps back by itself when
the game is loud. The finished sound has -14 LUFS and true peaks under -1 dB, measured after the AAC encoder.

**Letters.** The name is drawn by `letters.py` out of circles and bars and filled with lava from the last shot. Everything that is
written lies in `letters` in the scenes file, with times in seconds of the film.

## Credits

Pictures and sounds come out of our own engine. Maps, monsters, sounds and music: [LibreQuake](https://github.com/lavenderdotpet/LibreQuake),
BSD 3-clause licence, copyright 2019-2023 contributors to the LibreQuake project; its credits name Futuretime23, Markie Music and John S.
Weekley as musicians, not who made which track. Chainsaw: our own. The sky over the castle: Kloppenheim 02 (Pure Sky) by Greg Zaal, sky
edits by Jarod Guest, [Poly Haven](https://polyhaven.com/a/kloppenheim_02_puresky), CC0. Letters: Cantarell, SIL Open Font License 1.1.
