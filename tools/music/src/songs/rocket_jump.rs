//! Rocket Jump: 104 bars at 160 BPM, 2:36, a loop in G minor. Breakbeat rave, a little too fast and too happy to be healthy.
//!
//! The hook is the title. A hoover sings it in 3+3+10 sixteenths, rock-et JUMP: root, root, and off it goes, an octave the first
//! time and higher later on. Kick and bass jump with it: for half a bar there is only air below, and on the next one all of it
//! lands. The drummer is on a record that turns a quarter too fast. A sampler has cut the record into 32 pieces, and the kick
//! and the big snare follow every cut. Twice they let go, and the record flies on without a floor until the next drop.
//!
//!     bars   1-  8  run-up       the hook in the cellar, the robot sings the name; from bar 5 no floor, then a breath of nothing
//!     bars   9- 24  drop one     it lands on an oven door: the hook on top, chords G G Eb F; then the stabs answer every jump
//!     bars  25- 32  drummer      he and the half chainsaw alone, on the motif of the soundtrack, and a whole one that answers
//!     bars  33- 48  stabs        the happy part: a riff of rave chords over a grinding bass, chords Eb F G Bb
//!     bars  49- 56  chase        the kick runs straight, the hook hurries, the motif on a frying pan
//!     bars  57- 64  half time    a hand slows the record to half its speed: a giant plays, the motif crawls; "jump, jump"
//!     bars  65- 80  double jump  the cuts come back twice as dense, the hook jumps again in mid-air; then over the happy chords
//!     bars  81- 88  hands up     no floor: the happy riff and claps in the open, it climbs, he rolls and stops dead
//!     bars  89- 96  everything   the heavy kick of the chase plays the hook too: a jump in every bar, each one higher
//!     bars  97-104  rewind       four bars as it began, three of the drummer alone, and a hand spins the record back to bar 1
use super::prelude::*;
use palette::{drummer, kicks, metal, moves, riff, synth as syn, voice};
use std::f64::consts::PI;

const BPM: f64 = 160.0;
/// Every second sixteenth is a little late.
const SWING: f64 = 0.53;
/// G1, the root. Every kick and every blow is tuned to it.
const ROOT: f64 = 31.0;

// The records ---------------------------------------------------------------------------------------------------------

/// Two bars of the drummer: three kicks take off and leave the rest of the bar to his hands, the second bar lands.
const ONE: &[&str] = &[
    "K X..x ..X. .... .... X.x. .... ..X. .x..",
    "S .... X..g .gg. X..g .g.. X..g .g.. X.gg",
    "H X.xg x.xo x.xg x.xo X.xg x.xo x.xg x...",
    "O .... .... .... .... .... .... .... ..x.",
];
/// The take on which he forgets himself: a crash, a snare where none belongs, a roll that runs into the toms.
const TWO: &[&str] = &[
    "K X.X. ..x. X... ..x. X..X ..X. .... ....",
    "S .... X.gg ..X. g.X. .... X... goxX ....",
    "R ..x. x.x. x.x. x.x. X.x. x.x. .... ....",
    "H ...g .g.o .g.g .g.o .g.g .g.o .... ....",
    "Y X... .... .... .... .... .... .... ....",
    "T .... .... .... .... .... .... .... X.o.",
    "L .... .... .... .... .... .... .... .o.X",
];

/// A record that turns a quarter too fast: higher, shorter and more nervous than anybody plays.
fn record(lines: &[&str], seed: u64) -> Sound {
    const FAST: f64 = 1.26;
    let s = drummer::worn(drummer::play(lines, BPM / FAST, 0.5, 0.0, seed), 0.4).speed(FAST);
    s.high_pass(120.0).peak_to(-1.0)
}

/// The record under a hand, from a place in seconds on: `speed` 1 is as it was cut, 0 stands still, below 0 it runs backwards.
fn hand(record: &Sound, from: f64, seconds: f64, speed: impl Fn(f64) -> f64) -> Sound {
    let n = record.0.len();
    let mut at = from * 48_000.0;
    let mut dull = [[Svf::default(); 2]; 2];
    Sound::stereo(seconds, |t| {
        let v = speed(t);
        at = (at + v).rem_euclid(n as f64);
        let (k, part) = (at as usize, at.fract());
        // The slower it turns, the less the needle hears.
        let open = (15_000.0 * v.abs()).clamp(60.0, 17_000.0);
        [0, 1].map(|c| {
            let [a, b] = [0, 1].map(|i| record.0[(k + i) % n][c] as f64);
            let first = dull[c][0].run(a + (b - a) * part, open, 0.6)[0];
            dull[c][1].run(first, open, 0.9)[0]
        })
    })
}

// The cuts ------------------------------------------------------------------------------------------------------------
// A word is a piece of the record and how many sixteenths it lasts. `16:4` is the first beat of its second bar, `b16:4` the
// same on the other record, `28*2` twice in the time of one, `28r` backwards, `.:4` silence. From `-` on there is no floor: the
// record plays, kick and big snare do not.

/// How long a word lasts.
fn length(word: &str) -> usize {
    word.split_once(':').map_or(1, |(_, n)| n.parse().unwrap_or(1))
}
/// What one of the two decks plays, with rests for the other.
fn deck(cuts: &str, second: bool) -> String {
    let own = |w: &str| match w.strip_prefix('b') {
        _ if w.starts_with(['|', '.']) => w.to_string(),
        Some(w) if second => w.to_string(),
        None if !second => w.to_string(),
        _ => format!(".:{}", length(w)),
    };
    cuts.split_whitespace().filter(|w| *w != "-").map(own).collect::<Vec<_>>().join(" ")
}
/// What a drum of the records does while the sampler plays the cuts: a character per sixteenth.
fn struck(cuts: &str, drum: char) -> Vec<char> {
    let mut floor = true;
    let one = |w: &str| -> Vec<char> {
        floor &= w != "-";
        match w {
            "|" => return vec!['|'],
            "-" => return vec![],
            _ if !floor => return vec!['.'; length(w)],
            _ => {}
        }
        let (record, name) = w.strip_prefix('b').map_or((ONE, w), |name| (TWO, name));
        let line = record.iter().find(|l| l.starts_with(drum)).map_or("", |l| &l[1..]);
        let line: Vec<char> = line.chars().filter(|c| *c != ' ').collect();
        let piece = name.chars().take_while(char::is_ascii_digit).collect::<String>().parse::<usize>();
        let piece = piece.ok().filter(|_| !name.contains('r'));
        // A piece that is repeated never gets to the next one.
        let until = if name.contains('*') { 1 } else { length(w) };
        let at = |i: usize| piece.filter(|_| i < until).and_then(|k| line.get(k + i)).copied().unwrap_or('.');
        (0..length(w)).map(at).collect()
    };
    cuts.split_whitespace().flat_map(one).collect()
}

