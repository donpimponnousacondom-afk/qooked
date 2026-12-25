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

**The stunt player** hops and strafes like a champion, with the keys and the mouse of a player: nobody sets his place or his speed.

| Line | What happens |
|---|---|
| `@run [STYLE] x y z; x y z; ...` | he runs and hops from where he is along these places, as fast as he can; z is only a hint. Without places he goes on along the same way in another style |
| `@spin [left or right]` | one quick full turn of the view during the next hop, without losing the way |
| `@shoot A [WEAPON] [SECONDS]` | he turns the view to thing A in a tenth of a second, fires, and is back in his strafe. He waits until he sees A |
| `@rocketjump` | at the next landing he looks down, fires a rocket below himself while he hops, and looks up again. Without `god` it costs him health |
| `@halt` | lets go of all keys |
| `@speed` | with `--state FILE`: writes picture, speed, place and ground (1 = he stands) for every picture, also with `--dry`. `@speed why` adds what he thinks |

Styles: `fast` looks where he flies. `side left` and `side right` look to that side of the flight. `back` flies backwards. `half left`
and `half right` look half to the side, with two keys down: 30 degrees with the usual settings, and 45 with `--set "cl_forwardspeed 350" --set
"cl_backspeed 350"`. `look A` keeps the eyes on thing A as far as the keys allow it. The word `careful` before the style (`@run careful fast ...`) is for
ways with corners, doors and stairs: he rather brakes than bumps, and finds his way again when he stands at a wall.

Weapons: `saw`, `shotgun`, `double`, `nails`, `supernails`, `grenade`, `rocket`, `lightning`. He has to own them: `impulse 9` gives all but the
saw, which he has from the start. SECONDS is how long he keeps the trigger down. A rocket goes where a running monster will be. For the saw,
say it at least a second before he is there: he bends his way so that he flies past A at arm's length, and cuts while he passes.

A run of 2,700 units over the long bridge, from a stand to 950 units a second, with a rocket, a cut and a spin. `@list` tells the numbers of
the monsters:

    10 god
    12 notarget
    16 @put 1 -1950 -2620 -1000 0
    16 @put 8 -900 -2540 -1020 180
    16 @put 12 -300 -2700 -1020 180
    20 impulse 9
    30 impulse 7
    30 @speed
    40 @run fast 700 -2620 -1061
    90 @shoot 8 rocket
    150 @shoot 12 saw
    200 @spin

    build/film --map lq_e1m7 --set "ultraqooked 1" --script run.txt --dry --quiet --frames 290 --state run.state

At the end the film says how fast he was, how many hops he made, how long he stood on the ground, and whether he got stuck, where and at what.
Good to know:

- A way needs a wide and dry floor. He stays within some 60 units of the line, so a hall of 250 units is comfortable and a door of 100 costs
  speed. Doors open too slowly for him: open them before with `@use`.
- He tries his flights in his head with the walls of the map and with the monsters where they will be. He knows nothing of doors and lifts
  that move, and does not look further than a second and a half.
- After the last place he lets go of the keys and flies on. Let the way end behind the last picture.
- He plays the same run again when the script, the map, `--seed` and `--fps` are the same. With `--fps 240` for slow motion he flies much the same way,
  but not to the unit: multiply the numbers of the pictures by four and look at it again.
- One cut with the saw bites two or three times. That is enough for a soldier or a dog, not for a healthy knight.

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

## The trailer of ULTRAQOOKED

It is another animal than the first one: 60 pictures a second, the whole 16:9 picture, cut on the beats of a piece of music with exactly 150 beats a minute. It
has a cutting table of its own in `tools/film/ultra`:

| File | What it does |
|---|---|
| `ultra.json` | the cut list: shots, letters, sounds, and what is done to the pictures |
| `shots/` | the scripts and cameras of the shots |
| `cut.py` | films, joins, makes contact sheets |
| `look.py` | push, shake, whip, flash, words, the logo with its fire, the counter |
| `glyphs.py` | the letters, drawn from bars; no font is needed for them. Small print is Cantarell |
| `mixdown.py` | music, sound of the game, blows, loudness |

    tools/film/ultra/cut.py --list                       the shots, and what is missing
    tools/film/ultra/cut.py --draw --jobs 1              films what is missing; the same command goes on where it stopped
    tools/film/ultra/cut.py --draw --join --sheets --only fly_lava --size 640x360 --set "r_rt 0"
                                                         one shot, small and cheap
    tools/film/ultra/cut.py --join --sheets              the film and its contact sheets, in out/ultra/<size>-q3-s0.67/
    tools/film/ultra/cut.py --join --sheets --bars 9-12  only these bars
    tools/film/ultra/cut.py --final --sheets             the finished film: stops if anything is a stand-in or missing
    tools/film/ultra/cut.py --remix                      a new sound under the finished film, whose pictures stay as they are
    tools/film/ultra/cut.py --preview                    everything at 640x360 with cheap light
    tools/film/ultra/cut.py --take teams/heat teams/fly  puts the shots of camera teams into the cut list

