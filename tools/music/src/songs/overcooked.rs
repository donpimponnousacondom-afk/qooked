//! Overcooked: hard techno, 104 bars at 146 BPM, a loop of 2:51. The chainsaw is the lead guitar.
//!
//! The riff: every beat belongs to the kick, and the three sixteenths behind it to the saw. Two short pulls at the trigger, two
//! more, a long one that climbs, and down over the half tone: E E, E E, G, F E. In the bar after it rave stabs answer. Later
//! they get a tune of their own, on the rhythm of the claves, and in the last ride it lies on top of the riff.
//!
//!     bars   1-  8  motor     the riff once in the open, then a lid falls on it; the robot has bar 8 to itself: "overcooked"
//!     bars   9- 24  drop one  the riff and its answer; then the drummer, answers that climb, one bar of the motif together
//!     bars  25- 32  board     the oven door falls shut: the saw is next door, the drummer has toms, a chord far away
//!     bars  33- 48  rave      the tune of the stabs; once more with the ground moving below it, E, C, F, C A G F, and cut off
//!     bars  49- 56  dark      the motor idles alone beside a kitchen timer; a heart; time is up, and the robot says the name
//!     bars  57- 64  cord      it does not start, it does not start, it starts: riff and timer climb from the cellar; a breath
//!     bars  65- 80  drop two  two saws, two long pulls in every bar; then the first riff, the bass at a run, twice the motif
//!     bars  81- 88  word      a full stop, and the saw says the name itself; the drummer brings the floor back
//!     bars  89-104  ride      riff and tune at once; then the saw screams the motif, and revs into bar 1
//!
//! How they are joined: bar 16 turns around without a gap; in 24 and 96 the drummer has half a bar to himself, in 40 he shares
//! it with the bass; 32 ends on one stab; 48 is cut off; 72 and 88 lose a beat; 80 runs into a wall; and before 9, 65 and 1
//! everybody is silent but the robot, or the saw with its bass.
use super::prelude::*;
use palette::{drummer, kicks, metal, moves, riff, synth as syn, voice};

const BPM: f64 = 146.0;
/// Every second sixteenth is a hair late: the short pulls lean on the next kick.
const SWING: f64 = 0.52;
/// E1, the root. Every kick and every blow is tuned to it.
const ROOT: f64 = 28.0;

// The riff, for the bass --------------------------------------------------------------------------------------------------

const CALL: &str = ". . E1' E1! . . E1' E1! . G1!~:3 . F1!' E1!:2";
/// The same, and it hangs on the tritone.
const HANG: &str = ". . E1' E1! . . E1' E1! . Bb1!~:3 . A1!' G1!:2";
/// Only the short pulls, while the stabs answer.
const WAIT: &str = ". . E1' E1! . . E1' E1! . . E1' E1' . . E1' E1!";
const TURN: &str = ". . E1' E1! . . E1' E1! . . G1' G1! . . F1' F1!";
/// Room for a fill.
const HALF: &str = ". . E1' E1! . . E1' E1! .:8";
/// The motif of the soundtrack, 1 1 b3 b2 1 b5: once in a while the whole band plays it.
const MOTIF: &str = "E1!:2 . E1:2 . G1!:2 F1!:2 . E1:2 . Bb1!:2";
/// Two long pulls in a bar, for the second drop.
const TWICE: &str = ". . E1' E1! . G1!~:3 . . E1' E1! . F1!~:3";
const TWICE_HANG: &str = ". . E1' E1! . G1!~:3 . . E1' E1! . Bb1!~:3";
/// Down the stairs, as the stabs go.
const DOWN: &str = ". C2!:3 . B1!:3 . A1!:3 . F1!:3";
/// The riff at a run: no sixteenth without the bass but the kick's.
const RUN_CALL: &str = ". E1' E1' E1! . E1' E1' E1! . G1!~:3 . F1!' E1!:2";
const RUN_HANG: &str = ". E1' E1' E1! . E1' E1' E1! . Bb1!~:3 . A1!' G1!:2";
const RUN: &str = ". E1' E1' E1! . E1' E1' E1! . E1' E1' E1! . F1' E1' E1!";

// The tune of the rave, for the stabs --------------------------------------------------------------------------------------

const HOME: &str = "E3!:2 . E3:2 . G3!:2 .:2 F3!:2 E3:2 .:2";
const AWAY: &str = "E3!:2 . E3:2 . G3!:2 .:2 A3!:2 G3:2 .:2";
const DOWN_TUNE: &str = "C4!:2 . B3:2 . A3!:2 .:2 G3!:2 F3:2 .:2";

// Sounds of this song -----------------------------------------------------------------------------------------------------