/// A pattern of the cuts per part of the song, eight bars each.
const CUTS: &[(&str, &str)] = &[
    // Run-up. In bar 3 he leaves room for the robot. From bar 5 on there is no floor, and at the end he runs on the spot.
    (
        "A",
        "0:16 | 16:16 | 0:3 0:3 0:2 8:2 10 9 12:4 | 16:8 26:2 28:2 16 30:2 31 \
         | - 0:8 10 9 10 9 12:4 | 16:10 28*2:2 28:2 31 15 | 0:4 4:4 b8:4 12:4 | 0:2 4:2 0:2 4*2:2 .:8",
    ),
    // Drop one.
    (
        "B",
        "0:16 | 16:16 | 0:8 10 9 10 9 12:4 | 16:8 26:2 16 28 20:2 30 31 \
         | 0:16 | 16:4 20:4 b8:4 28:4 | 0:8 15 9 10 15 12:2 14 9 | 16:4 20:4 .:8",
    ),
    (
        "C",
        "0:8 b6:2 10 9 12:4 | 16:4 20:4 24 25 26 16 28:4 | 0:8 b24:4 28:4 | 16:4 20:2 26 16 b10:2 28:2 9 b10 30 31 \
         | 0:16 | b16:8 26:2 28*2:2 28:4 | 0:8 10 28 9 15 12:2 28 31 | 0:2 4:2 b10:2 4*3:2 .:8",
    ),
    // The drummer alone: no bar is like another.
    (
        "D",
        "b0:8 8:4 12:4 | 16:4 20:4 b22:6 28:2 | 0:3 0:3 4:2 10:2 0:2 12:4 | 28r:2 28:2 16:2 20:4 b26:2 b28:4 \
         | 0:4 4:2 4*2:2 26:2 16:2 12:4 | b0:16 | 0:2 28 0 4:2 28 0 16 18 20:2 28*4:2 28:2 | b16:8 .:8",
    ),
    // Stabs: he rolls along, the riff has the surprises.
    (
        "E",
        "0:6 9 7 8:2 26:2 12:4 | 16:8 8:2 26:2 28:4 | 0:6 7 9 24:2 26:2 12:4 | 16:4 20:4 26:2 28:2 b24:4 \
         | 0:6 9 7 10:2 26:2 28:4 | 16:8 24:4 12:4 | b0:4 b4:4 8:2 26:2 12:4 | 16:4 20:4 .:8",
    ),
    (
        "F",
        "b0:4 4:2 9 7 8:2 26:2 12:4 | 16:8 8 28 26:2 28:4 | 0:6 7 9 24 28 26:2 12:4 | b16:8 26:2 28:2 b24:4 \
         | b0:4 4:2 15 7 10:2 26:2 28:4 | 16:8 24:2 28*2:2 12:4 | b0:8 b8:4 12:4 | 16:4 20:4 .:8",
    ),
    // Chase: the kick runs by itself, so these are the pieces without one.
    (
        "G",
        "8:4 4:2 14:2 8:4 12:4 | 8:4 20:4 8:4 28 9 30 31 | 8:4 4:2 14:2 8:2 28 15 12:4 | 8:4 20:4 b24:4 28 31 30 31 \
         | 8:4 4:2 14:2 8:4 12:4 | 8:2 28 9 20:4 8:4 28 9 30 31 | 8:4 4:4 28 15 9 10 12:4 | 8:4 20:4 .:8",
    ),
    // Twice as dense.
    (
        "H",
        "0:2 28 15 4:2 0:2 26 28 16:2 12:2 b26 b27 | 16 28 18 9 20:2 b10 16 0 28 26:2 28*2 28 30 31 \
         | 0:2 b10 7 4:2 0:2 28r 28 26:2 12 28 b26 b27 | 16 9 18 28 20:2 26 16 b24:4 28 26 b28:2 \
         | 0:2 28 15 4 28 0:2 26 28 16 9 12:2 b26 b27 | b0:2 b10 9 b4 28 26:2 0 b10 26 28 b14:2 28*2:2 \
         | 0 28 0 15 4:2 b8:2 28 9 26 28 12:2 b26 b27 | 16 28 18 9 20 28 0 28 .:8",
    ),
    (
        "I",
        "b0:2 28 15 4:2 0:2 26 28 16:2 12:2 b26 b27 | 16 28 18 9 20:2 b10 16 0 28 26:2 28*2 28 30 31 \
         | b0:2 b10 7 4 28 0:2 28r 28 26:2 12 28 b26 b27 | b16:4 20:2 26 16 b22:6 28:2 \
         | b0:2 28 15 4 28 0:2 26 28 16 9 12:2 b26 b27 | b0:2 b10 9 b4 28 26:2 0 b10 26 28 b14:2 28*2:2 \
         | 0 28 0 15 4:2 b8:2 28 9 26 28 12:2 b26 b27 | 0:2 4:2 b10:2 28*4:2 .:8",
    ),
    // Hands up: the whole part has no floor, and he cannot sit still.
    (
        "L",
        "- 0:4 4:2 9 7 8 28 26:2 12:2 b26 b27 | 16:4 20:2 28 9 8 28 26:2 28:2 30 31 \
         | 0:4 4:2 15 7 10 28 26:2 12:2 b26 b27 | 16:4 20:4 26:2 28*2:2 b24:4 \
         | 0:4 4:2 9 7 8 28 26:2 12:2 b26 b27 | 16:4 20:2 b10 9 24 28 26:2 28:4 \
         | 0:4 4:2 28 7 10 28 26:2 12:2 28*2:2 | 16:2 20:2 16:2 20:2 .:8",
    ),
    // Rewind: the way it began. The last bar belongs to the hand.
    (
        "J",
        "0:16 | 16:16 | 0:8 b24:4 28:4 | 16:4 20:4 b8:4 28:4 | 0:16 | 16:8 26:2 28*2:2 28:4 | 0:8 10 9 10 9 12:4 | .:16",
    ),
];

// Kicks, blows, words -------------------------------------------------------------------------------------------------

/// The weight below the kicks of the record: round and short.
fn kick() -> Sound {
    let s = kicks::electro(ROOT).cut(0.0, 0.3).fade_out(0.12);
    s.lows(50.0, -1.0).eq(105.0, 0.9, 2.0).highs(2500.0, 4.0).peak_to(-1.0)
}

/// The heavy kick, for the chase and the last drop: clean below 110 Hz, and above that whatever a clipper does to it.
fn straight_kick() -> Sound {
    let low = kicks::club(ROOT).low_pass(110.0).lows(50.0, -1.0).eq(100.0, 0.9, 2.5).peak_to(0.0);
    let top = kicks::hard(ROOT).high_pass(110.0).peak_to(0.0).drive(Shape::Clip, 5.0).eq(330.0, 0.9, -4.0);
    let top = top.eq(2600.0, 0.8, 3.0).map(|t, x| x.map(|v| v * fall((t - 0.03).max(0.0), 0.4))).peak_to(0.0);
    let s = low.add(&top, 0.0, -3.0).cut(0.0, 0.34).fade_out(0.06).peak_to(0.0);
    s.drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// A fill by hand, half a bar, stroke by stroke: the place in sixteenths, the drum, its level in dB, as in `2.05:T-6`.
fn fill(strokes: &str, seed: u64) -> Sound {
    let stroke = |w: &str| {
        let (place, rest) = w.split_once(':').unwrap_or((w, "S"));
        let (drum, level) = rest.split_at(1);
        (place.parse().unwrap_or(0.0), drum.chars().next().unwrap_or('S'), level.parse().unwrap_or(0.0))
    };
    let strokes: Vec<(f64, char, f64)> = strokes.split_whitespace().map(stroke).collect();
    let s = drummer::worn(drummer::fill(&strokes, 8.0, BPM, seed), 0.3).high_pass(75.0).peak_to(0.0);
    let s = s.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0);
    s.cut(0.0, moves::seconds(2.0, BPM)).fade_out(0.03)
}

/// Bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_b").add(&sound::take("clash"), 0.0, -3.0).add(&sound::take("crash_a"), 0.004, -5.0);
    s.high_pass(300.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Where the rocket comes down: the oven door, a pan, and one bite of the chainsaw.
fn landing() -> Sound {
    let bite = voice::saw_hit().cut(0.0, 0.35).fade_out(0.12).high_pass(160.0).peak_to(-3.0);
    let s = metal::oven_door().peak_to(0.0).add(&metal::pan(43.0), 0.0, -5.0).add(&bite, 0.0, 0.0);
    s.peak_to(0.0).drive(Shape::Clip, 5.0).high_pass(60.0).cut(0.0, 1.4).fade_out(0.7).peak_to(-1.0)
}

/// The robot sings. `path` says at which sixteenth which second of the spoken name is heard, `bend` how far he is off the root.
fn sing(path: &[(f64, f64)], bend: impl Fn(f64) -> f64) -> Sound {
    let step = moves::seconds(0.25, BPM);
    let at = |t: f64| {
        let k = path.partition_point(|p| p.0 * step <= t).clamp(1, path.len() - 1);
        let ((from, a), (to, b)) = (path[k - 1], path[k]);
        a + (b - a) * (t / step - from) / (to - from)
    };
    let bend = |t: f64| bend(t / step);
    let all = path[path.len() - 1].0 * step;
    let v = sound::Speech::of("rocket_jump");
    let tone = |notes: &[f64], cents: f64| sound::reeds(all, notes, cents, bend).peak_to(0.0);
    let motor = sound::motor(all, |t| 0.5 * hz(43.0 + bend(t))).peak_to(0.0);
    let throat = tone(&[43.0, 50.0, 55.0], 8.0).add(&motor, 0.0, -3.0).peak_to(0.0).drive(Shape::Tube, 10.0);
    let chest = v.by(&tone(&[31.0, 43.0], 3.0), at, 1.0, -60.0).low_pass(300.0).mono().peak_to(0.0);
    let s = v.by(&throat, at, 1.0, -6.0).peak_to(0.0).add(&chest, 0.0, -3.0).peak_to(0.0).drive(Shape::Tube, 9.0);
    s.highs(3000.0, 2.0).fade_out(0.02).peak_to(-1.0)
}
/// He has the tune first: "rock-et" on the root, and "jump" takes off, hangs an octave higher and lands on its P. The vowels
/// lie on 0, 3 and 6, their consonants before them, and the U lasts as long as it takes.
fn title() -> Sound {
    const ROCK_ET: [(f64, f64); 7] =
        [(0.0, 0.05), (2.2, 0.36), (2.4, 0.42), (3.0, 0.5), (4.6, 0.62), (4.9, 0.67), (5.4, 0.74)];
    const JUMP: [(f64, f64); 7] =
        [(5.6, 1.07), (6.0, 1.12), (6.4, 1.17), (11.5, 1.28), (13.7, 1.5), (14.0, 1.56), (15.0, 1.64)];
    sing(&[ROCK_ET, JUMP].concat(), |x| 12.0 * (rise(x - 6.0, 2.5) - rise(x - 11.3, 2.7)))
}
/// "Jump, jump", the vowels on 1 and 5: the second one takes off where the first one hangs, as the hook does right after it.
fn double_jump() -> Sound {
    const ONCE: [(f64, f64); 7] =
        [(0.3, 1.06), (1.0, 1.13), (2.9, 1.31), (3.6, 1.5), (3.8, 1.55), (4.2, 1.62), (4.3, 1.65)];
    const AGAIN: [(f64, f64); 7] =
        [(4.3, 1.06), (5.0, 1.13), (7.1, 1.31), (7.9, 1.5), (8.1, 1.55), (8.6, 1.62), (8.9, 1.65)];
    sing(&[ONCE, AGAIN].concat(), |x| 12.0 * rise(x - 1.1, 1.6) + 7.0 * rise(x - 5.1, 1.6))
}

/// A track that plays pieces of a record, the numbers of its patterns. A new piece cuts off the last one.
fn pieces<'a>(s: &'a mut Score, name: &str, record: Sound) -> Part<'a> {
    let part = s.play(name, record).bus(Drums).set(inst(sampler::MODE), 1.0).set(inst(sampler::POLY), 0.0);
    part.set(inst(sampler::RELEASE), 0.012)
}

/// The run-up, pattern A, keeps something back.
fn hold<'a>(part: Part<'a>, pattern: &str, level: f32) -> Part<'a> {
    if pattern == "A" { part.auto(chan(strip::VOLUME), &[(0, level)]) } else { part }
}
/// Where the floor goes away, in the patterns A and L, the record comes closer and gets thinner until the landing.
fn thin<'a>(part: Part<'a>, pattern: &str) -> Part<'a> {
    match pattern {
        "A" => part
            .fx_auto(0, "cutoff", &[(0, 40.0), (63, 40.0), (64, 180.0), (120, 900.0)])
            .auto(chan(strip::VOLUME), &[(0, 3.0), (63, 3.0), (64, 6.0)]),
        "L" => {
            part.fx_auto(0, "cutoff", &[(0, 200.0), (64, 240.0), (120, 1300.0)]).auto(chan(strip::VOLUME), &[(0, 6.0)])
        }
        _ => part,
    }
}