`--size` is 1920x1080, `--scale` the setting `r_renderscale`. `--skip 3` films only every third picture. Pictures lie in a folder of their own for every size,
quality, `--skip` and `--set`, so a quick look never gets into the film. As in the first trailer, a shot whose script or settings change is filmed again by
itself; after a change of the game or the renderer delete the folder `parts/`. A shot that is not filmed yet is a card with its name, so the whole film can
always be joined.

**Places** are not seconds but bars and beats: `"9.1"` is bar 9, beat 1. `"9.1.3"` is its third sixteenth, `"9.1+4"` four pictures later. A bar has 96 pictures,
a beat 24, a sixteenth 6. Cameras, scripts and `from` count pictures of the scene.

**A shot** begins `at` a place and lasts until the next one begins.

    {"name": "fly_lava", "at": "11.1", "map": "lq_e1m7", "script": "fly_lava.txt", "from": 212, "seed": 3, "sets": ["r_exposure 1.4"], "cut": "whip"}

| Field | What it does |
|---|---|
| `map`, `script`, `camera`, `sets`, `seed`, `from`, `script_fps` | as in the first trailer. Files lie in `tools/film/ultra/shots`. `from` is the first picture of the scene that is seen |
| `cut` | how the shot comes in: `hard` (the colours split for three pictures), `whip`, `whip-left`, `smash` (three pictures before the cut and three after it), `none` |
| `speed` | `[["21.1", 1], ["21.3", 0.3], ["24.2", 0.3], ["24.4", 1]]`: how fast time runs, with soft ramps between the places. It is real slow motion: the program writes `host_timescale` into the script |
| `zoom` | `[1.0, 1.05]`: a slow push from the first to the last picture |
| `punch`, `shake`, `flash` | places, or `[place, strength]`: a short push, a blow to the camera, a flash |
| `colour` | 0 is grey, 1 as filmed |
| `eyes` | whether the counter is shown. Without a `camera` it is |
| `sound` | `over` = how many dB the loud moments of the game stand above the music, `rush` the same for hops and wind, `gain` and `lows` in dB, `tail` = seconds that it goes on under the next shot, `in` and `out` fades, `off` |
| `video` | a finished film instead of a map: `{"file": "x.mkv", "from": 1.5, "wav": "x.wav", "state": "x.txt", "state_from": 90}`, files in the folder `--media` |
| `stand_in` | the same, used only until the shot is filmed |
| `again` | for a shot with `video`: how it was filmed, for whoever wants to do it again. The program does not read it. The slow saw was filmed at 240 pictures a second, with the script `slow_saw.txt`, and every picture of the film is one of these |

**Several camera teams** can work at the same time, each on one of the `sections` of the cut list and in a folder with the name of this section. A team hands in
`cuts.json`, a list with all shots of its section in the form above, and the scripts in `tools/film/ultra/shots` of its folder. `--take FOLDER...` checks them, lets
them take the place of the old shots of that section, copies the scripts and prints the new list. It can be repeated with every new version. When something is
wrong, it says what, and changes nothing. A shot without `colour` keeps the one of the old list, a shot with an old name also its `cut`, `zoom` and `speed`.

**`poster`** is a place too. The picture there also becomes the very first picture of the file, for a sixtieth of a second: Discord and other programs show the first
picture before the film plays.

**`look`** is for the whole film: `push`, `shake`, `flash`, `split`, `dark` and `fade`, `at` places or `every` so many beats. The program refuses more than
three flashes in any second, and `--sheets` counts them once more in the finished film.

**`letters`**: `word` slams in within four pictures and is torn apart by the cut; what stands between two stars is red. `line` is quiet. `logo` is the name in
fire, `fuse` a cut that burns through a dark beat and arrives with the next one.

**The counter** shows the speed of the player in units a second and a bar that is full at 1500: grey before bar 5, white, orange from 700, red from 1000. It
reads the file that `build/film --state` writes: `speed N` in the line of a picture (`@speed` in the script), otherwise the way of the eye. A filmed shot
without numbers has no counter.

**Sound.** In every shot the mixer finds the loud moments of the game and sets them `game_over_music` dB above the music between 400 and 6000 Hz, before the
music steps back: so the saw, the hops and the blasts are heard without a hand at the desk. `over` changes that for one shot, `null` leaves it as the game plays
it. What is always quiet, like a torch or a sea of lava, stays quiet.

