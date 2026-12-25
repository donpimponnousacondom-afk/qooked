//! ULTRAQOOKED, the theme: the tune of the trailer as a song, 112 bars at 150 BPM, a loop of three minutes.
//!
//! It has two tunes. The hook is the motif of the whole soundtrack, 1 1 b3 b2 1 b5 in 3+3+2+3+3+2 sixteenths. It hangs on the
//! tritone, and the bar after it falls home from the fifth. The answer takes three notes of it, 1 b3 b2, at half the speed,
//! 6+6+4, and climbs with them over chords that the hook does not know: Db, Eb minor, F minor, Gb. From bar 89 on both are
//! played at once: the bass takes the hook up below the answer, one step for every chord, and both come down in the same blows.
//!
//!     bars   1-  8  card       the hook in stop time, a drummer answers; the beat behind a door; the robot says the name
//!     bars   9- 24  hook       broken machine beat, the drummer beside it, bass and lead; it climbs a third and comes back
//!     bars  25- 40  answer     the kick goes straight, the chords move; the lead sings it, then the hoover, in two voices
//!     bars  41- 48  blows      the hook in half notes, iron on every one and three, the motor runs on the spot
//!     bars  49- 64  cellar     bass and drummer alone: they take turns, run together, and end in one voice
//!     bars  65- 80  choir      no floor: the answer twice as slow, and a deep drum with the rhythm of the hook at three speeds,
//!                              each twice as fast as the one before; the last bar is empty but for two words of the robot
//!     bars  81-104  last drop  the hard kick at last: the hook on the hoover; the hook below the answer, and a full stop; then
//!                              everybody on the hook
//!     bars 105-112  way back   the beat of the beginning, the hook in the bass, and pans on the two notes of it that bite; the
//!                              motor runs up, and the first bar is the next drop
use super::prelude::*;
use crate::desk::Bus;
use palette::{bass, drummer, kicks, metal, moves, riff, synth as syn, voice};

const BPM: f64 = 150.0;
const BARS: f64 = 112.0;
/// Every section has eight bars and a letter, and so have the patterns that were written for it.
const SECTIONS: &str = "ABCDEFGHIJKLMN";
/// Every second sixteenth is a little late.
const SWING: f64 = 0.55;
/// F1, the root. Every kick and every blow is tuned to it.
const ROOT: f64 = 29.0;

/// The hook, for the bass: the call, and the way home.
const CALL: &str = "F1!:2 . F1:2 . Ab1!:2 Gb1!:2 . F1:2 . B1!:2";
const HOME: &str = "C2!:2 . B1:2 . Ab1!:2 Gb1!:2 . F1!:2 . .:2";

// Sounds that only the theme and its trailer have ------------------------------------------------------------------------

/// The kick of the old machine, shorter than its maker wanted.
fn machine_kick() -> Sound {
    let s = kicks::electro(ROOT).cut(0.0, 0.36).fade_out(0.12);
    s.lows(50.0, -2.0).eq(100.0, 0.9, 2.5).highs(2500.0, 4.0).peak_to(-1.0)
}

/// The straight kick: clean below 110 Hz, and above that whatever a clipper does to it.
fn hard_kick() -> Sound {
    let low = kicks::club(ROOT).low_pass(110.0).lows(50.0, -2.0).eq(95.0, 0.9, 2.5).peak_to(0.0);
    let top = kicks::hard(ROOT)
        .high_pass(110.0)
        .peak_to(0.0)
        .drive(Shape::Clip, 6.0)
        .eq(330.0, 0.9, -4.0)
        .eq(2600.0, 0.8, 3.0);
    let top = top.map(|t, x| x.map(|v| v * fall((t - 0.04).max(0.0), 0.5))).peak_to(0.0);
    low.add(&top, 0.0, -2.0).cut(0.0, 0.37).fade_out(0.05).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// A big drum far below, without any click. It must not beat twice like a heart: in a game that means that somebody is dying.
fn deep_drum() -> Sound {
    kicks::warehouse(ROOT).low_pass(190.0).peak_to(-1.0)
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

/// What rises stops dead after so many beats, so that there is a hole before the drop.
fn up(beats: f64, s: Sound) -> Sound {
    s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.012)
}

/// The cave behind the choir, the strings and the pad. It is printed on them and not sent to the desk, because it has to be shut in
/// time: bar 80 belongs to the robot alone.
fn hall(x: Sound, step: f64) -> Sound {
    let (shut, open) = (79.0 * 16.0 * step, 80.0 * 16.0 * step);
    x.space(&CAVE, -4.0).map(|t, x| x.map(|v| if t < open { v * (1.0 - rise(t - shut, 0.03)) } else { v }))
}

/// All lines of an instrument on one record, one behind the other. A track can play it from any bar on.
struct Record(Sound);

impl Record {
    fn new(lines: Vec<Sound>) -> Self {
        let bar = moves::seconds(4.0, BPM);
        let mut at = 0.0;
        let all = lines.iter().fold(Sound::silence(0.0), |s, x| {
            let from = at;
            at += (x.seconds() / bar).round() * bar;
            s.add(x, from, 0.0)
        });
        Self(all.cut(0.0, at))
    }
    /// So many bars of it, from the bar `from` on, the first one is 0. For a sampler, whose places are 32nds of the sound.
    fn play(&self, from: u32, bars: f64) -> String {
        let all = self.0.seconds() / moves::seconds(4.0, BPM);
        format!("{}:{}", 32.0 * from as f64 / all, 16.0 * bars)
    }
    /// The track that plays it: one note at a time, each for as long as it is written.
    fn track<'a>(&self, s: &'a mut Score, name: &str, bus: Bus) -> Part<'a> {
        s.play(name, self.0.clone()).bus(bus).set(inst(sampler::MODE), 1.0).set(inst(sampler::POLY), 0.0)
    }
    /// Plays all of it, if it is as long as the song: every section its own eight bars.
    fn whole(&self, mut track: Part) {
        for (i, name) in SECTIONS.chars().enumerate() {
            track = track.pat(&name.to_string(), &[&self.play(8 * i as u32, 8.0)]);
        }
    }
}

/// A tape as long as the song: the bar, the beat in it, the level, the sound.
fn tape(events: Vec<(f64, f64, f64, Sound)>) -> Record {
    let at = |bar: f64, beat: f64| moves::seconds(4.0 * (bar - 1.0) + beat, BPM);
    let long = Sound::silence(at(BARS + 1.0, 0.0));
    Record(events.into_iter().fold(long, |s, (bar, beat, by, x)| {
        let x = x.cut(0.0, at(BARS + 1.0, 0.0) - at(bar, beat));
        s.add(&x, at(bar, beat), by)
    }))
}

/// A fill on one line: the drum, its place in the bar in sixteenths, and by how many dB it is softer than a blow.
fn strokes(line: &str) -> Vec<(f64, char, f64)> {
    let one = |w: &str| {
        let (place, soft) = w[1..].split_once('-').unwrap_or((&w[1..], "0"));
        (place.parse().unwrap(), w.as_bytes()[0] as char, -soft.parse::<f64>().unwrap())
    };
    line.split_whitespace().map(one).collect()
}