pub fn song() -> Score {
    let mut s = Score::new("Rocket Jump", "Breakbeat", BPM, "G", Scale::Minor, (SWING * 1000.0) as u16);
    let (one, two) = (record(ONE, 3), record(TWO, 8));
    let half = moves::seconds(2.0, BPM);

    // Drums -----------------------------------------------------------------------------------------------------------

    // Kick and big snare do what the record does, wherever the cuts put it.
    let mut kick = s.kit("Kick", &[(K, kick())]).mix(0.0, 0.0, 0.0, 0.0);
    for (name, cuts) in CUTS {
        kick = hold(kick.pat(name, &[&format!("K {}", struck(cuts, 'K').iter().collect::<String>())]), name, -2.5);
    }
    // The feet of the giant: the same strokes, twice as far apart. The first ones belong to the boom.
    let feet = |cuts: &str| struck(cuts, 'K').iter().map(|c| format!("{c}.")).collect::<String>();
    kick.pat("K", &[&format!("K {} {} {}", ".".repeat(8), feet("4:12 16:16"), feet("0:16 16:10 .:6"))])
        .auto(chan(strip::VOLUME), &[(0, -1.5)]);
    s.kit("Kick Straight", &[(K, straight_kick())])
        .mix(-1.5, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. X... \
               | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... .... ...."],
        )
        // The last drop: rock-et JUMP, and two steps more.
        .pat(
            "I",
            &["K X..X ..X. X... X... | X..X ..X. X... X... | X..X ..X. X... X.x. | X... X... X... X..x \
               | X..X ..X. X... X... | X..X ..X. X... X... | X..X ..X. X... X.x. | X... X... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, 0.0)]);
    let mut whip = s.play("Whip", drummer::whip().highs(5000.0, 3.0).peak_to(-1.0)).bus(Drums);
    for (name, cuts) in CUTS {
        // All its force on the two and the four, less in between.
        let mut step = 0;
        let words = struck(cuts, 'S').into_iter().map(|c| {
            step += (c != '|') as u32;
            match c {
                'X' if step % 8 == 5 => "C4!",
                'X' => "C4v64",
                '|' => "|",
                _ => ".",
            }
        });
        whip = hold(whip.pat(name, &[&words.collect::<Vec<_>>().join(" ")]), name, -3.5);
    }
    // For the giant once a bar, on the three, and lower.
    whip.mix(-1.5, 0.0, 0.0, 0.0)
        .room(-16.0)
        .cave(-22.0)
        .pat("K", &[&format!("{} .:16", ".:8 G3!:8 ".repeat(7))])
        .auto(chan(strip::VOLUME), &[(0, -4.0)]);
    for (name, record, second) in [("Break", &one, false), ("Break wild", &two, true)] {
        let part = pieces(&mut s, name, record.clone()).mix(4.5, 0.0, 0.0, 0.0).room(-18.0);
        let mut part = part.fx(Filter, &[("type", 2.0), ("cutoff", 40.0), ("resonance", 0.0)]);
        for (name, cuts) in CUTS {
            part = thin(part.pat(name, &[&deck(cuts, second)]), name);
        }
    }
    // The same record at half its speed: two bars last four, and he weighs three hundred kilos.
    pieces(&mut s, "Giant", one.clone().speed(0.5).lows(200.0, 3.0).peak_to(-1.0))
        .mix(1.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        .cave(-20.0)
        .pat("A", &["0:64 | 0:32 16:20 .:12"]);
    // Tops, three forces, four bars each. They are cut like the breaks, a piece is an eighth note, and rest in the holes.
    let hats = |lines: &[&str], seed: u64| {
        let s = drummer::play(lines, BPM, SWING, 1.0, seed).high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
        s.high_pass(900.0).peak_to(-1.0)
    };
    let closed = hats(&["H x.gx .gx. x.gx .gxg | x.gx .gx. xg.x .xg. | x.gx .gx. x.gx .gxg | xgx. x.gx .x.g x.xx"], 5);
    pieces(&mut s, "Hats", closed)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &[".:64 0:56 .:8"])
        .pat("C", &["16:32 0:32 8:16 24:16 0:24 .:8"])
        .pat("D", &["8:16 0:16 24:16 16:16 0:32 16:24 .:8"])
        .pat("J", &["0:64 0:48 .:16"]);
    let open = hats(
        &[
            "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. .x..",
            "H x..g x..g x.gg x..g | x..g xg.g x..g x.og | x..g x..g x.gg x..g | x..g xg.g x..g x..o",
        ],
        6,
    );
    pieces(&mut s, "Hats open", open)
        .mix(-2.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &["16:32 0:32 16:32 0:24 .:8"]);
    s.play("Claps", drummer::claps())
        .bus(Drums)
        .mix(-8.0, 0.0, 0.0, 0.0)
        .plate(-20.0)
        .pat("A", &[". . . . C4 . . . . . . . C4! . . . | . . . . C4 . . . . . . . C4! . . C4v60"])
        // Without a floor they have to carry the two and the four.
        .pat("L", &[&format!("{} .:48", ". . . . C4! . . . . . . . C4! . . . ".repeat(5))])
        .auto(chan(strip::VOLUME), &[(0, -2.5)]);
    // He rolls out of the part without a floor, two bars and a half, and stops dead.
    s.play("Roll", drummer::roll(10, BPM)).bus(Drums).mix(2.0, 0.0, 0.0, 0.0).room(-14.0).pat("A", &[".:80 C4:48"]);
    // Fills, none like another, on one record that has room for eight.
    let fills = [
        // Bar 16: down the stairs, and he trips over the last step.
        "0:S-1 1.04:S-12 2:T-3 3.05:T-8 4:L-1 5.5:L-7 6.04:F-1",
        // Bar 32: threes against the four.
        "0:T-1 1.33:T-6 2.67:S-3 4:L-1 5.33:L-6 6.67:F-0.5",
        // Bar 40: two flams and the floor.
        "0:S-11 0.3:S-1 2.05:L-5 3:F-2 3.95:S-11 4.25:S-0.5 6:F-3 7.05:F-1",
        // Bar 48: all the way down, in sixteenths.
        "0:T-3 1.03:T-9 1.97:T-4 3.04:L-7 4:L-2 5.02:L-8 5.96:F-3 7:F-0.5",
        // Bar 56: he falls over, slowly.
        "0:S-1 2.1:T-3 4.3:L-2 6.6:F-1",
        // Bar 72: a gallop.
        "0:S-1 0.98:T-9 1.98:T-2 3.02:S-3 4:L-8 4.98:L-2 6:F-4 6.52:F-8 7.02:F-0.5",
        // Bar 88: the roll has stopped, nothing, and two steps up to the edge.
        "5.96:F-3 7:F-0.5",
        // Bar 96: one stroke, and air.
        "0:S-0.5 0.04:F-2 3:T-7 6:F-3 6.98:F-1",
    ];
    let all = fills.iter().zip(21..).fold(Sound::silence(8.0 * half), |s, (f, seed)| {
        let at = (seed - 21) as f64 * half;
        s.add(&fill(f, seed), at, 0.0)
    });
    let mut fills = pieces(&mut s, "Fills", all.cut(0.0, 8.0 * half)).mix(3.5, 0.0, 0.0, 0.0).room(-12.0).cave(-21.0);
    for (i, name) in ["B", "D", "E", "F", "G", "H", "L", "I"].iter().enumerate() {
        fills = fills.pat(name, &[&format!(".:120 {}:8", 4 * i)]);
    }
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:127"])
        .pat("B", &["C4! .:63 | C4v60 .:63"]);

    // Bass ------------------------------------------------------------------------------------------------------------

    // Lines that the sub and a rough voice above it play together. The last one is the motif, twice as slow, and its first
    // note is the boom.
    const ROLL: &str = "Eb2!:9 . Eb2!:4 .:2 | F2!:9 . F2!:4 A2~:2 | G2!:9 . G2!:4 .:2 | Bb2!:9 . Bb2!:3 A2~:3 \
         | Eb2!:9 . Eb2!:4 .:2 | F2!:9 . F2!:4 A2~:2 | Bb2!:9 . Bb2!:4 .:2 | D2!:7 .:9";
    const SKIP: &str = "Eb2!:6 .:2 Eb2!:3 Eb2:3 .:2 | F2!:6 .:2 F2!:3 C3:3 A2~:2 | G2!:6 .:2 G2!:3 G2:3 .:2 \
         | Bb2!:6 .:2 Bb2!:3 A2~:3 F2~:2 | Eb2!:6 .:2 Eb2!:3 Eb2:3 .:2 | F2!:6 .:2 F2!:3 C3:3 A2~:2 \
         | Bb2!:6 .:2 Bb2!:3 Bb2:3 .:2 | D2!:7 .:9";
    const CRAWL: &str = ".:6 G2:6 Bb2!~:4 | A2~:6 G2~:6 Db3n!~:4 | G2!:6 G2:6 Bb2!~:4 | A2~:6 G2~:5 .:5 \
         | G2!:6 G2:6 Bb2!~:4 | A2~:6 G2~:6 Db3n!~:4 | G2!:6 G2:6 Bb2!~:4 | A2~:4 .:12";
    // The floor. It jumps with the kick: an octave up on the third stroke, and then it is gone until the landing.
    palette::bass::sub(&mut s, "Sub")
        // Less of the octave that its valve adds: that range belongs to the kick.
        .set(inst(synth::LEVEL), -4.0)
        .mix(-2.5, 0.0, 0.0, 0.0)
        // Four bars, then the run-up leaves the ground.
        .pat(
            "A",
            &["G2!:3 G2:3 G2:3^12 .:7 | G2!:8 .:2 F2!:3 . D2:2 | G2!:3 G2:3 G2:3^12 .:7 | F2!:8 .:2 F2!:3 . A2~:2 \
             | G2!:3 .:13 | .:16 | .:16 | .:16"],
        )
        .auto(chan(strip::VOLUME), &[(0, -3.5)])
        .pat(
            "B",
            &["G2!:3 G2:3 G2:3^12 .:7 | G2!:8 .:2 F2!:3 . D2:2 | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:8 .:2 F2!:3 . A2~:2 \
             | G2!:3 G2:3 G2:3^12 .:7 | G2!:8 .:2 Bb2!:3 . D2:2 | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:7 .:9"],
        )
        // The motif: 1 1 b3 2 1 b5.
        .pat(
            "D",
            &["G2!:3 G2:3 Bb2!~:2 A2~:3 G2~:3 Db3n!~:2 | G2!:6 .:2 F2!:3 . D2!:3 . \
             | G2!:3 G2:3 Bb2!~:2 A2~:3 G2~:3 Db3n!~:2 | C3!:3 A2~:3 F2~:2 G2!:5 .:3 \
             | G2!:3 G2:3 Bb2!~:2 A2~:3 G2~:3 Db3n!~:2 | G2!:6 .:2 F2!:3 . D2!:3 . \
             | G2!:3 G2:3 Bb2!~:2 A2~:3 G2~:3 Db3n!~:2 | D2!:6 .:10"],
        )
        .pat(
            "H",
            &["G2!:3 G2:3 G2:3^12 .:7 | G2!:6 .:2 G2!:2 F2!:3 . D2:2 | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:6 .:2 F2!:5 . A2~:2 \
             | G2!:3 G2:3 G2:3^12 .:7 | G2!:6 .:2 Bb2!:5 . D2:2 | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:7 .:9"],
        )
        // Below the stabs the floor stays where it is: only the rest flies.
        .pat("E", &[ROLL])
        .pat("F", &[SKIP])
        .pat(
            "J",
            &["G2!:3 G2:3 G2:3^12 .:7 | G2!:8 .:2 F2!:3 . D2:2 | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:6 .:10 \
             | .:16 | .:16 | .:16 | .:16"],
        )
        .pat("K", &[CRAWL])
        .auto(chan(strip::VOLUME), &[(0, -5.5)])
        // The same jumps over the chords of the happy part.
        .pat(
            "M",
            &["Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:6 .:2 F2!:2 F2!:3 . A2:2 | G2!:3 G2:3 G2:3^12 .:7 | Bb2!:6 .:2 Bb2!:5 . F2:2 \
             | Eb2!:3 Eb2:3 Eb2:3^12 .:7 | F2!:6 .:2 F2!:5 . A2~:2 | Bb2!:3 Bb2:3 Bb2:3^12 .:7 | D2!:7 .:9"],
        )
        // Without a floor: four long notes below the stabs, and then not even that.
        .pat("L", &["Eb2!:14 .:2 | F2!:14 .:2 | G2!:14 .:2 | Bb2!:9 A2~:5 .:2 | .:16 | .:16 | .:16 | .:16"])
        .auto(chan(strip::VOLUME), &[(0, -6.0)]);
    // The bass of the soundtrack, half a chainsaw, does what happens on the ground: "rock-et", hard and short, and then it lets
    // go. In the next bar it lands. Six lines of eight bars, on one tape that has room for eight.
    let growl = [
        // Drop one, 9-16.
        "G1!:2 . G1!:2 .:11 | G1!:4 .:6 F1!:2 .:2 D1!:2 | Eb1!:2 . Eb1!:2 .:11 | F1!:4 .:6 F1!:2 .:2 A1!~:2 \
         | G1!:2 . G1!:2 .:11 | G1!:4 .:6 Bb1!:2 .:2 D1!:2 | Eb1!:2 . Eb1!:2 .:11 | F1!:4 .:12",
        // Drop one, 17-24: it stamps when it lands, and leaves the end of the bar to the stab.
        "G1!:2 . G1!:2 .:11 | G1!:3 .:3 G1' G1!:2 . F1!:2 .:4 | Eb1!:2 . Eb1!:2 .:11 | F1!:3 .:3 F1' F1!:2 . A1!:2 .:4 \
         | G1!:2 . G1!:2 .:11 | G1!:3 .:3 G1' G1!:2 . Bb1!:2 .:4 | Eb1!:2 . Eb1!:2 .:11 | F1!:6 .:10",
        // Alone with the drummer: the motif, 1 1 b3 2 1 b5, and air for the chainsaw.
        "G1!:2 . G1:2 . Bb1!:2 A1!:2 . G1:2 . Db2!:2 | G1!:3 .:13 \
         | G1!:2 . G1:2 . Bb1!:2 A1!:2 . G1:2 . Db2!:2 | C2!:2 . A1:2 . F1:2 G1!:3 .:5 \
         | G1!:2 . G1:2 . Bb1!:2 A1!:2 . G1:2 . Db2!:2 | G1!:3 .:13 \
         | G1!:2 . G2!:2 . Bb1!:2 A1!:2 . G2!:2 . Db2!:2 | D1!:4 .:12",
        // Double jump: the landings hop as well.
        "G1!:2 . G1!:2 .:11 | G1!:2 . G1' .:2 G1' . G1!:2 F1!:2 .:2 D1!:2 \
         | Eb1!:2 . Eb1!:2 .:11 | F1!:2 . F1' .:2 F1' . F1!:4 .:2 A1!~:2 \
         | G1!:2 . G1!:2 .:11 | G1!:2 . G1' .:2 G1' . Bb1!:4 .:2 D1!:2 | Eb1!:2 . Eb1!:2 .:11 | F1!:4 .:12",
        // The last eight: the chords in the rhythm of the motif, without a pause.
        "Eb1!:2 . Eb1:2 . Eb1!:2 Eb2!:2 . Eb1:2 . Eb1!:2 | F1!:2 . F1:2 . F1!:2 F2!:2 . F1:2 . A1!:2 \
         | G1!:2 . G1:2 . G1!:2 G2!:2 . G1:2 . G1!:2 | Bb1!:2 . Bb1:2 . Bb1!:2 Bb2!:2 . A1:2 . F1!:2 \
         | Eb1!:2 . Eb1:2 . Eb1!:2 Eb2!:2 . Eb1:2 . Eb1!:2 | F1!:2 . F1:2 . F1!:2 F2!:2 . F1:2 . A1!:2 \
         | Bb1!:2 . Bb1:2 . Bb1!:2 Bb2!:2 . Bb1:2 . Bb1!:2 | D1!:2 . D1:2 . D1!:2 .:8",
        // Double jump, 73-80, over the chords of the happy part.
        "Eb1!:2 . Eb1!:2 .:11 | F1!:2 . F1' .:2 F1' . F1!:2 F1!:2 .:2 A1!:2 \
         | G1!:2 . G1!:2 .:11 | Bb1!:2 . Bb1' .:2 Bb1' . Bb1!:4 .:2 F1!:2 \
         | Eb1!:2 . Eb1!:2 .:11 | F1!:2 . F1' .:2 F1' . F1!:4 .:2 A1!~:2 | Bb1!:2 . Bb1!:2 .:11 | D1!:4 .:12",
    ];
    let bars = |n: usize| moves::seconds(4.0 * n as f64, BPM);
    let growls = growl
        .iter()
        .enumerate()
        .fold(Sound::silence(bars(64)), |s, (i, line)| s.add(&riff::bass(line, BPM, SWING, 1.0), bars(8 * i), 0.0));
    pieces(&mut s, "Growl", growls.cut(0.0, bars(64)))
        .bus(Bass)
        // The sub has the lows.
        .fx(Filter, &[("type", 2.0), ("cutoff", 120.0), ("resonance", 0.0)])
        .mix(1.5, 0.0, 0.0, 0.0)
        .room(-20.0)
        .duck("Whip", -30.0, 5.0, 0.09)
        .pat("B", &["0:128"])
        .pat("C", &["4:128"])
        .pat("D", &["8:128"])
        .auto(chan(strip::VOLUME), &[(0, 3.5)])
        .pat("H", &["12:128"])
        .pat("I", &["16:128"])
        .auto(chan(strip::VOLUME), &[(0, 0.0)])
        .pat("M", &["20:128"]);
    // The bent rave bass sings the hook in the cellar. Later it doubles the lead an octave below.
    palette::bass::hoover(&mut s, "Hoover low")
        // The sub has the lows.
        .set(inst(synth::SUB), 0.0)
        .fx(Filter, &[("type", 2.0), ("cutoff", 150.0), ("resonance", 0.0)])
        .mix(-8.0, 0.0, 0.0, 0.0)
        .plate(-13.0)
        .cave(-16.0)
        .duck("Whip", -30.0, 5.0, 0.09)
        // At the end it flies off, two octaves up, and falls into the drop.
        .pat(
            "A",
            &["G2!:3 G2:3 G3!~:10 | .:2 F3!:3 D3~:3 C3~:2 Bb2~:4 .:2 | .:16 | .:2 A3!:3 F3~:3 D3~:2 C3~:4 .:2 \
             | G2!:3 G2:3 G3!~:10 | .:2 F3!:3 G3~:3 F3~:2 D3~:4 .:2 | G2!:3 G2:3 Bb3!~:10 | G3!:10^24 .:3 G4!:3_24"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 1300.0), (64, 2200.0), (112, 5200.0), (127, 6500.0)])
        .fx_auto(0, "cutoff", &[(0, 150.0), (64, 180.0), (120, 420.0)])
        .pat(
            "H",
            &["G2!:3 G2:3 G3!~:5 D4!~:5 | .:2 F3!:3 D3~:3 C3~:2 Bb2~:4 .:2 \
             | G2!:3 G2:3 Bb3!~:5 D4!~:5 | .:2 A3!:3 F3~:3 D3~:2 C3~:4 .:2 \
             | G2!:3 G2:3 G3!~:5 D4!~:5 | .:2 F3!:3 G3~:3 F3~:2 D3~:4 .:2 \
             | G2!:3 G2:3 Bb3!~:5 D4!~:5 | C4!:3 A3~:3 F3~:2 .:8"],
        )
        // Once more in the open, and the door falls shut.
        .pat(
            "J",
            &["G2!:3 G2:3 G3!~:10 | .:2 F3!:3 D3~:3 C3~:2 Bb2~:4 .:2 | G2!:3 G2:3 Bb3!~:10 | .:2 A3!:3 F3~:3 D3~:2 C3~:4 .:2 \
             | .:16 | .:16 | .:16 | .:16"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 6000.0), (32, 5000.0), (63, 900.0)]);
    // Two saws that grind against each other, for the stabs and for the half time.
    palette::bass::reese(&mut s, "Reese")
        // The sub has the lows here too.
        .set(inst(synth::SUB), 0.0)
        .fx(Filter, &[("type", 2.0), ("cutoff", 110.0), ("resonance", 0.0)])
        .mix(-7.0, 0.0, 0.0, 0.0)
        .duck("Whip", -30.0, 4.0, 0.09)
        .pat("E", &[ROLL])
        .auto(inst(synth::CUTOFF), &[(0, 500.0), (127, 1300.0)])
        .pat("F", &[SKIP])
        .auto(inst(synth::CUTOFF), &[(0, 700.0), (127, 1700.0)])
        .pat("K", &[CRAWL])
        .auto(inst(synth::CUTOFF), &[(0, 400.0), (64, 900.0), (120, 2400.0)])
        .auto(chan(strip::VOLUME), &[(0, -12.0)]);
    // Between the straight kicks.
    let run = |n: &str| spread(n, ". *v60' *! *v80' . *v60' *! *v80' . *v60' *! *v80' . *v60' *! *v80'");
    let leap = |n: &str| spread(n, ". *v60' *! . *v60' *! . *v80' . *v60' *! *v80' . *v60' *! *v80'");
    palette::bass::drive(&mut s, "Drive")
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("A", &[&format!("{} | . F2v60' F2! F2v80' . F2v60' F2! F2v80' .:8", run("G2 G2 Eb2 F2 G2 G2 Eb2"))])
        .auto(inst(synth::CUTOFF), &[(0, 260.0), (127, 800.0)])
        // The last drop: the chords of the stabs, wide open, and it leaves the kick its new places.
        .pat(
            "I",
            &[&format!(
                "{} | {} | {} | . D2v60' D2! . D2v60' D2! . D2v80' .:8",
                leap("Eb2 F2 G2"),
                run("Bb2"),
                leap("Eb2 F2 Bb2")
            )],
        )
        .auto(inst(synth::CUTOFF), &[(0, 400.0), (127, 1100.0)]);

    // The robot. He sings the name once, and later the half of it that matters, twice ---------------------------------

    s.play("Robot, name", title()).bus(Voice).mix(2.5, 0.0, 0.0, 0.0).room(-14.0).cave(-15.0).pat("A", &[".:32 C4:96"]);
    s.play("Robot, again", double_jump()).bus(Voice).mix(3.5, 0.0, 0.0, 0.0).cave(-16.0).pat("A", &[".:119 C4:9"]);

    // Music -----------------------------------------------------------------------------------------------------------

    // Rock-et JUMP, and down again over the chord.
    syn::lead_hoover(&mut s, "Hoover")
        // It dives into every note, for longer than a short one lasts here. It enters where it is on its way up again, so that
        // "rock" and "et" have a pitch.
        .set(inst(sampler::OFFSET), 0.17 / 4.3)
        .through(|x, _| x.highs(1500.0, 4.0))
        .mix(2.0, 0.0, 0.0, 0.0)
        .plate(-12.0)
        .cave(-13.0)
        .duck("Whip", -30.0, 3.0, 0.07)
        .pat(
            "B",
            &["G3!:3 G3:3 G4!~:10 | .:2 F4!:3 D4~:3 C4~:2 Bb3~:4 .:2 | G3!:3 G3:3 Bb4!~:10 | .:2 A4!:3 F4~:3 D4~:2 C4~:4 .:2 \
             | G3!:3 G3:3 G4!~:10 | .:2 F4!:3 G4~:3 F4~:2 D4~:4 .:2 | G3!:3 G3:3 Bb4!~:6 C5~:4 | A4!:3 F4~:3 D4~:2 .:8"],
        )
        .pat(
            "C",
            &["G3!:3 G3:3 G4!~:10 | .:16 | G3!:3 G3:3 Bb4!~:10 | .:16 \
             | G3!:3 G3:3 G4!~:10 | .:2 F4!:3 G4~:3 F4~:2 D4~:4 .:2 | G3!:3 G3:3 Bb4!~:5 D5!~:5 | C5!:8^12 .:8"],
        )
        // The chase has no time for long notes.
        .pat(
            "G",
            &["G3!:3 G3:3 G4!~:6 .:4 | .:8 F4!:3 D4~:3 C4~:2 | G3!:3 G3:3 Bb4!~:6 .:4 | .:8 A4!:3 F4~:3 D4~:2 \
             | G3!:3 G3:3 G4!~:6 .:4 | .:8 F4!:3 G4~:3 A4~:2 | Bb4!:3 Bb4:3 A4~:3 F4~:3 D4~:4 | C4!:3 D4~:3 F4~:2 .:8"],
        )
        // Twice off the ground.
        .pat(
            "H",
            &["G3!:3 G3:3 G4!~:5 D5!~:5 | .:2 C5!:3 Bb4~:3 A4~:2 F4~:4 .:2 \
             | G3!:3 G3:3 Bb4!~:5 D5!~:5 | .:2 C5!:3 A4~:3 F4~:2 G4~:4 .:2 \
             | G3!:3 G3:3 G4!~:5 D5!~:5 | .:2 C5!:3 D5~:3 C5~:2 Bb4~:4 .:2 \
             | G3!:3 G3:3 Bb4!~:5 D5!~:5 | C5!:3 A4~:3 F4~:2 .:8"],
        )
        .auto(chan(strip::VOLUME), &[(0, 3.5)])
        // And back: the answers climb now, and once it jumps the other way.
        .pat(
            "J",
            &["G3!:3 G3:3 G4!~:5 D5!~:5 | .:2 C5!:3 Bb4~:3 C5~:2 D5~:4 .:2 \
             | G3!:3 G3:3 Bb4!~:5 D5!~:5 | .:2 C5!:3 A4~:3 F4~:2 C5~:4 .:2 \
             | D4!:3 D4:3 D5!~:5 G4!~:5 | .:2 F4!:3 G4~:3 A4~:2 Bb4~:4 .:2 \
             | G3!:3 G3:3 Bb4!~:5 D5!~:5 | C5!:3 D5~:3 F4~:2 .:8"],
        )
        .auto(chan(strip::VOLUME), &[(0, 3.5)])
        // A jump in every bar.
        .pat(
            "I",
            &["G3!:3 G3:3 Bb4!~:8 .:2 | A3!:3 A3:3 C5!~:8 .:2 | Bb3!:3 Bb3:3 D5!~:8 .:2 | D5!:3 C5~:3 Bb4~:2 F4~:6 .:2 \
             | G3!:3 G3:3 Bb4!~:8 .:2 | A3!:3 A3:3 C5!~:8 .:2 | Bb3!:3 Bb3:3 D5!~:10 | D5!:8^12 .:8"],
        )
        .auto(chan(strip::VOLUME), &[(0, 3.5)]);
    syn::stab_rave(&mut s, "Stab")
        .mix(-3.0, 0.0, 0.0, 0.0)
        .eq(-4.0, 0.0, 3.0)
        .duck("Whip", -30.0, 3.0, 0.08)
        .pat(
            "A",
            &[".:16 | .:16 | .:16 | .:16 | . . G3!:2 .:12 | .:16 | . . G3!:2 . G3:2 .:9 | G3! . . . G3! . . . .:8"],
        )
        .auto(inst(sampler::CUTOFF), &[(64, 700.0), (120, 5000.0)])
        // Now it answers the hoover, a bar each, with what will be the happy riff.
        .pat(
            "C",
            &[".:16 | . . G3!:2 . G3:2 . D4!:2 . C4:2 . G3!:2 | .:16 | . . D4!:2 . D4:2 . C4!:2 . G3:2 .:3 \
             | .:16 | .:12 G3!:2 G3'v80 . | .:16 | .:16"],
        )
        .auto(chan(strip::VOLUME), &[(0, -2.0)])
        // A blow under each half of the double jump.
        .pat("M", &[".:6 G3!:2 .:3 G3!:2 .:3 | .:16"])
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        // The happy riff, the only thing that leads here. It never touches the one.
        .pat(
            "E",
            &[". . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . D4:2 . C4!:2 .:6 \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . C4:2 . G3!:2 .:6 \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . D4:2 . C4!:2 .:6 \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . C4:2 . G3!:2 .:6"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 3000.0), (127, 9000.0)])
        .pat(
            "F",
            &[". . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 D4' | . . D4!:2 . D4:2 . C4!:2 .:3 G3:2 . \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . D4:2 . D4!:2 .:6 \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . D4:2 . C4!:2 .:6 \
             | . . G3!:2 . G3:2 . D4!:2 . D4 . D4!:2 . | D4!:2 . D4:2 . D4!:2 .:8"],
        )
        .pat("G", &[".:16 | G3!:2 . G3:2 .:11 | .:16 | D4!:2 . C4:2 .:11 | .:16 | G3!:2 . G3:2 .:11 | .:16 | .:16"])
        .auto(chan(strip::VOLUME), &[(0, -6.0)])
        // Hands up: the riff in the open. Then the chords climb in the rhythm of the motif, into nothing.
        .pat(
            "L",
            &[". . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 D4' | . . D4!:2 . D4:2 . C4!:2 .:3 G3:2 . \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 . | . . D4!:2 . D4:2 . D4!:2 .:6 \
             | . . G3!:2 . G3:2 . G3!:2 . D4 . C4!:2 D4' | . . D4!:2 . D4:2 . C4!:2 . D4 . D4!:2 . \
             | G3!:2 . G3!:2 . C4!:2 C4!:2 . D4!:2 . D4!:2 | D4!:2 . D4!:2 . G4!:2 .:8"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 5000.0), (120, 16000.0)])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        // Together with the jumps.
        .pat(
            "I",
            &["G3!:2 . G3:2 . G3!:2 .:8 | D4!:2 . D4:2 . D4!:2 .:8 | G3!:2 . G3:2 . G3!:2 .:8 | . . D4!:2 . C4:2 . G3!:2 .:6 \
             | G3!:2 . G3:2 . G3!:2 .:8 | D4!:2 . D4:2 . D4!:2 .:8 | G3!:2 . G3:2 . G3!:2 .:8 | D4!:2 .:14"],
        )
        .auto(chan(strip::VOLUME), &[(0, -6.0)]);
    // Cold air above the happy riff.
    syn::pad_cold(&mut s, "Strings")
        .mix(-8.0, 0.0, 0.0, 0.0)
        .pat("F", &["G4,Bb4:16 A4,C5:16 G4,Bb4:16 F4,D5:16 | G4,Bb4:16 A4,C5:16 Bb4,D5:16 A4,D5:8 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (127, 5000.0)])
        .pat("L", &["G4,Bb4:16 A4,C5:16 G4,Bb4:16 F4,D5:16 | G4,Bb4:16 A4,C5:16 Bb4,D5:16 A4,D5:8 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 2000.0), (120, 9000.0)])
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        .pat("I", &["G4,Bb4:16 A4,C5:16 Bb4,D5:16 F4,D5:16 | G4,Bb4:16 A4,C5:16 Bb4,D5:16 A4,D5:8 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (127, 6000.0)]);
    // The motif over eight bars: half a bar for each of its sixteenths.
    syn::choir(&mut s, "Choir")
        .mix(-9.0, 0.0, 0.0, 0.0)
        .duck("Robot, again", -34.0, 3.0, 0.25)
        .pat("A", &["G3:24 G3:24 Bb3:16 A3:24 G3:24 Db4n:8 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (110, 7000.0)]);
    // The motif on a pan, far down in the mix.
    metal::melody(&mut s, "Pans", metal::short(metal::pan(43.0), 0.4), 43.0)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .room(-10.0)
        .pat(
            "A",
            &["G2! . . G2 . . Bb2 . A2! . . G2 . . Db3n . | G2! . . G2 . . Bb2 . A2! .:7 \
             | G2! . . G2 . . Bb2 . A2! . . G2 . . Db3n G2v55 | D3! . . Db3n . . Bb2 . A2! .:7 \
             | G2! . . G2 . . Bb2 . A2! . . G2 . . Db3n . | G2! . . G2 . . Bb2 . A2! .:7 \
             | G2! G2v55 . G2 . G2v55 Bb2 . A2! A2v55 . G2 . G2v55 Db3n . | D3! . . Db3n . . Bb2 . .:8"],
        )
        .pat("J", &[".:64 .:16 G2! . . G2 . . Bb2 . A2! . . G2 . . Db3n . .:32"]);

    // Effects ---------------------------------------------------------------------------------------------------------

    // What is heard once lies on one tape per part: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, moves::seconds(*beat, BPM), *by))
    };
    let stop = |beats: f64, s: Sound| s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.012);
    s.play("Siren", stop(14.0, moves::siren(55.0, 14.0, BPM)))
        .bus(Effects)
        .mix(-3.5, 0.0, 0.0, 0.0)
        .pat("A", &[".:64 C4:64"]);
    s.play("Landing", landing())
        .bus(Effects)
        .mix(1.0, 0.0, 0.0, 0.0)
        .cave(-15.0)
        .pat("A", &["C4! .:127"])
        .pat("B", &["C4! .:63 | C4v70 .:63"]);
    // The chainsaw starts up in the hole before the drummer's part, and there it answers the motif every second bar.
    s.play("Saw, start", voice::saw_gate(".... .X-x", BPM, 43.0))
        .bus(Voice)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:120 C4:8"]);
    let saw = tape(&[
        (5.0, 0.0, voice::saw_gate("X-ox X-.x X-x-", BPM, 43.0)),
        (13.0, 0.0, voice::saw_gate("..x- X-ox X---", BPM, 43.0)),
        (21.0, 0.0, voice::saw_gate("X-ox xox- X-X-", BPM, 43.0)),
    ]);
    s.play("Saw", saw).bus(Voice).mix(-5.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    // The hand on the record: it slows it down to half its speed, it scratches on the big snare, and at the very end it spins
    // back to where the song began. Three quick strokes, and that is the one again.
    let groove = one.clone().add(&two, one.seconds(), 0.0);
    let step = moves::seconds(0.25, BPM);
    let brake = hand(&groove, 0.0, half, |t| 1.0 - 0.5 * rise(t, half));
    // Every stroke: the sixteenth, how long, how fast.
    const STROKES: [(f64, f64, f64); 7] = [
        (0.0, 1.0, 2.6),
        (1.0, 1.0, -2.6),
        (2.0, 0.5, 3.0),
        (2.5, 0.5, -3.0),
        (3.0, 1.0, 2.6),
        (4.0, 2.0, -1.6),
        (6.5, 1.5, 2.2),
    ];
    let scratch = hand(&one, 4.0 * step, half, |t| {
        let stroke = STROKES.iter().rev().find(|k| k.0 * step <= t).unwrap_or(&STROKES[0]);
        stroke.2 * (PI * ((t / step - stroke.0) / stroke.1).min(1.0)).sin()
    });
    let rewind = hand(&groove, 1.0, 1.7 * half, |t| if t < 0.05 { 1.0 } else { 0.25 - 7.0 * fall(t - 0.05, 2.6) });
    let pickup = fill("0:S-9 0.5:S-6 1:S-1", 40).cut(0.0, 2.0 * step);
    let loud = |s: Sound| s.fade_out(0.01).peak_to(-1.0);
    let strips = Sound::silence(4.0 * half).add(&loud(brake), 0.0, 0.0).add(&loud(scratch), half, 0.0);
    let strips = strips.add(&loud(rewind), 2.0 * half, 0.0).add(&loud(pickup), 4.0 * half - 2.0 * step, 0.0);
    pieces(&mut s, "Hand", strips.cut(0.0, 4.0 * half))
        .mix(4.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .pat("G", &[".:120 0:8"])
        .pat("I", &[".:120 8:8"])
        .pat("J", &[".:112 16:16"]);
    let deep = tape(&[
        (0.0, 4.5, kicks::boom(ROOT)),
        (0.0, -9.0, moves::fall(8.0, BPM)),
        (9.0, -12.0, voice::saw_die(3.4)),
        (16.0, -12.0, stop(14.0, moves::siren(55.0, 14.0, BPM))),
        (24.0, -6.0, stop(6.0, voice::saw_rev(6.0, BPM, ROOT))),
    ]);
    s.play("Tape, half time", deep).bus(Effects).mix(0.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);

    s.desk.strip(Kick).gain = 0.5;
    let drums = s.desk.strip(Drums);
    (drums.drive, drums.glue, drums.air) = (3.0, 2.0, 1.5);
    let bass = s.desk.strip(Bass);
    (bass.duck, bass.gain) = (10.0, 1.0);
    let synths = s.desk.strip(Synth);
    (synths.low_cut, synths.width) = (110.0, 1.3);
    // The robot brings a sub of its own.
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Effects).glue = 0.0;
    // The tips of the snares are cut, so that the limiter can stay out of it.
    s.desk.sum.clip = 3.5;

    //                            kick   breaks tops     bass    robot music    effects
    //                            |strt  |wild  |open    |grl    |agn  |stb     |lnd
    //                            ||whip ||gnt  ||clp    ||hoo   ||    ||str    ||strt
    //                            |||    |||    |||rol   |||ree  ||    |||chr   |||saw
    //                            |||    |||    ||||fil  ||||drv ||hoo ||||pan  ||||hand
    //                            |||    |||    |||||crs |||||   |||   ||||     |||||half
    s.scene("Run-up", /*      */ "A-A    AA-    A----A   A-A--   A--   A---     A-----");
    s.scene("Drop one", /*    */ "B-B    BB-    A---BA   BB---   --B   ----     -A----");
    s.scene("Drop one, up", /**/ "C-C    CC-    CA---A   BC---   --C   C---     --A---");
    s.scene("Drummer", /*     */ "D-D    DD-    A---DA   DD---   ---   ----     ---A--");
    s.scene("Stabs", /*       */ "E-E    EE-    DAA-EA   E--E-   ---   E---     ------");
    s.scene("Stabs, high", /* */ "F-F    FF-    CBA-FA   F--F-   ---   FF--     ------");
    s.scene("Chase", /*       */ "-AG    GG-    AAA-GA   ----A   --G   G--A     ----G-");
    s.scene("Half time", /*   */ "K-K    --A    ------   K--K-   -A-   --A-     -----A");
    s.scene("Double jump", /* */ "H-H    HH-    DA--HB   HH---   --H   ----     -B----");
    s.scene("Double, up", /*  */ "I-I    II-    CBA--A   MMH--   --J   M---     ----I-");
    s.scene("Hands up", /*    */ "---    LL-    D-LALA   L----   ---   LL--     ------");
    s.scene("Everything", /*  */ "-II    II-    CBA-IB   -I--I   --I   II--     -A----");
    s.scene("Rewind", /*      */ "J-J    JJ-    J----A   J-J--   ---   ---J     ----J-");
    s.song(&[
        (Intro, "Run-up", 8),
        (Drop, "Drop one", 8),
        (Drop, "Drop one, up", 8),
        (Main, "Drummer", 8),
        (Main, "Stabs", 8),
        (Main, "Stabs, high", 8),
        (Drop, "Chase", 8),
        (Breakdown, "Half time", 8),
        (Drop, "Double jump", 8),
        (Drop, "Double, up", 8),
        (Build, "Hands up", 8),
        (Drop, "Everything", 8),
        (Outro, "Rewind", 8),
    ]);
    s
}