The wind, the hops and the walls that go by are a part of their own: the mixer plays each scene of the mode twice, the second time with `ultra_rush 0`, and takes
the difference. `wind_and_hops` sets them for the whole film: `over` = how the hops stand against the music, `lows` = dB less under 200 Hz, where the bass of the
music is, `air` = dB less above 5000 Hz, where its hats are, `between` = dB less wind between two hops, `pump` = how many dB every kick of the music pushes all of
it down, `other_ear` = how much of what passes one ear reaches the other (0.12 = 12 %). All shots get the same loudness, so the wind does not jump at a cut. `rush` in the `sound` of a shot is an `over` for this shot alone.

Music and single sounds are not in the repository. They lie in the folder `--media` (`.deps/ultra`): `music.wav`, beginning with picture 0, and the files that
`blows` (for every letter or cut of a kind) and `sounds` (at a place) name. A name that begins with `data/` is a sound of LibreQuake.

| Field of a blow or sound | What it does |
|---|---|
| `at`, `on`, `later` | the place, or a list of places; what meets it: the `start` of the sound, its `peak` or its `end`; seconds later |
| `skip`, `long`, `in`, `out` | seconds: where the file begins, how much of it, fades |
| `gain`, `over`, `pitch` | dB; without what is under so many Hz; 0.7 is deeper and slower, 1.3 higher and faster |
| `space` | the tail of a dark hall, in seconds |
| `body`, `shape` | an engine gets a body: what it does, once more an octave deeper, between 45 and 170 Hz, so many dB louder than what lies there; `[[800, 1800, -3]]` = dB more or less in parts of the hearing |
| `from`, `to`, `long`, `fall`, `rough` | instead of a `file`: a low blow for a drop, a sine that falls from one pitch to another |

| Field of the film | What it does |
|---|---|
| `loudness` | LUFS of the finished film, -13 without it. True peaks are under -1 dB, measured after the AAC encoder |
| `music.levels` | `[["31.1", "32.4+16", -3.5, 0.1, [2500, 5000]]]`: from, to, dB, seconds to get there and back, and, if wished, only between two frequencies |
| `music.step_back` | while the game or a blow is about as loud as the music, the music steps back by so many dB: lows, middle, highs. `music.sharp` adds to it between 2400 and 4800 Hz |
| `voice` | the track of the voice in the music, if it lies beside it as `voice.wav`: while it speaks the game goes down by `game_down` dB, `sounds` and `blows` by `blows_down` dB above 180 Hz, and the music, without the voice, by `music_down` dB above 220 Hz. The voice goes up by `up` dB, and by `clear` dB more between 1800 and 5000 Hz, where the consonants are. `words` treats single words, `from` a place `to` a place: `up` and `clear` as above, `thin` = nothing under so many Hz, `shape`, and `space` = a dark hall of so many seconds, `under` = how many dB under the word |
| `snap` | how many dB more the first hundredths of a second of a shot or a blow get, so that they crack |
| `game_up` | the most that a quiet shot is made louder, in dB |
| `mix` | `{"kill_saw": {"over": 1}}`: like `sound` of that shot, and stronger. So the sound of a whole film can be set in one place, apart from the shots of the teams |
| `starve` | `[{"from": "7.3", "to": "9.1", "hz": 200, "narrow": 0.6}]`: a build-up that loses what lies under so many Hz, and that part of its width, little by little, so that the drop after it brings both back at once |
| `runs_down` | places before which everything slows down and stops for `long` seconds, like a tape that somebody holds |
| `hush` | `[{"from": "32.4+16", "to": "33.1", "way": 0.01}]`: everything is silent there, after `way` seconds of fading. A tenth of a second of nothing makes the blow after it harder |

Where the picture goes black (`dark`) the game is silent too. In slow motion the game sounds deeper. Without `music.wav` there is a click on every beat. `--sound`
makes only the sound, in seconds, with `music.wav`, `game.wav`, `rush.wav` and `blows.wav` beside it, as loud as in the film. The report says for every shot how
far the game stands above the music, and how much the limiter takes off: more than 4 dB means that something is too loud.

**Contact sheets.** `...-film-N.jpg` has a picture every half second with its bar (closer together for a part of the film), `...-cuts-N.jpg` a row for each cut:
four, two and one pictures before it, the cut, and one, two, four and eight after it.

## Credits

Pictures and sounds come out of our own engine. Maps, monsters, sounds and music: [LibreQuake](https://github.com/lavenderdotpet/LibreQuake),
BSD 3-clause licence, copyright 2019-2023 contributors to the LibreQuake project; its credits name Futuretime23, Markie Music and John S.
Weekley as musicians, not who made which track. Chainsaw: our own. The sky over the castle: Kloppenheim 02 (Pure Sky) by Greg Zaal, sky
edits by Jarod Guest, [Poly Haven](https://polyhaven.com/a/kloppenheim_02_puresky), CC0. Letters: Cantarell, SIL Open Font License 1.1.