pub fn song() -> Score {
    let mut s = Score::new("ULTRAQOOKED", "Electro", BPM, "F", Scale::Phrygian, (SWING * 1000.0) as u16);
    let bars = |all: &[&str]| all.join(" | ");

    // Kicks -----------------------------------------------------------------------------------------------------------

    // The breakdown has one rhythm at three speeds, and it is the one of the hook: three, three and two beats with the choir,
    // then eighths, then sixteenths.
    s.kit("Kick Deep", &[(K, deep_drum())])
        .mix(-8.0, 0.0, 0.0, 0.0)
        .pat(
            "I",
            &["K .... .... .... .... | .... .... .... .... | X... .... .... x... | .... .... x... .... \
               | X... .... .... x... | .... .... x... .... | X... .... .... x... | .... .... x... ...."],
        )
        .pat(
            "J",
            &["K X... ..x. .... x... | X... ..x. .... x... | X... ..x. .... x... | X... ..x. .... x.x. \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | .... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -8.0), (111, -5.0)]);
    // The lane S is the same kick without its lows, for the beat behind the door: the first drop brings the floor.
    s.kit("Kick Machine", &[(K, machine_kick()), (S, machine_kick().high_pass(200.0).peak_to(-7.0))])
        // Stop time: the kick and the snare play the rhythm of the hook, and leave room for the drummer.
        .pat(
            "A",
            &[
                "K X..x .... X..x .... | .... .... .... .... | X..x .... X..x .... | X..x .... X... .... \
                 | .... .... .... .... | .... .... .... .... | .... .... .... .... | X... .... .... ....",
                "S .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
                 | X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. ..x. | .... .... .... ....",
            ],
        )
        .pat(
            "B",
            &["K X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. .... | X..x ..x. .x.. .xx. \
               | X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. .... | X..x ..x. X... ...."],
        )
        .pat(
            "C",
            &["K X..x ..x. ..x. ..x. | X..x ..x. .x.. ..x. | X..x ..x. ..x. ..x. | X..x ..x. .... ..x. \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. .... ...."],
        )
        // Straight, for the answer.
        .pat(
            "D",
            &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... X.x. \
               | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -2.0)])
        .pat(
            "E",
            &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. X... \
               | X... X... X... X..x | X... X... X... X..x | X... X... X... X... | X... X..x X.X. ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -2.0)])
        .pat(
            "F",
            &["K X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x .... \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... ...."],
        )
        // In the cellar it is the weight below the foot of the drummer.
        .pat(
            "G",
            &["K X..x .... X..x .... | X.x. ..x. .x.. x... | X..x ..x. ..x. .... | X... ..x. .x.. .... \
               | X..x ..x. ..x. .... | X..x ..x. .x.. ..x. | X..x ..x. ..x. .... | X..x ..x. .x.x ...."],
        )
        .pat(
            "H",
            &["K X.x. ..x. X.x. ..x. | X..x ..x. X..x ..x. | X.x. ..x. X.x. ..x. | X..x .... X..x .... \
               | X..x ..x. ...x .... | X..x ..x. .x.. .... | X..x .... X..x .... | X..x .... .... ...."],
        )
        .pat(
            "N",
            &["K X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. .... | X..x ..x. .x.. .... \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... ...."],
        );
    // It waits for the last drop. There it goes straight, stops dead at the end of the second eight, breaks into the rhythm of
    // the hook for four bars, and goes straight again.
    s.kit("Kick Hard", &[(K, hard_kick())])
        .pat(
            "K",
            &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. X.x. \
               | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. ...."],
        )
        .pat(
            "L",
            &["K X... X... X... X..x | X... X... X..x X... | X... X... X... X..x | X... X... X.x. X.x. \
               | X... X... X... X..x | X... X..x X... X..x | X... X... X... X... | X... ..X. .... X..."],
        )
        .pat(
            "M",
            &["K X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... .... \
               | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... X..."],
        );

    // Drums -----------------------------------------------------------------------------------------------------------

    let two_four = ". . . . C4! . . . . . . . C4! . . .";
    // The last half bar of eight belongs to the fill.
    let eight = bars(&[&[two_four; 7][..], &[". . . . C4! . . . .:8"]].concat());
    // For the last drop, where it shares its place with six pairs of hands and the drummer.
    let shared = &*two_four.replace('!', "v120");
    // Bar 96: two blows with the tune, and then nothing.
    let full_stop = |hit: &str| {
        let bar = two_four.replace("C4!", hit);
        bars(&[&[&*bar; 7][..], &[&format!(".:6 {hit}:6 {hit}:4")]].concat())
    };
    // Its first moment is by far the highest peak of the song. A clipper takes that off, and it is as loud as before.
    s.play("Whip", drummer::whip().drive(Shape::Clip, 3.5))
        .bus(Drums)
        .mix(-9.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        // It has the two notes of the hook that bite.
        .pat(
            "A",
            &[&bars(&[
                ".:6 C4!:8 C4!:2",
                ".:16",
                ".:6 C4!:8 C4!:2",
                ".:6 C4!:5 C4!:5",
                two_four,
                two_four,
                two_four,
                ".:16",
            ])],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 20_000.0), (63, 20_000.0), (64, 450.0), (96, 1500.0), (111, 6000.0)])
        .pat("B", &[&eight])
        // The answer has no drummer who strikes with it.
        .pat("D", &[&eight])
        .auto(chan(strip::VOLUME), &[(0, -8.0)])
        .pat("F", &[two_four])
        // The drummer's own snares do the talking there, this only gives them weight.
        .pat(
            "G",
            &[&bars(&[
                ".:6 C4v80:8 C4v80:2",
                ".:4 C4v70:8 C4v70:4",
                ".:4 C4v80:8 C4v80:4",
                ".:16",
                ".:4 C4v80:8 C4v80:4",
                ".:4 C4v80:8 C4v80:4",
                ".:4 C4v80:8 C4v80:4",
                ".:4 C4v80:8 C4v80:4",
            ])],
        )
        .pat(
            "H",
            &[&bars(&[
                ".:4 C4v85:8 C4v85:4",
                ".:4 C4v85:8 C4v85:4",
                ".:4 C4v85:8 C4v85:4",
                ".:6 C4v90:8 C4v90:2",
                ".:4 C4v85:12",
                ".:4 C4v85:12",
                ".:6 C4!:8 C4!:2",
                ".:6 C4!:10",
            ])],
        )
        .pat("K", &[shared])
        .pat("L", &[&full_stop("C4v120")])
        .pat("M", &[&bars(&[&[two_four; 4][..], &[shared; 4][..]].concat())]);
    // Six pairs of hands on top of it, for the answer and for the last drop.
    let claps = s.play("Claps", drummer::claps()).bus(Drums).mix(-5.5, 0.0, 0.0, 0.0).plate(-14.0);
    claps.pat("D", &[&eight]).pat("L", &[&full_stop("C4!")]).pat(
        "M",
        &[&bars(&[
            two_four,
            ". . . . C4! . . . . . . . C4! . . C4v80",
            two_four,
            ". . . . C4! . . C4v80 . . . . C4! . C4v80 .",
            two_four,
            ". . . . C4! . . . . . . . C4! . . C4v80",
            "C4!:4 C4!:4 C4!:4 C4!:4",
            "C4!:4 C4!:4 C4!:8",
        ])],
    );
    // Hats need a push into the tape, or only their first millisecond is loud.
    let hats = |lines: &[&str], seed: u64| {
        let s = drummer::play(lines, BPM, SWING, 0.0, seed).high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
        s.high_pass(700.0).peak_to(-1.0)
    };
    // Bars 0 to 3: shut, for the beat behind the door. The roll comes with them and is over when the robot speaks.
    let low = hats(&["H x.og x.og x.og x.og | x.og xgog x.og xgog | X.xg o.xg X.xg ogxg | ogxg o... .... ...."], 5);
    let low = low.high_pass(3000.0).add(&drummer::roll(4, BPM), moves::seconds(8.0, BPM), -5.0);
    let hats = Record::new(vec![
        low,
        // 4 to 7: the open one between the beats lifts the second half of a drop.
        hats(
            &[
                "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ....",
                "H x..g x..g x..g x..g | x..g x..g x..g x.og | x..g x..g x..g x..g | x..g x..g x... ....",
            ],
            6,
        ),
        // 8 to 15: over the straight kick, first the hat, then the ride as well.
        hats(
            &[
                "O ..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..x. | ..X. ..X. ..X. ..X. | ..X. ..X. ..x. ..X. \
                 | ..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..x. | ..X. ..X. ..X. ..X. | ..X. ..X. .... ....",
                "H x..g o..g x..g o..g | x..g o..g x..g o.og | x..g o..g x..g o..g | x..g o..g xgog o..g \
                 | x..g o..g x..g o..g | x..g o..g x..g o.og | x..g o..g x..g o..g | x..g o..g x... ....",
                "R .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
                 | X... x... X... x... | X... x... X... x... | X... x... X... x... | X... x... .... ....",
            ],
            7,
        ),
        // 16 to 23: for the last drop, all sixteenths, and the ride opens in the second half.
        hats(
            &[
                "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..xo | ..X. ..x. ..X. ..x. | ..X. ..x. ..Xo .... \
                 | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. x.x. | ..X. ..x. ..X. ..x. | ..X. ..x. .... ....",
                "H xg.o xg.g xg.o xg.g | xg.o xg.g xo.g xg.. | xg.o xg.g xg.o xg.g | xg.o xg.g xg.. x.og \
                 | xg.o xg.g xg.o xg.g | xg.o xg.g xg.o .g.g | xg.o xg.g xg.o xg.g | xg.o xg.g x... ....",
                "R x... x... x... x... | x... x... x... x... | x... x... x... x... | x... x... x... x... \
                 | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. .... ....",
            ],
            8,
        ),
    ]);
    hats.track(&mut s, "Hats", Drums)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("A", &[&format!(".:64 {}", hats.play(0, 4.0))])
        .pat("B", &[&format!(".:64 {}", hats.play(4, 4.0))])
        .pat("C", &[&format!("{} {} .:16", hats.play(4, 3.0), hats.play(4, 4.0))])
        .pat("D", &[&hats.play(8, 8.0)])
        .pat("K", &[&hats.play(16, 8.0)])
        .pat("L", &[&format!("{} {} .:16", hats.play(20, 4.0), hats.play(16, 3.0))])
        .pat("N", &[&format!("{} {} .:16", hats.play(4, 4.0), hats.play(4, 3.0))]);
    // A kitchen timer. When the floor is gone, it goes on ticking the rhythm of the hook.
    s.kit("Timer", &[(H, palette::drums::tick()), (H, palette::drums::tick().speed(0.94))])
        .bus(Effects)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .pat(
            "I",
            &["H .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
               | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..xo"],
        )
        .auto(chan(strip::VOLUME), &[(0, -10.0), (127, -6.0)])
        .pat(
            "J",
            &["H X..x ..x. X..x ..x. | X..x ..x. X..x ..xo | X..x ..x. X..x ..x. | X..x ..x. X.ox .oxo \
               | X.gx .gx. X.gx .gx. | X.gx .gxg X.gx .gxo | Xoox ooxo Xoox ooxo | .... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -6.0), (111, -1.0)]);
    // A drummer beside the machine, on a worn record.
    let beside = vec![
        // 0 to 3: with the machine, a little behind it.
        drummer::play(
            &[
                "K o..o ..o. ..o. .... | o..o ..o. ..o. ..o. | o..o ..o. ..o. .... | o..o ..o. .o.. .oo.",
                "S .... X..g .g.. X..g | ..g. X..g .g.g X.g. | .... X..g .g.. X..g | ..g. X..g .... X...",
                "H X.og x.og X.og x.og | X.og x.og X.og x.g. | X.og x.og X.og x.og | X.og x.og X.og x...",
                "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... ..x.",
            ],
            BPM,
            SWING,
            0.0,
            9,
        ),
        // 4 to 7: his left hand gets busy.
        drummer::play(
            &[
                "K o..o ..o. ..o. ..o. | o..o ..o. .o.. ..o. | o..o ..o. ..o. ..o. | o..o ..o. .... ..o.",
                "S .g.. X.gg .g.. X..g | ..gg X..g .ggg X..o | .g.. X.gg .g.. X.g. | ..g. X..g o.go X..g",
                "H X.xg x.og X.xg x.og | X.xg x.og X.xg x... | X.xg x.og X.xg x.og | X.xg x.og X.x. x.og",
                "O .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... .... ....",
            ],
            BPM,
            SWING,
            0.0,
            12,
        ),
        // 8 to 15: on the ride, for the blows and for the hook in the last drop.
        drummer::play(
            &[
                "K x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x .... \
                 | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x... ....",
                "S .... X..g .g.g X..o | ..g. X..g .g.g X.g. | .... X..g .g.g X..o | ..g. X..g .... X... \
                 | .g.. X..g .g.g X.oo | ..g. X..g .g.g X.g. | .g.. X..g .g.g X..o | ..g. X..g .... ....",
                "H X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x... \
                 | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo .... ....",
                "R X... x... x... x... | X... x... x... x... | X... x... x... x... | X... x... x... x... \
                 | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. X.x. x.x. | X.x. x.x. .... ....",
            ],
            BPM,
            SWING,
            0.0,
            13,
        ),
    ];
    let beside = Record(drummer::worn(Record::new(beside).0, 0.35).high_pass(130.0).peak_to(-1.0));
    beside
        .track(&mut s, "Drummer", Drums)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("B", &[&format!("{} {} .:8", beside.play(0, 4.0), beside.play(0, 3.5))])
        .pat("C", &[&format!("{} {} .:8", beside.play(4, 4.0), beside.play(4, 3.5))])
        .pat("F", &[&beside.play(8, 8.0)])
        .pat("M", &[&format!("{} .:64", beside.play(8, 4.0))])
        .auto(chan(strip::VOLUME), &[(0, 1.0)])
        .pat("N", &[&format!("{} .:64", beside.play(0, 4.0))]);
    // In the cellar he is alone with the bass, close and dry. Sixteen bars, and he never plays the same one twice.
    let cellar = drummer::play(
        &[
            "K X..x .... X..x .... | X.x. ..x. .x.. x... | X..x ..x. ..x. .... | X... ..x. .x.. .... \
             | X..x ..x. ..x. .... | X..x ..x. .x.. ..x. | X..x ..x. ..x. .... | X..x ..x. .x.x .... \
             | X.x. ..x. X.x. ..x. | X..x ..x. X..x ..x. | X.x. ..x. X.x. ..x. | X..x .... X..x .... \
             | X..x ..x. ...x .... | X..x ..x. .x.. .... | X..x .... X..x .... | X..x .... .... ....",
            "S ..g. ..X. .g.. ..X. | .g.. X.gg g.o. X.gx | .... X..g .g.. X..g | .gX. .gX. ..g. X... \
             | .... X.gg .g.. X..g | ..g. X..g .g.g X.g. | .g.. X..g .g.. X..g | ..g. X..g .g.. X.xx \
             | .... X..g ..g. X..g | ..gg X..g .g.g X.g. | .g.. X..g ..g. X.go | .... ..X. .... ..X. \
             | .... X... X.gx .gxX | .... X... .g.g X... | .... ..X. .... ..X. | .... ..X. .... ....",
            "H x.o. x.o. x.o. x.o. | x.x. o.x. x.o. x... | X.og x.og X.og x.og | x.o. x.o. x... .... \
             | X.og x.og X.og x.og | X.og x.og X.og x.g. | X.og x.og X.og x.og | X.og x.og X.og x... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | x... .... x... .... \
             | X.og x.o. o.o. o... | X.og x.o. .... .... | x... .... x... .... | x... .... .... ....",
            "O .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... ..X. .... ..X. \
             | .... .... .... .... | .... .... .... .... | .... ..X. .... ..X. | .... ..X. .... ....",
            "R .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X.x. X.xo X.x. X.xo | X.x. X.xo X.x. X... | X.x. X.xo X.x. X.xo | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
            "T .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... X..x ..x. \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... X.x. ..x. | .... .... .... .... | .... .... .... ....",
            "L .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ...X \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... ...X ...X | .... .... .... .... | .... .... .... ....",
        ],
        BPM,
        SWING,
        0.0,
        21,
    );
    let cellar = Record::new(vec![drummer::worn(cellar, 0.3).high_pass(95.0).highs(5000.0, 3.0).peak_to(-1.0)]);
    cellar
        .track(&mut s, "Cellar", Drums)
        .mix(4.5, 0.0, 0.0, 0.0)
        .room(-10.0)
        .pat("G", &[&cellar.play(0, 8.0)])
        .pat("H", &[&cellar.play(8, 8.0)]);
    // Two bars of him by himself, cut into sixteenths, for the last drop. The numbers are pieces of the record.
    let alone = drummer::play(
        &[
            "K X..x ..X. ..x. .... | X..x ..X. .x.. ..x.",
            "S .... X..g .g.. X..g | .... X..g .g.g X.gg",
            "H X.og x.og X.og x.og | X.og x.og X.og x.o.",
            "R x... x... x... x... | x... x... x... x...",
            "O .... .... .... .... | .... .... .... ..x.",
        ],
        BPM,
        0.5,
        1.0,
        2,
    );
    let alone = drummer::worn(alone, 0.45).high_pass(130.0).peak_to(-1.0);
    Record(alone.clone())
        .track(&mut s, "Break", Drums)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(2.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        .pat(
            "K",
            &["0:16 | 16:8 4:4 28:4 | 0:4 4:4 0:2 4:2 12:4 | 16:4 20:4 .:8 \
               | 0:16 | 16:8 4:4 20:4 | 0:4 4:4 0:4 12:4 | 0:4 4:4 .:8"],
        )
        .pat(
            "L",
            &["16:16 | 0:4 4:4 24:4 28:4 | 0:8 0:2 20:2 28:4 | 16:4 4:4 .:8 \
               | 0:6 6:2 8:8 | 16:4 4:4 22:2 6:2 12:4 | 0:4 20:4 0:4 28:4 | .:16"],
        )
        .pat(
            "M",
            &[".:16 | .:16 | .:16 | .:16 \
               | 0:4 20:4 6:2 6:2 28:4 | 16:4 4:4 8:4 12:2 28:2 | 0:4 4:4 0:4 4:4 | 0:4 20:4 .:8"],
        );
    // Every fill is written by hand, and none comes twice. They lie on one tape, each in its bar. Before the
    // biggest entries the last sixteenth stays free: that is the breath.
    let fills = [
        (2, "S3.72-11 S4-1 S6.04-9 T7.03-4 T8-1 T10.05-6 L11-2 S12 L13.06-8 F13.94-5 F14.02"), // his answer to the hook
        (4, "L8-4 S11-3 S12.9-12 S13.97-6 S15-1"),
        (12, "S8.97-14 T10.04-6 T11.07-9 L12-3 L14.05-5 F15-1"),
        (16, "S8-1 S9.05-12 T9.95-2 T11.06-7 S11.73-10 S12 L13.08-5 F13.95-6 F14.03"), // down the stairs
        (20, "S10-9 S11.02-13 S12-7 A14-3 S15.04-7"), // hardly anything, and a stroke on scrap
        (24, "T8-2 T10.05-6 T11.02-4 L11.97-1 L14.06-6 F14.95"), // a gallop into the answer
        (28, "S12-8 S13.5-13 S14-5 S14.52-10 T15-1"),
        (32, "S8-2 S9.9-11 T11.03-4 L12-1 T13.55-7 L14.04-3 F15.05"),
        (36, "Z9-5 S10.02-5 S12-7 T13.04-5 L15-1"), // the china comes too early
        (40, "S8-1 S9.02-7 T10-1 T11.04-6 L12 L13.02-5 F14"),
        (44, "L10.03-5 T11-3 S12-7 S14-4 S14.94-10"),
        (48, "S10-10 S11.02-6 S12-7 T13.05-5 L14-2 F15.03-1"), // alone already, he walks down into the cellar
        (64, "S6-8 S7.02-9 S8-2 T9-4 T10.03-7 S11-3 L12-1 L13.04-6 F14 S14.53-9 S15-3 F15.5-4"),
        (84, "S8-3 T11-3 S12-7 T13.1-7 L14-2"),
        (88, "T8-1 T9.03-8 S10-2 L11.04-5 L12-1 T13.02-7 F14"), // into both tunes at once
        (92, "S11.88-12 S12-7 L14.03-4 L15-1"),
        (96, "S0-3 T2.05-6 T3-3 L4.02-5 S6-7 S7.96-9 L9-2 F10.03-4"), // between the blows, and then he stops
        (100, "Z10-4 S12-7 S12.5-10 S13-6 T14-2 L15.02-3"),
        (104, "S8-3 T10.04-4 L11.05-7 S12-7 L13.08-4 F13.93-1"),
        (108, "L8-6 L11.04-4 S12-3 T14-6 T15.03-4"), // tired
        (112, "S13.9-10 S14 F15.02-1"),              // they fall into the hole, and the song begins again
    ];
    let fills = fills.iter().map(|(bar, line)| {
        let s = drummer::worn(drummer::fill(&strokes(line), 16.0, BPM, *bar as u64), 0.3).high_pass(75.0).peak_to(0.0);
        let s = s.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0);
        let beats = if [16, 40, 88, 96, 104].contains(bar) { 3.75 } else { 4.0 };
        (*bar as f64, 0.0, 0.0, s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.03))
    });
    let fills = tape(fills.collect());
    fills.whole(fills.track(&mut s, "Fills", Drums).mix(2.0, 0.0, 0.0, 0.0).room(-11.0).cave(-21.0));
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-2.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:63 C4v70 .:63"])
        .pat("B", &["C4! .:63 C4! .:63"])
        .pat("D", &["C4! .:63 C4v80 .:63"])
        .pat("F", &["C4! .:31 C4! .:31 C4! .:31 C4! .:31"])
        .pat("L", &["C4! .:63 C4v90 .:63"])
        .pat("G", &["C4v60 .:127"])
        .pat("M", &["C4! .:31 C4v80 .:31 C4! .:31 C4! .:15 C4! .:15"]);

    // Bass ------------------------------------------------------------------------------------------------------------

    let line = |bars: &[&str], open: f64| riff::bass(&bars.join(" | "), BPM, SWING, open);
    // Between the blows on one and three the motor runs on the spot.
    let spot = |notes: &str| spread(notes, "*!:3 . *' *' *!' *' +!:3 . +' +' +!' +'");
    let riffs = Record::new(vec![
        // 0 to 3: stop time. The last note of the first bar hangs in the air.
        line(
            &["F1!:2 . F1:2 . Ab1!:2 Gb1!:2 . F1:2 . B1!:5 .:13", CALL, "C2!:2 . B1:2 . Ab1!:2 Gb1!:2 . F1!:3 .:2"],
            1.1,
        ),
        // 4 to 11: the hook.
        line(
            &[
                CALL,
                HOME,
                CALL,
                "C2!:2 . B1:2 . Ab1!~:3 .:3 F1!' F2!' F1' Eb1'",
                CALL,
                HOME,
                "F1!:2 . F2!:2 . Ab1!:2 Gb1!:2 . F2!:2 . B1!:2",
                "C2!:2 . B1:2 . Ab1!:2 .:8",
            ],
            1.0,
        ),
        // 12 to 19: it leaves the second half of every other bar to the lead, then it climbs a third and comes back over Gb.
        line(
            &[
                CALL,
                "C2!:2 . B1:2 . Ab1!:2 Gb1!' . .:6",
                CALL,
                "C2!:2 . B1:2 . Ab1!:2 F1!' . .:6",
                "Ab1!:2 . Ab1:2 . C2!:2 B1!:2 . Ab1:2 . Eb2!:2",
                "Gb1!:2 . Gb1:2 . Bb1!:2 Ab1!:2 . Gb1:2 . C2!:2",
                "F1!:2 . F2!:2 . Ab1!:2 Gb1!:2 . F2!:2 . B1!:2",
                "C2!:2 . B1:2 . Ab1!:2 .:8",
            ],
            1.0,
        ),
        // 20 to 27: the blows.
        line(&[&spot("F1/Gb1 Ab1/F1 F1/Gb1 Ab1/B1 C2/B1 Ab1/Gb1 F1/Gb1"), "Ab1!:3 . Ab1' Ab1' Ab1!' . .:8"], 1.3),
        // 28 to 43: the cellar. First they take turns.
        line(
            &[
                CALL,
                ".:16",
                "F1!:2 . F2!' . Eb2' F2!' . Ab1!:2 F1' Gb1!~ . F1' F1!' Eb1'",
                ".:14 Eb1!' Gb1!'",
                "F1!:2 . F2!' . Eb2' F2!' . Ab1!:2 F1' Gb1!~ . F1' F1!' Eb1'",
                "F1!:2 . F2!' . Eb2' F2!' . B1!~:2 Bb1~' Ab1!~ . F1' . .",
                "F1!:2 . F2!' . Eb2' F2!' . Ab1!:2 F1' Gb1!~ . F1' F1!' Eb1'",
                "Ab1!:2 . Ab2!' . Gb2' Ab2!' . Gb1!:2 Gb1' Gb2!' . Gb1' Eb1!' Eb1'",
                // Then it runs.
                "F1!' F1' . F2!' F1' . Ab1!~' Gb1' F1!' . F1' F2!' . Eb1' F1!' Gb1~'",
                "F1!' F1' . F2!' F1' . B1!~' Bb1~' Ab1!' . F1' F2!' . C2!~' B1~' Ab1~'",
                "F1!' F1' . F2!' F1' . Ab1!~' Gb1' F1!' . F1' F2!' . Eb1' F1!' Gb1~'",
                "C2!:2 . B1!:2 . Bb1!:2 Ab1!:2 . Gb1!:2 . Eb1!:2",
                // Half a bar for each, and the hook in one voice.
                "F1!' . F2!' . Eb2!' . F2!' . .:8",
                "Ab1!' . Ab2!' . Gb2!' . Ab2!' . .:8",
                CALL,
                "C2!:2 . B1!:2 . Ab1!:2 .:8",
            ],
            1.4,
        ),
        // 44 to 51: for both tunes at once. The hook climbs with the chords of the answer, F, Gb, Ab, Bb, and comes down with it
        // in three blows.
        line(
            &[
                CALL,
                HOME,
                "Gb1!:2 . Gb1:2 . Bb1!:2 Ab1!:2 . Gb1:2 . C2!:2",
                "Db2!:2 . C2:2 . Bb1!:2 Ab1!:2 . Gb1!:2 . .:2",
                "Ab1!:2 . Ab1:2 . C2!:2 Bb1!:2 . Ab1:2 . Eb2!:2",
                "Eb2!:2 . Db2:2 . C2!:2 Bb1!:2 . Ab1!:2 . .:2",
                "Bb1!:2 . Bb1:2 . Db2!:2 C2!:2 . Bb1:2 . F2!:2",
                "Db2!:5 . C2!:5 . B1!' .:3",
            ],
            1.25,
        ),
    ]);
    riffs
        .track(&mut s, "Riff", Bass)
        .set(inst(sampler::RELEASE), 0.03)
        .room(-20.0)
        .duck("Whip", -30.0, 5.0, 0.09)
        // Bars 5 to 7: behind a door that opens.
        .pat("A", &[&format!("{} {} .:16", riffs.play(0, 4.0), riffs.play(4, 3.0))])
        .auto(inst(sampler::CUTOFF), &[(0, 18_000.0), (63, 18_000.0), (64, 330.0), (96, 900.0), (111, 2600.0)])
        .auto(chan(strip::VOLUME), &[(0, 0.0), (63, 0.0), (64, -8.0), (111, -5.0)])
        .pat("B", &[&riffs.play(4, 8.0)])
        .pat("C", &[&riffs.play(12, 8.0)])
        .pat("F", &[&riffs.play(20, 8.0)])
        // Half of a duet, and as loud as the other half.
        .pat("G", &[&riffs.play(28, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, 6.0)])
        .pat("H", &[&riffs.play(36, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, 6.5)])
        // It comes back from very far away under the choir.
        .pat("J", &[&format!(".:32 {} {} .:16", riffs.play(4, 2.0), riffs.play(4, 3.0))])
        .auto(inst(sampler::CUTOFF), &[(0, 180.0), (64, 300.0), (111, 2400.0)])
        .auto(chan(strip::VOLUME), &[(0, -6.0), (64, -4.0), (111, 0.0)])
        .pat("L", &[&riffs.play(44, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, 3.0)])
        // With everybody else on the hook, and then the straight bass takes over.
        .pat("M", &[&format!("{} .:64", riffs.play(8, 4.0))])
        .auto(chan(strip::VOLUME), &[(0, 4.5)])
        .pat("N", &[&format!("{} {} .:32", riffs.play(4, 4.0), riffs.play(4, 2.0))])
        .auto(inst(sampler::CUTOFF), &[(0, 1600.0), (32, 600.0), (64, 800.0), (95, 7000.0)])
        .auto(chan(strip::VOLUME), &[(0, 3.0), (95, 1.0)]);
    // Straight between the kicks. It sounds an octave deeper than it is written. The last stroke of eight bars comes early, and
    // two sixteenths stay free for the drop.
    let between = ". *v60' *! *v80' . *v60' *! *v80' . *v60' *! *v80' . +v60' +! +v80'";
    // The last four bars of eight, and the way up to the tritone.
    let climb = bars(&[
        &spread("F2 F2", ". *v60' *! *v80' . *v60' *! *v80' . Gb2v60' Gb2! Gb2v80' . *v60' *! *v80'"),
        ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . Gb2v60' Gb2! Gb2v80' . Gb2v60' Gb2! Gb2v80'",
        ". Ab2v60' Ab2! Ab2v80' . Ab2v60' Ab2! Ab2v80' . B2nv60' B2n! B2nv80' . B2n! . .",
    ]);
    bass::drive(&mut s, "Drive")
        .mix(-5.0, 0.0, 0.0, 0.0)
        // The chords of the answer.
        .pat(
            "D",
            &[&bars(&[
                &spread("Db2 Db2/F2 Eb2 Eb2/Gb2 F2 F2/Ab2 Gb2", between),
                ". Gb2v60' Gb2! Gb2v80' . Gb2v60' C3! C3v80' . C3v60' C3! C3v80' . B2n! . .",
            ])],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".253 .253 .263 .485 | .253 .253 .263 .485 | .253 .253 .363 .485 | .253 .253 .363 .586 \
             | .263 .263 .374 .485 | .364 .364 .475 .586 | .475 .475 .586 .586 | .486 .486 .597 .9..",
        )
        .auto(chan(strip::VOLUME), &[(0, -9.0)])
        .pat(
            "K",
            &[&bars(&[
                &spread("F2 F2 F2", ". *v60' *! *v80' . *v60' *! *v80' . *v60' *! *v80' . *v60' Ab2! Gb2v80'"),
                ". Ab2v60' Ab2! Ab2v80' . Ab2v60' Ab2! Ab2v80' . Gb2v60' Gb2! Gb2v80' . Gb2v60' Eb2! Eb2v80'",
                &climb,
            ])],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".253 .253 .263 .485 | .253 .253 .263 .485 | .253 .253 .263 .485 | .253 .253 .363 .585 \
             | .253 .253 .263 .485 | .253 .253 .263 .485 | .364 .364 .475 .475 | .486 .486 .597 .8..",
        )
        .pat("M", &[&bars(&[".:16", ".:16", ".:16", ".:16", &climb])])
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .253 .253 .363 .485 | .253 .253 .363 .485 | .364 .364 .475 .475 | .486 .486 .597 .8..",
        )
        .auto(chan(strip::VOLUME), &[(0, -5.5)]);
    // The chainsaw plays along where it hurts most: in the second half of the blows and in the last drop.
    voice::saw_riff(&mut s, "Saw riff")
        .mix(-9.0, 0.0, 0.0, 0.0)
        .set(inst(sampler::RESONANCE), 0.25)
        // The bass below it has the lows.
        .fx(Filter, &[("type", 2.0), ("cutoff", 160.0), ("resonance", 0.0)])
        .pat(
            "F",
            &[".:16 | .:16 | .:16 | .:16 | C2!:3 .:5 B1n!:3 .:5 | Ab1!:3 .:5 Gb1!:3 .:5 | F1!:3 .:5 Gb1!:3 .:5 | Ab1!:3 .:13"],
        )
        .auto(chan(strip::VOLUME), &[(0, -7.0)])
        .pat(
            "K",
            &[".:16 | .:16 | .:16 | .:16 | F1!:2 . F1:2 . Ab1:2 Gb1!:2 . F1:2 . B1n:2 | C2!:2 . B1n:2 . Ab1:2 Gb1!:2 . F1:2 . .:2 \
               | F1!:2 . F2!:2 . Ab1:2 Gb1!:2 . F2!:2 . B1n:2 | C2!:2 . B1n:2 . Ab1!:2 .:8"],
        )
        .auto(chan(strip::VOLUME), &[(0, -9.0)])
        .pat(
            "L",
            &["F1!:2 . F1:2 . Ab1:2 Gb1!:2 . F1:2 . B1n:2 | C2!:2 . B1n:2 . Ab1:2 Gb1!:2 . F1:2 . .:2 \
               | Gb1!:2 . Gb1:2 . Bb1:2 Ab1!:2 . Gb1:2 . C2:2 | Db2!:2 . C2:2 . Bb1:2 Ab1!:2 . Gb1:2 . .:2 \
               | Ab1!:2 . Ab1:2 . C2:2 Bb1!:2 . Ab1:2 . Eb2:2 | Eb2!:2 . Db2:2 . C2:2 Bb1!:2 . Ab1:2 . .:2 \
               | Bb1!:2 . Bb1:2 . Db2:2 C2!:2 . Bb1:2 . F2:2 | Db2!:5 . C2!:5 . B1n!' .:3"],
        )
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        .pat(
            "M",
            &["F1!:2 . F1:2 . Ab1:2 Gb1!:2 . F1:2 . B1n:2 | C2!:2 . B1n:2 . Ab1:2 Gb1!:2 . F1:2 . .:2 \
               | F1!:2 . F2!:2 . Ab1:2 Gb1!:2 . F2!:2 . B1n:2 | C2!:2 . B1n:2 . Ab1!:2 .:8 \
               | F1!:2 . F1:2 . Ab1:2 Gb1!:2 . F1:2 . B1n:2 | C2!:2 . B1n:2 . Ab1:2 Gb1!:2 . F1:2 . .:2 \
               | F1!:3 . F1!:3 . Gb1!:3 . Gb1!:3 . | Ab1!:3 . Ab1!:3 . B1n!:3 . B1n!:2 .:2"],
        )
        .auto(chan(strip::VOLUME), &[(0, -7.0)]);
    // Under the choir there is at first only this: one low tone for every chord.
    bass::sub(&mut s, "Sub")
        .mix(-13.0, 0.0, 0.0, 0.0)
        .pat("I", &[".:32 Db2v90:32 | Eb2v90:64"])
        .pat("J", &["F2v90:64 | Gb2v90:32 Gb2v90:16 .:16"]);

    // The robot. It speaks three times ----------------------------------------------------------------------------------

    // Bar 8: "ultra" over the last of the riser, "qooked" on the third beat, where everything else stops, and the drop cuts off
    // its hall. Bar 67: a welcome. Bar 80 is his alone: a breath, "let's", "cook" on three, and nothing.
    let step = |n: f64, s: Sound| s.cut(0.0, moves::seconds(n / 4.0, BPM)).fade_out(0.012);
    let words = Sound::silence(moves::seconds(32.0, BPM))
        .add(&voice::threat(&[41.0, 48.0, 53.0], 0.8, 1.592), 0.0, 0.0)
        .add(&step(56.0, voice::say("kitchen", &[41.0, 48.0, 53.0])), moves::seconds(4.0, BPM), 2.0)
        .add(&step(13.0, voice::say("lets_cook", &[41.0, 48.0, 53.0])), moves::seconds(20.5, BPM), 0.0);
    Record(words)
        .track(&mut s, "Robot", Voice)
        .mix(0.5, 0.0, 0.0, 0.0)
        .pat("A", &[".:112 0:16"])
        .pat("I", &[".:32 4:64 .:32"])
        .pat("J", &[".:112 20:16"]);

    // Music -----------------------------------------------------------------------------------------------------------

    // Cold strings behind the answer: its chords, close together, climbing with it.
    let chords = "Ab3,Db4,F4:32 Bb3,Eb4,Gb4:32 C4,F4,Ab4:32 Db4,Gb4,Bb4:22 C4,Eb4,Gb4:6";
    syn::pad_cold(&mut s, "Strings")
        .through(hall)
        .plate(-90.0)
        .cave(-90.0)
        .duck("Whip", -30.0, 3.0, 0.12)
        .mix(-9.0, 0.0, 0.0, 0.0)
        .pat("D", &[&format!("{chords} B3n,Eb4,Gb4:4")])
        .auto(inst(sampler::CUTOFF), &[(0, 1400.0), (127, 4200.0)])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        .pat("L", &[&format!("{chords} B3n,Eb4,Gb4 .:3")])
        .auto(inst(sampler::CUTOFF), &[(0, 1400.0), (127, 4200.0)])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        .pat("J", &["C4,F4,Ab4:64 Db4,Gb4,Bb4:32 Db4,F4,Bb4:16 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (64, 2000.0), (111, 6500.0)])
        .auto(chan(strip::VOLUME), &[(0, -14.0), (64, -9.0), (111, -4.0)]);
    syn::pad_dark(&mut s, "Pad")
        .through(hall)
        .cave(-90.0)
        .duck("Robot", -34.0, 3.0, 0.25)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .pat("I", &["Db3,F3,Ab3:64 Eb3,Gb3,Bb3:64"])
        .auto(inst(sampler::CUTOFF), &[(0, 500.0), (127, 1400.0)])
        .auto(chan(strip::VOLUME), &[(0, -12.0)])
        .pat("J", &["F3,Ab3,C4:64 Gb3,Bb3,Db4:48 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 1400.0), (64, 2200.0), (111, 6000.0)])
        .auto(chan(strip::VOLUME), &[(0, -12.0), (64, -10.0), (111, -7.0)]);
    // It stands behind the second half of the answer, and later it sings the answer itself, twice as slow. Its notes are open
    // fifths, as monks sing them.
    syn::choir(&mut s, "Choir")
        .through(hall)
        .cave(-90.0)
        .duck("Robot", -34.0, 3.0, 0.25)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .pat("E", &["Db3:32 Eb3:32 F3:32 Gb3:22 C3:6 B2n:4"])
        .auto(chan(strip::VOLUME), &[(0, -13.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 3000.0)])
        .pat("I", &["F3:12 Ab3:12 Gb3:8 | F3:12 Db3:12 Eb3:4 F3:4 | Gb3:12 Bb3:12 Ab3:8 | Gb3:12 Eb3:12 F3:4 Gb3:4"])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (127, 4500.0)])
        .pat("J", &["Ab3:12 C4:12 Bb3:8 | Ab3:12 F3:12 Ab3:4 Bb3:4 | Db4:12 F4:12 Eb4:8 | Db4:8 C4:8 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -10.0), (64, -8.0), (111, -4.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 4500.0), (111, 8000.0)])
        // The hook, eight times slower, over the last eight bars of the drop.
        .pat("M", &["F3:24 F3:24 Ab3:16 Gb3:24 F3:24 B2n:16"])
        .auto(chan(strip::VOLUME), &[(0, -13.0)])
        .auto(inst(sampler::CUTOFF), &[(0, 6000.0)]);
    // The lead: strings, a motor and an amplifier that is too small.
    let sung = |bars: &[&str], open: f64| riff::lead(&bars.join(" | "), BPM, SWING, open);
    let leads = Record::new(vec![
        // 0 to 3: stop time. The last note of the first bar loses its hold.
        sung(
            &[
                "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!~_:6 .:12",
                "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!~:2",
                "C4!~:2 . B3:2 . Ab3!~:2 Gb3!:2 . F3!~_:4 .",
            ],
            1.3,
        ),
        // 4 to 11: the hook, and then the same with the low string running between its notes.
        sung(
            &[
                "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!:2",
                "C4!~:2 . B3:2 . Ab3!:2 Gb3!~:2 . F3!:3 .",
                "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!~:2",
                "C4!~:2 . B3~:2 . Ab3!~_:6 .:4",
                "F3!:2 F2' F3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' F2' F2'",
                "F3!:2 F2' F4!~:2 F2' Ab3!~:2 Gb3!:2 F2' F4!~:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~_:6 .:4",
            ],
            1.25,
        ),
        // 12 to 19: it lets the bass ask and answers in the gaps; then both climb.
        sung(
            &[
                ".:16",
                ".:8 C4!~:2 B3' Ab3!~:2 F3' Ab3~:2",
                ".:16",
                ".:8 F4!~:3 Eb4~' C4!~:2 B3~:2",
                "Ab3!:2 . Ab3:2 . C4!~:2 B3!:2 . Ab3:2 . Eb4!~:2",
                "Gb3!:2 . Gb3:2 . Bb3!~:2 Ab3!:2 . Gb3:2 . C4!~:2",
                "F3!:2 F2' F4!~:2 F2' Ab3!~:2 Gb3!:2 F2' F4!~:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~_:6 .:4",
            ],
            1.25,
        ),
        // 20 to 27: the answer. For the first time it holds its notes, and they shake.
        sung(
            &[
                "F3!:6 Ab3!~:6 Gb3~:4",
                "F3!~:6 Db3~:6 Eb3:2 F3:2",
                "Gb3!~:6 Bb3!~:6 Ab3~:4",
                "Gb3!~:6 Eb3~:6 F3:2 Gb3:2",
                "Ab3!~:6 C4!~:6 Bb3~:4",
                "Ab3!~:6 F3~:6 Ab3:2 Bb3:2",
                "Db4!~:6 F4!~:6 Eb4~:4",
                "Db4!~:6 C4!~:6 B3!~:4",
            ],
            2.2,
        ),
        // 28 to 31: the second voice above the end of it.
        sung(
            &["C4!~:6 Eb4!~:6 Db4~:4", "C4!~:6 Ab3~:6 C4:2 Db4:2", "F4!~:6 Ab4!~:6 Gb4~:4", "F4!~:6 Eb4!~:6 Eb4~:3 ."],
            2.2,
        ),
        // 32 to 39: all it has.
        sung(
            &[
                "F3!:2 F2' F3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' F2' F2'",
                "F3!:2 F2' F4!~:2 F2' Ab3!~:2 Gb3!:2 F2' F4!~:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~_:6 .:4",
                "F4!:2 F2' F3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' B3!~:2",
                "C4!~:2 F2' B3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' F2' F2'",
                "F3!:3 F2' F3!:3 F2' Gb3!~:3 F2' Gb3!:3 F2'",
                "Ab3!~:3 F2' Ab3!:3 F2' B3!~:3 F2' B3!:2 .:2",
            ],
            1.4,
        ),
        // 40 to 47: the answer for the last time, an octave higher than before. Its last note falls into the hole.
        sung(
            &[
                "F4!:6 Ab4!~:6 Gb4~:4",
                "F4!~:6 Db4~:6 Eb4:2 F4:2",
                "Gb4!~:6 Bb4!~:6 Ab4~:4",
                "Gb4!~:6 Eb4~:6 F4:2 Gb4:2",
                "Ab4!~:6 C5!~:6 Bb4~:4",
                "Ab4!~:6 F4~:6 Ab4:2 Bb4:2",
                "Db5!~:6 F5!~:6 Eb5~:4",
                "Db5!~:5 . C5!~:5 . B4!~_:4",
            ],
            2.6,
        ),
    ]);
    leads
        .track(&mut s, "Lead", Synth)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-17.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        .pat("A", &[&format!("{} .:64", leads.play(0, 4.0))])
        .pat("B", &[&leads.play(4, 8.0)])
        .pat("C", &[&leads.play(12, 8.0)])
        .pat("D", &[&leads.play(20, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, -2.0)])
        // Behind the hoover, which has the tune now.
        .pat("E", &[&format!(".:64 {}", leads.play(28, 4.0))])
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        .pat("L", &[&leads.play(40, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, 0.0)])
        .pat("M", &[&leads.play(32, 8.0)])
        .auto(chan(strip::VOLUME), &[(0, 1.0), (63, 1.0), (64, -3.0)]);
    syn::stab_rave(&mut s, "Stab")
        .mix(-6.0, 0.0, 0.0, 0.0)
        .eq(-4.0, 0.0, 2.0)
        .pat(
            "A",
            &["F3!:2 .:4 Ab3!:2 .:6 B3n!:2 | .:16 | F3!:2 .:4 Ab3!:2 .:6 B3n!:2 | C4!:2 .:4 Ab3!:2 .:3 F3!:2 .:3 \
               | .:16 | .:16 | .:16 | .:16"],
        )
        // It joins the hook in the second half.
        .pat(
            "B",
            &[".:16 | .:16 | .:16 | .:16 | F3!:2 .:14 | C4!:2 .:14 | F3!:2 .:4 Ab3!:2 Gb3!:2 .:4 B3n!:2 | C4!:2 . B3n:2 . Ab3!:2 .:8"],
        )
        .pat(
            "C",
            &[".:16 | .:16 | .:16 | .:16 | Ab3!:2 .:4 C4!:2 .:6 Eb4!:2 | Gb3!:2 .:4 Bb3!:2 .:6 C4!:2 \
               | F3!:2 .:4 Ab3!:2 Gb3!:2 .:4 B3n!:2 | C4!:2 . B3n:2 . Ab3!:2 .:8"],
        )
        // The hook in half notes.
        .pat(
            "F",
            &["F3!:3 .:5 Gb3!:3 .:5 | Ab3!:3 .:5 F3!:3 .:5 | F3!:3 .:5 Gb3!:3 .:5 | Ab3!:3 .:5 B3n!:3 .:5 \
               | C4!:3 .:5 B3n!:3 .:5 | Ab3!:3 .:5 Gb3!:3 .:5 | F3!:3 .:5 Gb3!:3 .:5 | Ab3!:3 .:13"],
        )
        .pat(
            "M",
            &["F3!:2 .:14 | C4!:2 .:14 | F3!:2 .:4 Ab3!:2 Gb3!:2 .:4 B3n!:2 | C4!:2 . B3n:2 . Ab3!:2 .:8 \
               | F3!:2 .:4 Ab3!:2 .:8 | C4!:2 .:4 Ab3!:2 .:8 | F3!:3 . F3!:3 . Gb3!:3 . Gb3!:3 . | Ab3!:3 . Ab3!:3 . B3n!:3 . B3n!:3 ."],
        );
    let answer = "F3!:6 Ab3!~:6 Gb3~:4 | F3~:6 Db3~:6 Eb3:2 F3~:2 | Gb3!~:6 Bb3!~:6 Ab3~:4 | Gb3~:6 Eb3~:6 F3:2 Gb3~:2 \
         | Ab3!~:6 C4!~:6 Bb3~:4 | Ab3~:6 F3~:6 Ab3:2 Bb3~:2 | Db4!~:6 F4!~:6 Eb4~:4 | ";
    syn::lead_hoover(&mut s, "Hoover")
        .duck("Whip", -30.0, 3.0, 0.08)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("E", &[&format!("{answer} Db4!~:6 C4!~:6 B3n!~:3 .")])
        // An octave below the lead, and behind it.
        .pat("L", &[&format!("{answer} Db4!~:5 . C4!~:5 . B3n!~' .:3")])
        .auto(chan(strip::VOLUME), &[(0, -5.0)])
        .pat(
            "K",
            &["F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:3 F3~:3 .:2 \
               | F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:4 F3~:3 . \
               | F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:3 F3~:3 .:2 \
               | F3!:3 F4!~:3 Ab3!~:2 Gb3!~:3 F4!~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3!~:4 .:6"],
        )
        .pat(
            "M",
            &[".:16 | .:16 | .:16 | .:16 | F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:3 F3~:3 .:2 \
               | F4!:4 F4!:4 Gb4!~:4 Gb4!:4 | Ab4!~:4 Ab4!:4 B4n!~:4 B4n!:3 ."],
        );
    // The bell of the old machine: the hook on two pulses, high and short.
    s.play("Bell", riff::bell())
        .bus(Synth)
        .set(inst(sampler::ROOT), 72.0)
        .mix(-13.0, 0.0, 0.0, 0.0)
        .cave(-16.0)
        .pat(
            "C",
            &["F4! . . F4 . . Ab4! . Gb4! . . F4 . . B4n! . | C5! . . B4n . . Ab4! . .:8 \
               | F4! . . F4 . . Ab4! . Gb4! . . F4 . . B4n! . | C5! . . B4n . . Ab4! . .:8 \
               | Ab4! . . Ab4 . . C5! . B4n! . . Ab4 . . Eb5! . | Gb4! . . Gb4 . . Bb4! . Ab4! . . Gb4 . . C5! . \
               | F4! . . F4 . . Ab4! . Gb4! . . F4 . . B4n! . | C5! . . B4n . . Ab4! . .:8"],
        )
        .pat(
            "M",
            &[".:16 | .:16 | .:16 | .:16 | F4! . . F4 . . Ab4! . Gb4! . . F4 . . B4n! . | C5! . . B4n . . Ab4! . Gb4! . . F4 . . . . \
               | F4!:4 F4!:4 Gb4!:4 Gb4!:4 | Ab4!:4 Ab4!:4 B4n!:4 B4n!:4"],
        )
        .auto(chan(strip::VOLUME), &[(0, -10.0)]);
    // On the way back the kitchen strikes the two notes of the hook that bite. The tune itself stays in the bass.
    metal::melody(&mut s, "Pans", metal::short(metal::pan(41.0), 0.45).high_pass(300.0), 41.0)
        .mix(-7.5, 0.0, 0.0, 0.0)
        .cave(-9.0)
        .pat(
            "N",
            &[".:6 Ab2! .:7 B2n! . | .:6 Ab2! . Gb2v80 .:7 | .:6 Ab2! .:7 B2n! . | .:6 Ab2! .:4 F2v70 . Ab2v90 . . \
               | .:6 Ab2! .:7 B2n! . | .:6 Ab2! . Gb2v80 .:4 F2! . . | .:6 Ab2! .:7 B2n! . | .:16"],
        );

    // Effects ---------------------------------------------------------------------------------------------------------

    s.play("Bite", bite())
        .bus(Effects)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .cave(-14.0)
        .pat("A", &["C4! .:13 C4 . | .:16 | C4! .:13 C4 . | C4! .:10 C4! .:4 | .:16 | .:16 | .:16 | .:16"])
        .pat("B", &["C4! .:15 | .:16 | C4 .:15 | .:16 | C4! .:15 | .:16 | C4 .:15 | .:16"])
        .pat("D", &["C4! .:127"])
        .pat("F", &["C4! .:7 C4 .:7"])
        .pat("L", &["C4! .:15 | .:16 | C4 .:15 | .:16 | C4! .:15 | .:16 | C4 .:15 | C4! .:5 C4! .:5 C4! .:3"])
        .pat(
            "M",
            &["C4! .:15 | .:16 | C4 .:15 | .:16 | C4! .:15 | .:16 | Ab3! . . . Ab3 . . . Bb3! . . . Bb3 . . . | C4! . . . C4 . . . Db4! . . . Db4! . . ."],
        );
    // What is heard once lies on one tape that is as long as the song: the bar, the beat in it, the level, the sound.
    let far = |note: f64| metal::far(metal::anvil(note));
    // The old bell in a cave, and the snare from the bottom of the sea.
    let deep = |by: f64| riff::bell().speed(2f64.powf((by - 7.0) / 12.0)).space(&CAVE, 0.0);
    let late = drummer::whip().speed(0.5).space(&CAVE, -3.0);
    let groove = alone.add(&line(&[CALL, HOME], 1.0), 0.0, -2.0);
    let door = |beats: f64| moves::swell(moves::door(), beats, BPM);
    let events: Vec<(f64, f64, f64, Sound)> = vec![
        // The card.
        (1.0, 0.0, -3.0, moves::blast(ROOT, 1).high_pass(75.0)),
        (7.0, 0.0, -8.0, up(6.0, voice::saw_rev(6.0, BPM, ROOT)).high_pass(200.0)),
        // The hook.
        (9.0, 0.0, 0.0, moves::blast(ROOT, 2).high_pass(75.0)),
        (12.0, 0.0, -4.0, voice::saw_gate("...x ..xo ..xo X-xx", BPM, 41.0)),
        (16.0, 1.0, -2.0, up(2.7, voice::saw_rev(2.75, BPM, ROOT))),
        (22.0, 0.0, -6.0, voice::saw_gate("..x. ..x. .xo. X-.x", BPM, 42.0)),
        // Somebody lights the gas, and the answer is there.
        (24.0, 0.0, -8.0, swell(4.0)),
        (24.0, 2.0, -4.0, metal::burner(BPM)),
        (25.0, 0.0, -4.0, moves::blast(ROOT, 1).high_pass(75.0)),
        (32.0, 2.0, -3.0, door(2.0)),
        (36.0, 0.0, -7.0, voice::saw_gate("..x. .... ..xo X-xx", BPM, 42.0)),
        (40.0, 0.0, -2.0, up(3.5, voice::saw_rev(3.5, BPM, ROOT))),
        (41.0, 0.0, -2.0, moves::blast(ROOT, 2).high_pass(75.0)),
        // The cellar: somebody works at the other end of it.
        (52.0, 3.5, -13.0, far(41.0)),
        (56.0, 3.5, -12.0, far(36.0)),
        (60.0, 0.0, -9.0, voice::saw_gate("x..x ..X. x..x ..X-", BPM, 41.0)),
        // The tape stops, and what follows is as long as everything before was short.
        (65.0, 0.0, -3.0, kicks::boom(ROOT)),
        (65.0, 0.0, -3.0, moves::stop(groove, 3.0, BPM)),
        (65.0, 0.0, -8.0, moves::horn(ROOT, 6.0, BPM)),
        (65.0, 3.0, -9.0, deep(0.0)),
        (66.0, 2.0, -9.0, deep(3.0)),
        (65.0, 2.0, -10.0, voice::saw_die(4.5).speed(0.5)),
        (69.0, 0.0, -9.0, deep(1.0)),
        // It falls on the third beat of every other bar, as regular as a clock, or a player would look for the gun.
        (70.0, 2.0, -8.0, late.clone()),
        (70.0, 2.0, -9.0, deep(5.0)),
        (71.0, 3.0, -10.0, deep(3.0)),
        (72.0, 2.0, -8.0, late.clone()),
        (74.0, 2.0, -8.0, late.clone()),
        (76.0, 2.0, -8.0, late),
        // What rises is the choir, and then one thing more: the motor. A bar before the drop all of it is gone.
        (78.0, 0.0, 0.0, up(8.0, voice::saw_rev(8.0, BPM, ROOT))),
        (80.0, 3.0, -6.0, door(1.0)),
        // The last drop.
        (81.0, 0.0, 0.0, moves::blast(ROOT, 3).high_pass(60.0)),
        (84.0, 0.0, -5.0, voice::saw_gate("...x ..X. x.xo X-xx", BPM, 41.0)),
        (88.0, 0.0, -5.0, up(3.7, swell(3.75))),
        (89.0, 0.0, -2.0, moves::blast(ROOT, 1).high_pass(75.0)),
        (97.0, 0.0, 0.0, moves::blast(ROOT, 2).high_pass(75.0)),
        // The way back: sirens lose their power. Then the motor runs up once more, and stops a beat too early.
        (105.0, 0.0, -1.0, moves::blast(ROOT, 2).high_pass(75.0)),
        (105.0, 0.0, -9.0, moves::fall(8.0, BPM)),
        (110.0, 0.0, 2.0, up(11.0, voice::saw_rev(11.0, BPM, ROOT))),
        (112.0, 3.0, -6.0, door(1.0)),
    ];
    let events = tape(events);
    events.whole(events.track(&mut s, "Tape", Effects).duck("Robot", -34.0, 3.0, 0.25).mix(-4.0, 0.0, 0.0, 0.0));

    // The desk ----------------------------------------------------------------------------------------------------------

    // A compressor here lets the first moment of every snare through and holds down the rest: the wrong way round for a loud song.
    s.desk.strip(Drums).glue = 0.0;
    s.desk.strip(Drums).gain = 1.0;
    s.desk.strip(Drums).air = 1.5;
    s.desk.strip(Bass).duck = 11.0;
    s.desk.strip(Bass).gain = 2.5;
    // The lead has a low string, and it may keep its body.
    s.desk.strip(Synth).low_cut = 35.0;
    // The robot brings a sub of its own.
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Synth).width = 1.3;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.clip = 4.0;
    s.desk.sum.lows = -1.5;
    s.desk.sum.highs = 0.5;

    //                         kicks drums      bass  robot music     effects
    //                         dep   whp        rif   |     str       bit
    //                         |mch  |clp       |drv  |     |pad      |tap
    //                         ||hrd ||hat      ||saw |     ||chr     ||
    //                         |||   |||tim     |||sub|     |||led    ||
    //                         |||   ||||drm    ||||  |     ||||stb   ||
    //                         |||   |||||cel   ||||  |     |||||hov  ||
    //                         |||   ||||||brk  ||||  |     ||||||bel ||
    //                         |||   |||||||fil ||||  |     |||||||pan||
    //                         |||   ||||||||crs||||  |     ||||||||  ||
    s.scene("Card", /*      */ "-A-   A-A----AA  A---  A     ---AA---  AA");
    s.scene("Hook", /*      */ "-B-   B-B-B--BB  B---  -     ---BB---  BB");
    s.scene("Hook up", /*   */ "-C-   B-C-C--CB  C---  -     ---CC-C-  BC");
    s.scene("Answer", /*    */ "-D-   DDD----DD  -D--  -     D--D----  DD");
    s.scene("Answer two", /**/ "-E-   DDD----ED  -D--  -     D-EE-E--  DE");
    s.scene("Blows", /*     */ "-F-   F---F--FF  F-F-  -     ----F---  FF");
    s.scene("Cellar", /*    */ "-G-   G----G-GG  G---  -     --------  -G");
    s.scene("Cellar two", /**/ "-H-   H----H-H-  H---  -     --------  -H");
    s.scene("Choir", /*     */ "I--   ---I---I-  ---I  I     -II-----  -I");
    s.scene("Heat", /*      */ "J--   ---J---J-  J--J  J     JJJ-----  -J");
    s.scene("Last hook", /* */ "--K   KDK---KKB  -KK-  -     -----K--  BK");
    s.scene("Both", /*      */ "--L   LLL---LLL  L-L-  -     L-EL-L--  LL");
    s.scene("All", /*       */ "--M   MMK-M-MMM  MMM-  -     --MMMMM-  MM");
    s.scene("Way back", /*  */ "-N-   F-N-N--NB  N---  -     -------N  BN");
    s.song(&[
        (Intro, "Card", 8),
        (Drop, "Hook", 8),
        (Drop, "Hook up", 8),
        (Main, "Answer", 8),
        (Main, "Answer two", 8),
        (Main, "Blows", 8),
        (Main, "Cellar", 8),
        (Main, "Cellar two", 8),
        (Breakdown, "Choir", 8),
        (Build, "Heat", 8),
        (Drop, "Last hook", 8),
        (Drop, "Both", 8),
        (Drop, "All", 8),
        (Build, "Way back", 8),
    ]);
    s
}