/// The kick: clean below 110 Hz, and above that whatever a clipper does to it.
fn hard_kick() -> Sound {
    let low = kicks::club(ROOT).low_pass(110.0).lows(50.0, -2.5).eq(95.0, 0.9, 3.0).peak_to(0.0);
    let top = kicks::hard(ROOT)
        .high_pass(110.0)
        .peak_to(0.0)
        .drive(Shape::Clip, 6.0)
        .eq(330.0, 0.9, -4.0)
        .eq(2600.0, 0.8, 3.0);
    let top = top.map(|t, x| x.map(|v| v * fall((t - 0.04).max(0.0), 0.5))).peak_to(0.0);
    low.add(&top, 0.0, -2.0).cut(0.0, 0.38).fade_out(0.05).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// The same kick from two floors below: nothing is left of it but its weight.
fn heart() -> Sound {
    hard_kick().low_pass(150.0).peak_to(-1.0)
}

/// The snare: the whip of the palette, clipped until it is all body. It stays below the kick and is heard all the same.
fn crack() -> Sound {
    let s = drummer::whip().drive(Shape::Clip, 6.0).eq(230.0, 1.0, 2.0).peak_to(0.0);
    s.drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// What the kick gets on top in the second half of the song: iron.
fn kick_iron() -> Sound {
    let s = kicks::hard(ROOT).add(&kicks::warehouse(ROOT), 0.0, -3.0).high_pass(170.0).peak_to(0.0);
    let s = s.drive(Shape::Fold, 5.0).peak_to(0.0).drive(Shape::Clip, 9.0).low_pass(6500.0).high_pass(170.0);
    s.eq(420.0, 0.8, -3.0).eq(1500.0, 0.8, 2.0).cut(0.0, 0.26).fade_out(0.12).peak_to(-1.0)
}

/// Every crash of the piece: bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(260.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Iron on iron, with a bite of the chainsaw in it.
fn bite() -> Sound {
    let iron =
        sound::take("anvil").speed(0.94).add(&sound::take("brake"), 0.0, -1.0).add(&sound::take("china"), 0.0, -8.0);
    let iron = iron.high_pass(350.0).peak_to(0.0).drive(Shape::Tube, 6.0).peak_to(0.0);
    let s = voice::saw_hit().cut(0.0, 0.3).fade_out(0.1).high_pass(180.0).peak_to(-2.0).add(&iron, 0.0, 0.0);
    s.peak_to(0.0).drive(Shape::Clip, 4.0).eq(2600.0, 0.7, 3.0).cut(0.0, 0.45).fade_out(0.2).peak_to(-1.0)
}

/// One stroke on the cymbal backwards: it ends exactly on the beat.
fn swell(beats: f64) -> Sound {
    let all = moves::seconds(beats, BPM);
    let back = sound::take("crash_a").cut(0.0, all.min(2.6)).reverse();
    let start = (all - back.seconds()).max(0.0);
    let s = Sound::silence(start).add(&back, start, 0.0).high_pass(400.0);
    s.map(|t, x| x.map(|v| v * (t / all).powi(2))).cut(0.0, all).fade_out(0.004).peak_to(-1.0)
}

/// Somebody pulls the cord of the saw. It rips, and the motor coughs for so many seconds and gives up.
fn cord(cough: f64) -> Sound {
    let rip = start(0.12, 0.27).fade_out(0.09).peak_to(0.0);
    let turns = sound::motor(cough, |t| glide(t, 18.0, 4.0, cough)).map(|t, x| x.map(|v| v * fall(t, 2.2 * cough)));
    let s = Sound::silence(0.1).add(&rip, 0.0, 0.0).add(&turns.peak_to(0.0), 0.15, -1.0).peak_to(0.0);
    s.drive(Shape::Tube, 12.0).high_pass(55.0).eq(2600.0, 0.7, 2.0).peak_to(0.0).space(&ROOM, -9.0).space(&CAVE, -8.0)
}

/// The record of a saw being started, from one second to another.
fn start(from: f64, to: f64) -> Sound {
    let s = sound::saw("start");
    Sound(s.frames).speed(s.rate as f64 / 48_000.0).cut(from, to - from).fade_in(0.004)
}

/// A pull at the trigger: when and for how long, in seconds, from which note to which, and how hard.
struct Pull {
    at: f64,
    len: f64,
    from: f64,
    to: f64,
    hard: bool,
}

/// `E2` as a MIDI number, 40.
fn number(name: &str) -> f64 {
    let c: Vec<char> = name.chars().collect();
    let base = [9.0, 11.0, 0.0, 2.0, 4.0, 5.0, 7.0][(c[0] as usize - 'A' as usize).min(6)];
    let octave = c.iter().find_map(|c| c.to_digit(10)).unwrap_or(2) as f64;
    base - if c.contains(&'b') { 1.0 } else { 0.0 } + 12.0 * (octave + 1.0)
}

/// Reads `". . E2' E2! . E2>G2!:3"`: a word is a note and its length in sixteenths, `>` runs up or down on the way, `!` is a
/// hard pull and `'` a short one. Also how long all of it takes.
fn pulls(line: &str) -> (Vec<Pull>, f64) {
    let step = 15.0 / BPM;
    let (mut at, mut all) = (0.0f64, vec![]);
    for word in line.split_whitespace().filter(|w| *w != "|") {
        let (name, len) = word.split_once(':').map_or((word, 1.0), |(n, l)| (n, l.parse().unwrap_or(1.0)));
        if !name.starts_with('.') {
            let (from, to) = name.split_once('>').unwrap_or((name, name));
            let late = if at % 2.0 == 1.0 { 2.0 * SWING - 1.0 } else { 0.0 };
            let gate = if name.contains('\'') { 0.7 } else { 0.9 };
            let hard = name.contains('!');
            all.push(Pull { at: (at + late) * step, len: len * step * gate, from: number(from), to: number(to), hard });
        }
        at += len;
    }
    (all, at * step)
}

/// The chainsaw as a lead guitar. It is a motor and no oscillator: at every pull it runs up from wherever it was, shoots over
/// the note and comes back to it as the chain bites. Between two pulls it falls, and only turns over. The line is written an
/// octave above the bass, and played so many semitones `up`.
fn saw(line: &str, up: f64) -> Sound {
    const SR: f64 = 48_000.0;
    let (all, seconds) = pulls(line);
    // For every frame: the pitch, how far the trigger is pulled, and since when.
    let (mut now, mut pitch, mut gas) = (0, all[0].from - 19.0, 0.0);
    let course: Vec<[f64; 3]> = (0..(seconds * SR) as usize + 2)
        .map(|i| {
            let t = i as f64 / SR;
            while now + 1 < all.len() && t >= all[now + 1].at {
                now += 1;
            }
            let p = &all[now];
            let age = t - p.at;
            let on = (0.0..p.len).contains(&age);
            let force = if p.hard { 1.0 } else { 0.74 };
            let (want, slow) = if on {
                (p.from + (p.to - p.from) * rise(age, 0.8 * p.len) + 3.0 * force * fall(age, 0.1), 0.007)
            } else {
                (p.to - 19.0, 0.07)
            };
            pitch += (want - pitch) / (SR * slow);
            gas += (if on { force } else { 0.0 } - gas) / (SR * if on { 0.003 } else { 0.02 });
            [pitch, gas, age.max(0.0)]
        })
        .collect();
    let at = |t: f64| course[((t * SR) as usize).min(course.len() - 1)];
    let turn = |t: f64| hz(at(t)[0] + up);
    // Motors that run in step are a tone, one by itself is a rattle. The saw waves below them say which note it is.
    let deep = sound::motors(seconds, 4, turn).peak_to(0.0);
    let high = sound::motors(seconds, 2, |t| 2.0 * turn(t)).peak_to(0.0);
    let mut o: Vec<[Osc; 2]> = (0..4).map(|i| [Osc::at(0.37 * i as f64), Osc::at(0.61 * i as f64 + 0.2)]).collect();
    let edge = Sound::stereo(seconds, |t| {
        let f = turn(t);
        let mut y = [0.0; 2];
        for (o, (by, level)) in o.iter_mut().zip([(1.0, 0.8), (2.0, 1.0), (2.009, 0.7), (3.991, 0.4)]) {
            y = [y[0] + level * o[0].saw(f * by), y[1] + level * o[1].saw(f * (2.0 * by.round() - by))];
        }
        y
    });
    let run = deep.add(&high, 0.0, -2.0).add(&edge.peak_to(0.0), 0.0, 0.0).high_pass(90.0).peak_to(0.0);
    let mut filter = [Svf::default(); 2];
    let run = run.drive(Shape::Clip, 12.0).map(|t, x| {
        let [_, gas, age] = at(t);
        let hz = 300.0 + 4800.0 * gas * gas * (0.4 + 0.6 * fall(age, 0.6));
        [0, 1].map(|c| filter[c].run(x[c], hz, 1.6)[0] * (0.05 + 0.95 * gas))
    });
    let run = run.peak_to(0.0).drive(Shape::Tube, 12.0).high_pass(140.0).eq(300.0, 0.8, -2.0).eq(1500.0, 0.7, 3.0);
    // The chain above it, which is heard through gunfire.
    let chain = high.high_pass(5000.0).peak_to(0.0);
    let chain = chain.map(|t, x| x.map(|v| v * at(t)[1] * (0.3 + 0.7 * fall(at(t)[2], 0.25))));
    let s = run.peak_to(0.0).add(&chain, 0.0, -7.0).peak_to(0.0).drive(Shape::Tanh, 3.0);
    s.eq(3400.0, 0.8, -2.0).low_pass(11_000.0).peak_to(-1.0)
}

pub fn song() -> Score {
    let mut s = Score::new("Overcooked", "Hard techno", BPM, "E", Scale::Phrygian, (SWING * 1000.0) as u16);
    let beats = |n: f64| moves::seconds(n, BPM);
    // Four passages of eight bars on one record. A piece of it, as the patterns count them, is one bar.
    let record = |parts: [Sound; 4]| {
        let all = parts.iter().enumerate().fold(Sound::silence(beats(128.0)), |s, (i, x)| {
            s.add(&x.clone().cut(0.0, beats(32.0)), beats(32.0 * i as f64), 0.0)
        });
        all.cut(0.0, beats(128.0))
    };

    // Kicks ---------------------------------------------------------------------------------------------------------------

    // The last half bar belongs to the drummer. Where a section runs on instead, the gap is filled.
    let gap = "X... X... .... ....";
    let usual = "K X... X... X... X... | X... X... X... X... | X... X... X... X... | X... X... X... X..x \
                 | X... X... X... X... | X... X... X... X... | X... X... X... X... | X... X... .... ....";
    let through = usual.replace(gap, "X... X... X..x X.x.");
    // The seventh bar is the motif.
    let motif = "K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... X.x. \
                 | X... X... X... X... | X... X... X... X... | X..X ..X. X..X ..X. | X... X... .... ....";
    // Twice the motif, into the full stop.
    let rush = motif.replace(gap, "X..X ..X. X..X ..X.");
    // The hard one stumbles on purpose.
    let hard = "K X... X... X... X... | X... X... X... X.x. | X... X... X... X... | X... X..x X... X.xx \
                | X... X... X... X... | X... X... X... X.x. | X... X... X..x X... | X... X... .... ....";
    let hard_on = hard.replace(gap, "X... X... X... ....");
    let last = "K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... X.xx \
                | X... X... X... X... | X... X... X... X... | X..X ..X. X..X ..X. | X... X... X... ....";
    s.kit("Kick", &[(K, hard_kick())])
        // It stops where the robot speaks.
        .pat(
            "A",
            &["K X... X... X... X... | X... X... X... X... | X... X... X... X... | X... X... X... X..x \
                     | X... X... X... X... | X... X... X... X... | X... X... X... X.x. | X... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -1.5), (64, -1.0), (112, 0.0)])
        .pat("B", &[usual])
        .pat("C", &[motif])
        .pat(
            "D",
            &["K X... X... X... X... | X... X... X... X... | X... X... X... X... | X... X... X... X.x. \
                     | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... ...."],
        )
        .pat("E", &[hard])
        .pat(
            "F",
            &["K X... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
                     | X... X... X... X... | X... X... X... X... | X... X... X... X..x | X... X... X... ...."],
        )
        .pat("G", &[last])
        .pat("H", &[&through])
        .pat("I", &[&rush])
        .pat("J", &[&hard_on]);
    // The same places once more, from the second drop on.
    s.kit("Kick Iron", &[(K, kick_iron())])
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat("E", &[hard])
        .pat("G", &[last])
        .pat("I", &[&rush])
        .pat("J", &[&hard_on]);
    // What is left of the floor in the breakdown. It waits for every pull at the cord, and it runs again when the motor does.
    s.kit("Kick Heart", &[(K, heart())])
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &["K .... .... .... .... | .... .... .... .... | X..x .... .... .... | X..x .... .... .... \
                     | X..x .... X..x .... | X..x .... X..x .... | X..x .... X..x .... | X..x .... .... ...."],
        )
        .pat(
            "B",
            &["K .... .... X..x .... | X..x .... .... .... | X..x .... X..x .... | .... .... .... .... \
                     | X... X... X... X... | X... X... X... X... | X... X... X... X... | X... .... .... ...."],
        );

    // Drums ---------------------------------------------------------------------------------------------------------------

    let two_four = ". . . . C4! . . . . . . . C4! . . .";
    let half = ". . . . C4! . . . .:8";
    let rest = ".:16";
    let bars = |all: &[&str]| all.join(" | ");
    s.play("Whip", crack())
        .bus(Drums)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        .pat("A", &[&bars(&[rest, rest, rest, rest, two_four, two_four, two_four, rest])])
        .pat("B", &[&bars(&[two_four, two_four, two_four, two_four, two_four, two_four, two_four, half])])
        // Half the pace, for the board.
        .pat("C", &[&bars(&[&[".:12 C4! . . ."; 7].join(" | "), ".:12 . . . ."])])
        .pat("D", &[&bars(&[rest, rest, two_four, two_four, two_four, two_four, two_four, two_four])])
        // Without a gap.
        .pat("E", &[&bars(&[two_four; 8])]);
    s.play("Claps", drummer::claps())
        .bus(Drums)
        .mix(-9.0, 0.0, 0.0, 0.0)
        .plate(-14.0)
        .pat(
            "A",
            &[&bars(&[
                ". . . . C4! .:7 C4! . . .",
                ". . . . C4! .:7 C4! . . C4v60",
                ". . . . C4! .:7 C4! . . .",
                ". . . . C4! . . C4v55 .:4 C4! . C4v70 .",
            ])],
        )
        // From the fifth bar on.
        .pat("B", &[&bars(&[rest, rest, rest, rest, two_four, two_four, two_four, two_four])]);
    // Hats need a push into the tape, or only their first millisecond is loud.
    let hats = |lines: &[String], seed: u64| {
        let lines: Vec<&str> = lines.iter().map(|l| &**l).collect();
        let s = drummer::play(&lines, BPM, SWING, 0.0, seed).high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
        s.high_pass(700.0).peak_to(-1.0)
    };
    // Four bars twice, and the last of the eight ends early.
    let twice = |lane: &str, four: &str, last: &str| {
        let short = four.rsplit_once('|').map_or("", |x| x.0);
        format!("{lane} {four} | {short}| {last}")
    };
    let hat_record = record([
        // The motor alone: between the kicks.
        hats(
            &["H ..x. ..o. ..x. ..o. | ..x. ..o. ..x. ..og | ..x. ..o. ..x. ..o. | ..x. ..o. ..xg ..xg \
               | g.xg ..x. g.xg ..x. | g.xg ..x. g.xg ..xg | g.xg ..x. g.xg .gxg | x... .... .... ...."
                .into()],
            5,
        ),
        // Drop one: the open hat on every second eighth.
        hats(
            &[
                twice(
                    "O",
                    "..x. ..x. ..x. ..X. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..X. | ..x. ..x. ..X. ..x.",
                    "..x. ..x. .... ....",
                ),
                twice(
                    "H",
                    "g... xg.. g... x... | g... x... gg.. x... | g... xg.. g... x... | g... x... g..g xg..",
                    "g... x... .... ....",
                ),
            ],
            6,
        ),
        // Rave: louder, and sixteenths that lean on it.
        hats(
            &[
                twice(
                    "O",
                    "..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..x. | ..X. ..X. ..X. ..X. | ..X. ..x. ..X. ..X.",
                    "..X. ..X. .... ....",
                ),
                twice(
                    "H",
                    "xg.. xg.. xg.. xg.. | xg.. xg.g xg.. xg.o | xg.. xg.. xg.. xg.. | xg.. xg.o xg.g xg..",
                    "xg.. xg.. .... ....",
                ),
            ],
            7,
        ),
        // Drop two and the last ride: a ride on the beats as well.
        hats(
            &[
                twice(
                    "O",
                    "..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..x.",
                    "..X. ..X. .... ....",
                ),
                twice(
                    "H",
                    "o... og.. o... og.. | o... og.. og.. og.g | o... og.. o... og.. | og.. og.. og.g og.o",
                    "o... og.. .... ....",
                ),
                twice(
                    "R",
                    "X... x... X... x... | X... x... X... x.x. | X... x... X... x... | X... x... X.x. x...",
                    "X... x... .... ....",
                ),
            ],
            8,
        ),
    ]);
    s.play("Hats", hat_record)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("A", &["0:128"])
        .pat("B", &["8:128"])
        .pat("C", &["16:128"])
        .pat("D", &["24:128"])
        // From the fifth bar on.
        .pat("E", &[".:64 8:60 .:4"])
        // Drop one, the rave and drop two once more, without the gap in the last bar.
        .pat("F", &["8:112 11:16"])
        .pat("G", &["16:112 19:16"])
        .pat("H", &["24:112 27:16"]);
    // A drummer beside the machine, on a worn record.
    let beside = |lines: &[&str], seed: u64| {
        let s = drummer::worn(drummer::play(lines, BPM, SWING, 0.0, seed), 0.35);
        s.high_pass(120.0).peak_to(-1.0)
    };
    let drummer_record = record([
        // Drop one, second half: ghosts and a restless hat.
        beside(
            &[
                "S ..g. X..g .g.. X.g. | ..g. X..g .g.g X..g | ..g. X..g .g.. X.g. | .gg. X..g .g.. X.oo \
                 | ..g. X..g .g.. X.g. | ..g. X..g .g.g X..g | .... X... .... X... | ..g. X..g .... ....",
                "H x.og x.og x.og x.og | x.og x.og x.og xgog | x.og x.og x.og x.og | x.og xgog x.og x... \
                 | x.og x.og x.og x.og | x.og x.og x.og xgog | x..x ..x. x..x ..x. | x.og x.og .... ....",
                "T .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... ...x .... \
                 | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
            ],
            21,
        ),
        // The board: he plays the toms, and iron on the off-beats.
        beside(
            &[
                "L x..o ..x. ...o ..x. | x..o ..x. .o.. x... | x..o ..x. ...o ..x. | x... x..o ..x. .... \
                 | x..o ..x. ...o ..x. | x..o ..x. .o.. x..o | x..o ..x. x..o ..x. | X..x ..X. x.x. x.X.",
                "T .... .o.. .x.. .... | .... .o.. ...x .... | .... .o.. .x.. ...o | ..x. .... .o.x .x.. \
                 | .... .o.. .x.. .... | .... .o.. ...x .... | .x.. .o.. .x.. .o.. | .o.. .x.. .o.o .x.o",
                "S ..g. ..g. .g.. .... | ..g. ..g. .g.. ...g | ..g. ..g. .g.. .... | ..g. .g.. g... X.gg \
                 | ..g. ..g. .g.. .... | ..g. ..g. .g.. ...g | ..g. ..g. .g.g ..g. | .... .... .... X.X.",
                "B .... ..o. .... ..x. | .... ..o. .... .... | .... ..o. .... ..x. | .... ..o. .... .... \
                 | .... ..o. .... ..x. | .... ..o. .... ..o. | .... ..x. .... ..x. | .... .... .... ....",
                "H ..o. o.g. ..o. o.g. | ..o. o.g. ..o. o.gg | ..o. o.g. ..o. o.g. | ..o. o.g. ..o. .... \
                 | ..o. o.g. ..o. o.g. | ..o. o.g. ..o. o.gg | o.o. o.o. o.o. o.o. | xoxo xoxo xoxo x...",
            ],
            22,
        ),
        // Drop two: hard and simple, with a bell of iron.
        beside(
            &[
                "S .... X..g .g.. X..g | ..g. X..g .g.. X.gg | .... X..g .g.. X..g | ..g. X..g .... X... \
                 | .... X..g .g.. X..g | ..g. X..g .g.g X.gg | .... X..g .g.. X..g | ..g. X..g .... ....",
                "H xoxo xoxo xoxo xoxo | xoxo xoxo xoxo xoxo | xoxo xoxo xoxo xoxo | xoxo xoxo xoxo x... \
                 | xoxo xoxo xoxo xoxo | xoxo xoxo xoxo xoxo | xoxo xoxo xoxo xoxo | xoxo xoxo .... ....",
                "A x... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... .... .... \
                 | x... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... .... ....",
            ],
            23,
        ),
        // After the word: he brings the floor back, alone for two bars.
        beside(
            &[
                "K X..x ..x. ..x. .x.. | X..x ..x. .x.x ..x. | x... x... x... x... | x... x... x... x... \
                 | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
                "S .... X..g .g.. X..g | ..g. X..g .g.g X.oo | .... X..g .g.. X..g | ..g. X..g .g.g X..o \
                 | .... X..g .g.. X..g | ..g. X..g .ggg X.oo | .... .... .... .... | .... .... .... ....",
                "H X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.x. | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo \
                 | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x... | .... .... .... .... | .... .... .... ....",
                "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... .... \
                 | .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... ....",
            ],
            24,
        ),
    ]);
    s.play("Drummer", drummer_record)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:128"])
        .pat("B", &["8:128"])
        .pat("C", &["16:128"])
        .pat("D", &[".:32 24:96"]);
    // Two bars of him by himself, cut into sixteenths. The numbers of a pattern are pieces of the record, thirty-two of them.
    let alone = drummer::play(
        &[
            "K X..x ..x. ..X. .x.. | X..x ..x. .x.. x.x.",
            "S .... X..g .g.. X..g | ..g. X..g .g.g X.gg",
            "H X.og x.og X.og x.og | X.og x.og X.og x.o.",
            "R x... x... x... x... | x... x... x... x...",
            "O .... .... .... ..x. | .... .... .... ....",
        ],
        BPM,
        0.5,
        1.0,
        12,
    );
    let pieces = "0:16 | 16:8 4:4 28:4 | 0:4 4:4 0:2 4:2 12:4 | 16:4 20:4 8:2 28:2 12:4 \
                  | 0:16 | 16:8 4:4 20:4 | 0:3 0:3 0:2 0:3 0:3 4:2";
    s.play("Break", drummer::worn(alone, 0.45).high_pass(130.0).peak_to(-1.0))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(1.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        .pat("A", &[&bars(&[pieces, "0:4 4:4 .:8"])])
        .pat(
            "B",
            &["0:8 4:4 28:4 | 16:4 20:4 24:2 24:2 28:4 | 0:4 4:4 8:4 12:4 | 0:4 20:4 0:1 0:1 4:2 28:4 \
                     | 0:8 4:4 28:4 | 16:4 20:4 24:2 24:2 28:4 | 0:4 4:4 8:4 12:4 | 16:4 20:4 .:8"],
        )
        // Through the last bar on the motif, as everybody.
        .pat("C", &[&bars(&[pieces, "0:3 0:3 0:2 0:3 0:3 4:2"])]);
    // Fills by hand, half a bar each, no two alike.
    let by_hand = |all: &[(f64, char, f64)], seed: u64| {
        let s = drummer::worn(drummer::fill(all, 8.0, BPM, seed), 0.3).high_pass(75.0).peak_to(0.0);
        s.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
    };
    let fills: [&[(f64, char, f64)]; 11] = [
        // 0, bar 16: the band runs on, and he only stumbles after the last snare.
        &[(2.96, 'S', -13.0), (5.03, 'S', -9.0), (6.02, 'T', -3.0), (7.04, 'L', -1.0)],
        // 2, bar 24: three blows and a flam, with air between them.
        &[(0.0, 'F', -1.0), (2.96, 'F', -4.0), (3.05, 'S', -2.0), (5.94, 'S', -7.0), (6.03, 'S', 0.0)],
        // 4, bar 40: a gallop.
        &[(0.0, 'T', -2.0), (2.03, 'T', -7.0), (3.0, 'T', -3.0), (4.0, 'L', -1.0), (6.04, 'L', -6.0), (7.0, 'L', -1.0)],
        // 6, bar 72: the snare runs, the floor tom answers.
        &[
            (0.0, 'S', -2.0),
            (1.02, 'S', -9.0),
            (2.0, 'S', -5.0),
            (3.03, 'S', -3.0),
            (4.0, 'F', 0.0),
            (4.95, 'F', -6.0),
            (5.97, 'F', -1.0),
        ],
        // 8, bar 44: one flam, late.
        &[(4.98, 'S', -11.0), (5.93, 'S', -8.0), (6.02, 'S', -2.0)],
        // 10, bar 82: he looks up after the word.
        &[
            (2.03, 'S', -12.0),
            (3.02, 'S', -6.0),
            (4.0, 'T', -2.0),
            (5.06, 'T', -7.0),
            (6.0, 'L', -1.0),
            (7.0, 'S', -3.0),
        ],
        // 12, bar 96: all toms, from left to right.
        &[
            (0.0, 'T', -1.0),
            (0.98, 'T', -8.0),
            (2.0, 'L', -3.0),
            (3.04, 'T', -5.0),
            (4.0, 'L', 0.0),
            (5.05, 'L', -7.0),
            (6.0, 'F', -2.0),
            (6.98, 'F', 0.0),
        ],
        // 14, bar 104: off the cliff, and the saw picks him up.
        &[(0.0, 'S', -1.0), (1.03, 'S', -10.0), (1.98, 'S', -3.0), (3.0, 'T', -4.0), (4.0, 'F', 0.0)],
        // 16, bar 88: two flams.
        &[
            (1.95, 'S', -8.0),
            (2.03, 'S', -1.0),
            (4.0, 'T', -4.0),
            (5.0, 'L', -3.0),
            (5.93, 'F', -7.0),
            (6.02, 'F', 0.0),
            (7.05, 'S', -11.0),
        ],
        // 18, bar 36: only a nod.
        &[(4.98, 'T', -9.0), (6.02, 'T', -5.0), (7.03, 'L', -3.0)],
        // 20, bar 92: below the last of the stairs.
        &[(2.97, 'S', -10.0), (4.0, 'L', -4.0), (6.03, 'T', -7.0), (7.0, 'F', -1.0)],
    ];
    // They lie on one record that has room for sixteen. A piece of it is a quarter of a bar.
    let fill_record = fills.iter().enumerate().fold(Sound::silence(beats(32.0)), |s, (i, f)| {
        let one = by_hand(f, 31 + i as u64).cut(0.0, beats(2.0)).fade_out(0.03);
        s.add(&one, beats(2.0 * i as f64), 0.0)
    });
    s.play("Fills", fill_record.cut(0.0, beats(32.0)))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(4.5, 0.0, 0.0, 0.0)
        .room(-11.0)
        .cave(-21.0)
        .pat("A", &[".:120 0:8"])
        .pat("B", &[".:120 2:8"])
        .pat("C", &[".:56 18:8 .:56 4:8"])
        .pat("D", &[".:120 6:8"])
        .pat("E", &[".:56 8:8 .:64"])
        .pat("F", &[".:24 10:8 .:88 16:8"])
        .pat("G", &[".:56 20:8 .:56 12:8"])
        .pat("H", &[".:120 14:6 .:2"]);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:127"])
        .pat("B", &["C4! .:63 C4v60 .:63"])
        .pat("C", &["C4! .:63 C4 .:63"])
        .pat("D", &[".:64 C4! .:63"]);

    // Bass ----------------------------------------------------------------------------------------------------------------

    let line = |all: [&str; 8]| riff::bass(&all.join(" | "), BPM, SWING, 1.0);
    let grind = record([
        line([CALL, WAIT, HANG, WAIT, CALL, WAIT, HANG, HALF]),
        line([CALL, WAIT, HANG, TURN, CALL, WAIT, MOTIF, HALF]),
        line([TWICE, TWICE_HANG, TWICE, DOWN, TWICE, TWICE_HANG, TWICE, HALF]),
        line([RUN_CALL, RUN, RUN_HANG, RUN, RUN_CALL, RUN, MOTIF, HALF]),
    ]);
    s.play("Grind", grind)
        .bus(Bass)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(1.2, 0.0, 0.0, 0.0)
        .room(-20.0)
        .duck("Whip", -30.0, 5.0, 0.09)
        // The motor alone: one bar of the riff as it is, then a lid falls on it, and it comes out from below for six bars.
        .pat("A", &["0:112 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 14_000.0), (15, 9000.0), (17, 2200.0), (56, 5000.0), (111, 14_000.0)])
        // The eighth bar turns around on G and F and leaves no gap.
        .pat("B", &["0:112 11:16"])
        .pat("C", &["8:128"])
        .pat("D", &["16:128"])
        // Twice the motif, into the full stop.
        .pat("E", &["24:112 30:16"])
        // Out of the cellar: only the short pulls, then at a run. The last beat is the way into the drop.
        .pat("F", &[".:64 1:16 1:16 25:16 .:12 0:4"])
        .auto(inst(sampler::CUTOFF), &[(0, 250.0), (64, 250.0), (111, 5000.0), (123, 14_000.0)])
        // Behind a door that opens, below the drummer.
        .pat("G", &[".:32 0:32 0:32 0:32"])
        .auto(inst(sampler::CUTOFF), &[(0, 300.0), (32, 300.0), (64, 700.0), (127, 9000.0)])
        .pat("H", &["24:112 .:12 0:4"]);
    // Under the stabs a bass that moves with them. It sounds an octave deeper than it is written.
    palette::bass::drive(&mut s, "Floor")
        .mix(-6.5, 0.0, 0.0, 0.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        .pat(
            "A",
            &[&bars(&[
                ". . E2v70' E2! . . E2v70' E2! . . E2v70' E2! . . E2v70' E2!",
                ". . E2v70' E2! . . E2v70' E2! . . E2v70' E2! . F2! . E2v80'",
                ". . E2v70' E2! . . E2v70' E2! . . E2v70' E2! . . E2v70' E2!",
                ". . E2v70' E2! . . G2v70' G2! . . G2v70' G2! . F2! . E2v80'",
                ". . E2v70' E2! . . E2v70' E2! . . E2v70' E2! . . E2v70' E2!",
                ". . E2v70' E2! . . E2v70' E2! . . E2v70' E2! . F2! . E2v80'",
                ". . G2v70' G2! . . G2v70' G2! . . A2v70' A2! . . A2v70' A2!",
                ". Bb2nv70' Bb2n' Bb2n! . Bb2nv70' Bb2n' Bb2n! . B2v70' B2' B2! .:4",
            ])],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            "..24 ..24 ..24 ..24 | ..24 ..24 ..24 .5.3 | ..24 ..24 ..24 ..24 | ..24 ..35 ..35 .6.3 \
              | ..24 ..24 ..24 ..24 | ..24 ..24 ..24 .5.3 | ..35 ..46 ..46 ..57 | .456 .567 .678 ....",
        )
        .pat(
            "B",
            &[&bars(&[
                ". E2v60' E2! E2v80' . E2v60' E2! E2v80' . E2v60' E2! E2v80' . F2v60' F2! E2v80'",
                ". E2v60' E2! E2v80' . E2v60' E2! E2v80' . A2v60' A2! A2v80' . G2v60' G2! G2v80'",
                ". E2v60' E2! E2v80' . E2v60' E2! E2v80' . E2v60' E2! E2v80' . F2v60' F2! E2v80'",
                ". C3v60' C3! C3v80' . A2v60' A2! A2v80' . G2v60' G2! G2v80' . F2v60' F2! F2v80'",
            ])],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".253 .253 .263 .485 | .253 .253 .374 .374 | .253 .253 .263 .485 | .485 .474 .363 .585",
        )
        // The same tune again, and now the ground moves: E, C, F, and down with the tune to where it began.
        .pat(
            "C",
            &[&bars(&[
                ". E2v60' E2! E2v80' . E2v60' E2! E2v80' . E2v60' E2! E2v80' . E2v60' G2! B2v80'",
                ". C3v60' C3! C3v80' . C3v60' C3! C3v80' . C3v60' C3! C3v80' . C3v60' A2! G2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' A2! B2v80'",
                ". C3v60' C3! C3v80' . A2v60' A2! A2v80' . G2v60' G2! G2v80' . F2v60' F2! F2v80'",
            ])],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".253 .253 .364 .587 | .364 .364 .364 .475 | .364 .364 .364 .587 | .485 .486 .597 .798",
        );

    // The robot. It says the name twice ---------------------------------------------------------------------------------------

    // The first time everything stops for it. It would need the whole bar, so it is said lower and played faster: that leaves
    // a sixteenth of silence before the drop.
    let name = voice::say("overcooked", &[39.0, 46.0, 51.0]).speed(2f64.powf(1.0 / 12.0));
    s.play("Robot, name", name.cut(0.0, beats(3.5)).fade_out(0.012))
        .bus(Voice)
        .mix(4.5, 0.0, 0.0, 0.0)
        .pat("A", &[".:113 C4:15"]);
    s.play("Robot, dark", voice::choir("overcooked", &[40.0, 47.0, 52.0, 55.0, 59.0]))
        .bus(Voice)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:64 C4:64"]);

    // Music ---------------------------------------------------------------------------------------------------------------

    let riff = |bars_of: &[&str]| saw(&bars(bars_of), 0.0);
    // Two saws, an octave apart.
    let pair = |bars_of: &[&str]| riff(bars_of).add(&saw(&bars(bars_of), 12.0), 0.0, -4.0).peak_to(-1.0);
    let saws = record([
        // The riff. Every second bar it leaves the end to the stabs. In the eighth bar lies the way down with the tune of the
        // rave; the sections that play the riff end with other bars.
        riff(&[
            ". . E2' E2! . . E2' E2! . E2>G2!:3 . F2!' E2!:2",
            ". . E2' E2! . . E2' E2! .:8",
            ". . E2' E2! . . E2' E2! . G2>Bb2!:3 . A2!' G2!:2",
            ". . E2' E2! . . E2' E2! .:8",
            ". . E2' E2! . . E2' E2! . E2>G2!:3 . F2!' E2!:2",
            ". . E2' E2! . . E2' E2! .:8",
            ". . E2' E2! . . E2' E2! . Bb2>E3!:3 . D3!' B2!:2",
            "C3!:2 . B2:2 . A2!:2 .:2 G2!:2 F2:2 .:2",
        ]),
        // It gets impatient, and in the seventh bar everybody plays the motif.
        riff(&[
            ". . E2' E2! . . E2' E2! . E2>G2!:3 . F2!' E2!:2",
            ". . E2' E2! . . E2' E3! .:8",
            ". . E2' E2! . . E2' E2! . G2>Bb2!:3 . A2!' G2!:2",
            ". . E2' E2! . . E2' E2! . . G2' G2! . . F2' F2!",
            ". . E2' E2! . . E2' E2! . E2>G2!:3 . F2!' E2!:2",
            ". . E2' E2! . . E2' E3! .:8",
            "E2!:2 . E2:2 . G2!:2 F2!:2 . E2:2 . Bb2!:2",
            ". E3>E2!:6 . .:8",
        ]),
        // Two long pulls in every bar, and down the stairs with the stabs.
        pair(&[
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . G2>F2!:3",
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . G2>Bb2!:3",
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . G2>F2!:3",
            ". G2>C3!:3 . B2!:3 . A2!:3 . G2>F2!:3",
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . G2>F2!:3",
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . G2>Bb2!:3",
            ". . E2' E2! . E2>G2!:3 . . E2' E2! . Bb2>E3!:3",
            ". . E2' E2! . E3>E2!:3 .:8",
        ]),
        // The motif at half its speed, an octave higher: the saw screams. The last time it begins a third above.
        riff(&[
            "E2>E3!:5 . E3!:5 . E3>G3!:4",
            "F3!:5 . E3!:5 . G3>Bb3!:4",
            "B3>E3!:5 . E3!:5 . E3>G3!:4",
            "F3!:5 . E3!:5 . Bb3>E3!:4",
            "E3>G3!:5 . G3!:5 . G3>B3!:4",
            "A3!:5 . G3!:5 . B3>D4!:4",
            "E2!:2 . E2:2 . G2!:2 F2!:2 . E2:2 . Bb2!:2",
            ". . E2' E2! . . E2' E2! .:8",
        ]),
    ]);
    s.play("Saw", saws)
        .bus(Synth)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(-0.5, 0.0, 0.0, 0.0)
        .room(-17.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        .pat("A", &["0:112 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 14_000.0), (15, 9000.0), (17, 1800.0), (56, 4500.0), (111, 14_000.0)])
        .pat("B", &["0:112 11:16"])
        .pat("C", &["8:128"])
        // Below the tune of the stabs: only at the end of a phrase it goes down with them, an octave deeper.
        .pat("D", &[".:48 7:16 .:48 7:8 .:8"])
        // The same, and the riff in between, far enough behind them: here they lead.
        .pat("E", &["0:16 .:32 7:16 0:16 .:32 7:16"])
        .auto(
            chan(strip::VOLUME),
            &[(0, -8.0), (16, -8.0), (47, -3.0), (63, -3.0), (64, -8.0), (80, -8.0), (111, -3.0), (127, -3.0)],
        )
        // The two pulls into the drop.
        .pat("F", &[".:124 0:4"])
        .pat("G", &["16:128"])
        // Twice the motif, into the full stop.
        .pat("H", &["8:112 14:16"])
        // After the word it comes back with the floor, from below.
        .pat("I", &[".:64 0:16 .:16 2:16 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (64, 900.0), (127, 9000.0)])
        // As in drop two, but behind the tune of the stabs.
        .pat("J", &["16:128"])
        .auto(chan(strip::VOLUME), &[(0, -7.5)])
        // The scream, a breath, and the two pulls into the first bar.
        .pat("K", &["24:112 .:12 0:4"]);
    // The tune of the rave. What changes from one time to the next is the fourth bar and the last three.
    let rave = |down: &str, end: [&str; 3]| bars(&[HOME, AWAY, HOME, down, HOME, end[0], end[1], end[2]]);
    syn::stab_rave(&mut s, "Stab")
        .mix(-6.0, 0.0, 0.0, 0.0)
        .eq(-4.0, 0.0, 2.0)
        // The answer to the riff.
        .pat(
            "A",
            &[&bars(&[
                rest,
                ".:8 E3!:2 . E3:2 . G3!:2",
                rest,
                ".:8 F3!:2 . F3:2 . D3!:2",
                rest,
                ".:8 E3!:2 . E3:2 . G3!:2",
                rest,
                rest,
            ])],
        )
        // Impatient: they climb higher every time, and take the turn and the motif with the others.
        .pat(
            "B",
            &[&bars(&[
                rest,
                ".:8 E3!:2 . G3:2 . A3!:2",
                rest,
                ".:10 G3!:2 .:2 F3!:2",
                rest,
                ".:8 E3!:2 . G3:2 . B3!:2",
                "E3!:2 .:4 G3!:2 F3!:2 .:4 Bb3n!:2",
                rest,
            ])],
        )
        // One stroke from the board into the rave.
        .pat("C", &[".:126 F3!:2"])
        .auto(inst(sampler::CUTOFF), &[(0, 4500.0)])
        // The rave.
        .pat("D", &[&rave(DOWN_TUNE, [AWAY, HOME, "C4!:2 . B3:2 . A3!:2 .:8"])])
        .auto(inst(sampler::CUTOFF), &[(0, 2200.0), (60, 7000.0), (112, 18_000.0)])
        // The second time it climbs where it went down, and stands at the top until the floor falls away.
        .pat(
            "E",
            &[&rave(
                DOWN_TUNE,
                [
                    "E3!:2 . E3:2 . G3!:2 .:2 A3!:2 B3:2 .:2",
                    "C4!:2 . C4:2 . D4!:2 .:2 E4!:2 D4:2 .:2",
                    "E4!:2 . D4:2 . E4!:2 .:2 D4!:2 E4:2 .:2",
                ],
            )],
        )
        // Drop two: down the stairs with the saw, and then one chord a bar, on the last blow of the snare.
        .pat(
            "F",
            &[&bars(&[
                rest,
                rest,
                rest,
                ". C4!:3 . B3!:3 . A3!:3 . F3!:3",
                ".:12 G3!:2 .:2",
                ".:12 F3!:2 .:2",
                ".:12 G3!:2 .:2",
                ".:4 E3!:3 .:9",
            ])],
        )
        // The answers to the riff when it comes back: they climb, and find their way home.
        .pat(
            "G",
            &[&bars(&[
                rest,
                ".:8 G3!:2 . A3:2 . B3!:2",
                rest,
                ".:8 C4!:2 . B3:2 . A3!:2",
                rest,
                ".:8 G3!:2 . F3:2 . E3!:2",
                rest,
                rest,
            ])],
        )
        // The third time over the riff of the saws: the stairs together, and up on notes that leave the riff its E.
        .pat(
            "H",
            &[&rave(
                ". C4!:3 . B3!:3 . A3!:3 . F3!:3",
                [AWAY, "B3!:2 . B3:2 . D4!:2 .:2 E4!:2 D4:2 .:2", "E4!:2 . D4:2 . B3!:2 .:8"],
            )],
        );
    syn::stab_techno(&mut s, "Dub")
        .mix(-4.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:6 E3! .:9 | .:16 | .:10 E3 .:5 | .:16 | .:6 E3! .:9 | .:16 | .:3 A3! .:12 | .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (127, 4500.0)]);
    // Cold, and far behind everything.
    syn::pad_cold(&mut s, "Strings")
        .mix(-3.0, 0.0, 0.0, 0.0)
        .duck("Robot, dark", -34.0, 4.0, 0.3)
        // The motif so slow that one note lasts a bar and a half: E E G in the dark, F E Bb while somebody pulls the cord.
        .pat("A", &[".:64 B3,E4:24 B3,E4:24 B3,G4:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 500.0), (64, 500.0), (127, 1600.0)])
        .auto(chan(strip::VOLUME), &[(0, -7.0)])
        .pat("B", &["C4,F4:24 B3,E4:24 Bb3n,D4:16 B3,E4:16 C4,F4:16 D4,G4:12 .:20"])
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0), (64, 1500.0), (110, 7000.0)])
        .auto(chan(strip::VOLUME), &[(0, -10.0), (64, -8.0), (108, -4.0)])
        // Over the ground that moves they climb: B, C, and then B, C, D, E.
        .pat("C", &["E4,B4:16 G4,C5:16 F4,C5:16 G4,C5:8 F4,C5:8 | E4,B4:16 G4,C5:16 A4,D5:16 C5,E5:8 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 1600.0), (64, 3000.0), (127, 6000.0)])
        .auto(chan(strip::VOLUME), &[(0, -8.0), (64, -7.0)])
        // Behind the scream, in fifths.
        .pat(
            "D",
            &["E4,B4:12 G4,D5:4 F4,C5:6 E4,B4:6 F4,Bb4n:4 E4,B4:12 G4,D5:4 F4,C5:6 E4,B4:6 B3,E4:4 \
                     | G4,D5:12 B4,E5:4 A4,E5:6 G4,D5:6 F4,D5:4 .:32"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (95, 6000.0)])
        .auto(chan(strip::VOLUME), &[(0, -5.0)]);
    syn::pad_dark(&mut s, "Pad")
        .mix(-11.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:32 E2,B2,E3:80 G2,D3,G3:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 300.0), (127, 1500.0)])
        .pat("B", &["F2,C3,F3:24 E2,B2,E3:24 Bb2n,F3,Bb3n:16 .:64"])
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0), (63, 700.0)]);
    syn::bed(&mut s, "Drone", syn::drone(ROOT, 4, BPM))
        .mix(-12.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:64 C4:64"])
        .pat("B", &["C4:64 .:64"]);

    // Effects -------------------------------------------------------------------------------------------------------------

    // What is heard once lies on one tape per section: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, beats(*beat), *by))
    };
    // What rises stops dead.
    let up = |n: f64, s: Sound| s.cut(0.0, beats(n)).fade_out(0.012);
    let gate = |steps: &str| voice::saw_gate(steps, BPM, 40.0);
    let far = |x: Sound| x.only_space(&CAVE).peak_to(-1.0);
    s.play("Blast", moves::blast(ROOT, 2).high_pass(75.0))
        .bus(Effects)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:127"]);
    s.play("Bite", bite())
        .bus(Effects)
        .mix(-7.0, 0.0, 0.0, 0.0)
        .cave(-14.0)
        .pat("A", &["C4! .:127"])
        .pat("B", &["C4! .:63 C4 .:63"]);
    // The oven door falls shut. Behind it somebody tries the trigger, and at the end the saw comes through the wall.
    let board = tape(&[
        (0.0, 1.0, metal::oven_door()),
        (5.5, -6.0, far(gate("X-.x"))),
        (13.0, -5.0, far(gate("x.xX--"))),
        (21.5, -4.0, far(gate("X-.x"))),
        (24.0, -3.0, up(7.0, swell(7.0))),
        (28.0, -6.0, up(3.0, voice::saw_rev(3.0, BPM, ROOT))),
    ]);
    s.play("Tape, board", board).bus(Effects).mix(-5.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    // The motor turns over by itself in a dark hall, plays its riff to nobody, and dies. What is bright belongs to the timer.
    let idle = voice::saw_die(18.0).speed(1.373).low_pass(3000.0);
    let idle = idle.clone().add(&idle.only_space(&CAVE), 0.0, -8.0);
    // A kitchen timer, close to the ear: so many ticks and tocks, so many beats apart. It grows from `from`, in dB, to 0.
    let tick = palette::drums::tick();
    let tock = tick.clone().speed(0.9);
    let timer = |n: usize, apart: f64, from: f64| {
        (0..n).fold(Sound::silence(0.1), |s, i| {
            let by = from * (1.0 - i as f64 / n as f64) - if i % 4 == 0 { 0.0 } else { 3.0 };
            s.add(if i % 2 == 0 { &tick } else { &tock }, beats(apart * i as f64), by)
        })
    };
    let ghost = |line: &str| far(saw(line, 0.0)).low_pass(1800.0);
    let dark = tape(&[
        (0.0, 6.0, kicks::boom(ROOT)),
        (0.0, -7.0, moves::horn(ROOT, 6.0, BPM)),
        (1.0, 0.0, idle),
        // It stops one beat before the robot speaks.
        (2.0, -2.0, timer(26, 0.5, 0.0)),
        (8.0, -6.0, ghost(". . E2' E2! . . E2' E2! . E2>G2!:3 . F2!' E2!:2 | .:16")),
        (24.0, -9.0, ghost(". . E2' E2! . . E2' E2! .:8 | .:16")),
    ]);
    s.play("Tape, dark", dark)
        .bus(Effects)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .duck("Robot, dark", -34.0, 5.0, 0.3)
        .pat("A", &["C4:128"]);
    // One pull, another one, the third catches: they fall on the notes of the motif. Then the short pulls of the riff climb out
    // of the cellar, a note higher in every bar, until the trigger stays down. The timer runs again, twice as fast, and stops
    // with them: the last beat is a breath.
    let caught = start(0.33, 1.3).fade_out(0.3).peak_to(0.0).drive(Shape::Tube, 10.0).high_pass(55.0);
    let climb = saw(
        &[
            ". . E2' E2!",
            ". . E2' E2! . . E2' E2! . . E2' E2! . . E2' E2!",
            ". . F2' F2! . . F2' F2! . . F2' F2! . F2' F2' F2!",
            ". G2' G2' G2! . G2' G2' G2! . Bb2' Bb2' Bb2! . B2' B2' D3!",
            ". E2>E3!:11 .:4",
        ]
        .join(" | "),
        0.0,
    );
    let mut lid = [Svf::default(); 2];
    let climb = climb.map(|t, x| {
        let open = glide(t, 600.0, 9000.0, beats(11.0));
        [0, 1].map(|c| lid[c].run(x[c], open, 0.8)[0])
    });
    let pulled = tape(&[
        (0.0, 7.0, cord(0.3)),
        (6.0, 8.0, cord(0.75)),
        (12.0, -2.0, caught.space(&ROOM, -9.0).space(&CAVE, -10.0)),
        (15.0, 3.0, climb),
        (16.0, 6.0, timer(60, 0.25, -16.0)),
        (24.0, 3.0, up(7.0, voice::saw_rev(7.0, BPM, ROOT))),
    ]);
    s.play("Tape, cord", pulled).bus(Effects).mix(-5.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    // Everything stops, and the saw says it.
    let word = tape(&[
        (0.0, -2.0, voice::saw_hit()),
        (0.5, 0.0, voice::saw_talk("overcooked", 40.0)),
        (24.0, -4.0, up(7.5, swell(7.5))),
    ]);
    s.play("Tape, word", word).bus(Voice).mix(5.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    // Two bars of throttle into the first bar.
    let again = tape(&[(0.0, 0.0, up(7.0, voice::saw_rev(7.0, BPM, ROOT))), (0.0, -5.0, up(7.0, swell(7.0)))]);
    s.play("Tape, again", again).bus(Effects).mix(-7.0, 0.0, 0.0, 0.0).pat("A", &[".:96 C4:32"]);

    s.desk.strip(Kick).gain = 0.0;
    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Drums).air = 1.5;
    s.desk.strip(Bass).duck = 11.0;
    s.desk.strip(Bass).gain = 4.5;
    s.desk.strip(Synth).duck = 6.0;
    s.desk.strip(Synth).low_cut = 60.0;
    s.desk.strip(Synth).width = 1.5;
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.lows = -1.0;
    s.desk.sum.clip = 4.0;
    //                           kicks drums     bass  robot music    effects
    //                           kck   whp       grd   nam   saw      bls
    //                           |irn  |clp      |flo  |drk  |stb     |bit
    //                           ||hrt ||hat     ||    ||    ||dub    ||board
    //                           |||   |||drm    ||    ||    |||str   |||dark
    //                           |||   ||||brk   ||    ||    ||||pad  ||||cord
    //                           |||   |||||fil  ||    ||    |||||drn |||||word
    //                           |||   ||||||crs ||    ||    ||||||   ||||||again
    s.scene("Motor", /*      */ "A--   A-A---B   A-    A-    A-----   AA-----");
    s.scene("Drop one", /*   */ "H--   EBF--AB   B-    --    BA----   AA-----");
    s.scene("Impatient", /*  */ "C--   BABA-BB   C-    --    CB----   -------");
    s.scene("Board", /*      */ "D--   C--B---   -A    --    -CA---   --A----");
    s.scene("Rave", /*       */ "B--   BAC--CA   -B    --    DD----   -------");
    s.scene("Rave, riff", /* */ "H--   EAG--EB   -C    --    EE-C--   -A-----");
    s.scene("Dark", /*       */ "--A   -------   --    -A    ---AAA   ---A---");
    s.scene("Cord", /*       */ "--B   -------   F-    --    F--BBB   ----A--");
    s.scene("Drop two", /*   */ "JJ-   BADC-DB   D-    --    GF----   AB-----");
    s.scene("Run", /*        */ "II-   EAH-C-C   E-    --    HG----   -B-----");
    s.scene("Word", /*       */ "F--   D-ED-FD   G-    --    I-----   -----A-");
    s.scene("Both", /*       */ "EE-   BAD-BGB   D-    --    JH----   AB-----");
    s.scene("Scream", /*     */ "GG-   BAD-AHC   H-    --    K--D--   -B----A");
    s.song(&[
        (Intro, "Motor", 8),
        (Drop, "Drop one", 8),
        (Drop, "Impatient", 8),
        (Main, "Board", 8),
        (Main, "Rave", 8),
        (Main, "Rave, riff", 8),
        (Breakdown, "Dark", 8),
        (Build, "Cord", 8),
        (Drop, "Drop two", 8),
        (Drop, "Run", 8),
        (Breakdown, "Word", 8),
        (Drop, "Both", 8),
        (Drop, "Scream", 8),
    ]);
    s
}
