# The music of ULTRAQOOKED

This program writes and renders the songs of the game mode ULTRAQOOKED. Nothing in it is a recording of somebody else's music. The songs are
text, the instruments are [Pulsefern](https://github.com/intra-secdsm/pulsefern), sounds that this program computes, and recordings in the
public domain: single strokes on real drums, cymbals and iron, and the noises of a kitchen. The result is a loop in Ogg Vorbis for
`assets/qooked/music/`.

```sh
cd tools/music
cargo run --release -- list
cargo run --release -- render overcooked --out out     # overcooked.ogg, a project for Pulsefern, and a report
cargo run --release -- sounds --out out                # every sound of the palette as a WAV file, with measurements
cargo test --release
```

It needs Rust 1.95 or newer and ffmpeg. The first build fetches Pulsefern at a fixed commit. A song of three minutes takes about three minutes
and 4.5 GB of memory.

## The way of a song

1. `src/songs/<id>.rs` writes the notes in Pulsefern's notation and says who plays them.
2. Pulsefern plays every track by itself: drum machines, synthesizers, samplers, with their effects.
3. The desk (`src/desk.rs`) puts the tracks into five groups, overdrives and compresses each, adds three rooms, and makes everything step
   aside for the kick.
4. `src/master.rs` brings the sum to one loudness: -10 LUFS, true peak at most -2 dB before Vorbis adds about 1 dB. That is loud, because the
   game plays music at half its volume and lower, and guns fire over it. What rings on after the last bar is laid over the first one, and
   every filter and compressor knows the end when it begins. So the seam of the loop is like any other place.
5. `src/report.rs` says what can be measured: loudness, spectrum and width of every section, group and track, and whether the seam clicks.

## Notation

A pattern is text. `|` separates bars, all bars of a line are equally long, and a short line repeats until the pattern is full. A step is a
sixteenth. The key is set in `Score::new`; a note outside it needs an `n` directly after the pitch, or the program refuses it.

Drums, `"K x... x.g. | x... ..x2"`: a lane, then one character per step.

| Lanes | |
|---|---|
| `K` kick, `S` snare, `C` clap, `H` closed hat, `O` open hat, `R` rim | `L` low tom, `T` high tom, `Y` cymbal, `B` cowbell, `A` shaker, `Z` zap |

| Steps | |
|---|---|
| `.` rest, `x` hit, `X` accent, `o` soft, `g` ghost | `?` half of the time, `%` a quarter of the time, `2` to `8` a roll, `>x` late, `<x` early |

Melodies, `"E1! . . E2' | a:4 .:12"`: one word per step or longer. `C4,Eb4,G4` is a chord, `a` a chord named with `chords("a=C4,Eb4,G4")`, `.:4` a
rest of four steps, `12` slice 12 of a break of two bars.

| Behind a note | |
|---|---|
| `:3` steps long, `!` accent, `~` glides from the note before, `'` half as long, `v70` force | `?60` chance in percent, `*3` roll, `^12` `_12` slides up or down, `>20` `<20` late or early in ticks (240 a step), `r` backwards |

## Building a song

```rust
let mut s = Score::new("Title", "Techno", 138.0, "F", Scale::Phrygian, 500);   // 500 is straight, 540 swings a little
s.kit("Kick", &[(K, palette::kicks::club(29.0))]).pat("A", &["K x... x... x... x..."]);
s.bass("Acid", "Acid Saw").set(inst(synth::CUTOFF), 420.0).fx(Distortion, &[("drive", 18.0)]).plate(-20.0)
    .pat("A", &["F1! . F1 F2~ F1 . Ab1! . F1 . Gb1~ F1 . F1 C2 ."])
    .auto(inst(synth::CUTOFF), &[(0, 300.0), (127, 2400.0)]);
s.scene("Full", "AA");                       // one letter per track in the order they were added, '-' is silence
s.song(&[(Intro, "Full", 8)]);               // section, scene, bars
s.desk.strip(Bass).drive = 6.0;
```

- `kit(name, &[(lane, sound)])` is a drum machine that plays sounds of ours, in the middle; `.set(lane(H, drum::PAN), 0.3)`, `drum::TUNE` and
  `drum::LEVEL` work. A lane that is there more than once has variants, and its hits take turns; a kit has room for four of them. `play(name, sound)` is a sampler in stereo; C4 is the sound as it is. `bass`, `poly` and `track` take Pulsefern's presets,
  `drums` its kits.
- `mix(volume, pan, reverb, delay)`, `eq(low, mid, high)`, `fx(kind, &[(key, value)])`, up to six per track. Kinds and keys: `EffectKind::specs` in
  Pulsefern's `crates/pf-model/src/params.rs`.
- `lock(target, low, high, "3..7 ....")` sets a value per step from 0 to 9, `auto(target, &[(step, value)])` draws a line through points,
  `fx_lock` and `fx_auto` do the same with an effect, `route` connects an LFO, an envelope or the velocity with anything.
- `through(|x, step| x.drive(Shape::Tube, 12.0))` puts a chain of our own behind a track: it gets all that the track plays and the length of a
  step in seconds, and may do with it whatever `Sound` can. The fader and the rooms come after it. `src/palette/bass.rs` lives from this.
- `human(ticks, velocity)` moves the notes of the last pattern a little, always in the same way.
- Limits: 32 tracks, patterns of 256 steps, 256 patterns and scenes, 16 lines of automation per pattern.

## The desk

Every track belongs to a group: `Kick`, `Drums`, `Bass`, `Synth` or `Voice`. A track whose name begins with "Kick" is the kick, drum machines are
`Drums`, basses `Bass`, samplers `Voice`, everything else `Synth`; `.bus(Synth)` says otherwise. `.room(-12.0)`, `.plate(-15.0)` and `.cave(-9.0)` send a
track into a small hard room, a bright plate and a dark hall of steel, in dB. The answer is as loud as what was sent.

`s.desk.strip(Bass)` has `gain`, `drive` (lifts what is quiet and keeps the peaks: 3 is warm, 9 is dirt), `shape` (`Tanh`, `Tube`, `Clip`), `glue`
(dB that the compressor takes off the loud passages), `duck` (dB that every kick pushes the group down, from 2 ms before it) and `back` (seconds until it is
back), `low_cut`, `mono_below`, `width` and `air`. `s.desk.rooms` has the level of every room and how far the kick pushes them. `s.desk.sum` has `glue`, `drive`,
`clip`, `lows` and `highs` of the whole. The defaults suit techno.

## Sounds of our own

`src/dsp.rs` has what sounds are made of: oscillators, filters, envelopes, noise that is the same in every run, overdrive at eight times the
rate, a compressor, and `Sound` with methods to put in a row: `Sound::new(0.4, |t| ...).drive(Shape::Clip, 12.0).low_pass(8000.0).peak_to(-1.0)`.
`src/space.rs` puts a sound into a room. `src/sound.rs` has the chainsaw of the game and the robot: words spoken by eSpeak NG (`samples/make.sh`)
behind a vocoder that sings any chord.

`src/palette/` holds the finished sounds, one file per family. Five files of it give a song its face: `drummer.rs` plays recorded drums (`samples/cc0/`)
like somebody with two hands, `kitchen.rs` does the same on recorded pans, steel, doors, fire and steam (`samples/kitchen/`, cut out by its `make.py`),
`riff.rs` is a bass that is half a chainsaw and a lead that is half a guitar, `voice.rs` has the robot and the chainsaw, and `kicks.rs` the floor. `src/songs/ultra_trailer.rs`, the music of the trailer, shows all of them at work.

## Credits

[Pulsefern](https://github.com/intra-secdsm/pulsefern) 0.2.0 plays the music (MIT or Apache-2.0). `src/notation.rs` is its notation with our additions, see
`LICENSE-PULSEFERN`. [eSpeak NG](https://github.com/espeak-ng/espeak-ng) speaks the words of the robot. The recorded drums and cymbals are single strokes from Big Rusty
Drums by [Karoryfer Lecolds](https://github.com/sfzinstruments/karoryfer.big-rusty-drums), the claps and the iron from the [Versilian Community Sample
Library](https://github.com/sgossner/VCSL), both CC0 1.0; `samples/cc0/SOURCES.tsv` names the file behind every one. The kitchen and the forge are field recordings
from [FSD50K](https://zenodo.org/records/4060432), only such as their makers gave away under CC0 1.0; `samples/kitchen/SOURCES.tsv` names clip and maker. Everything
else here, the songs too, is part of Qooked (GPL-2.0-or-later).
