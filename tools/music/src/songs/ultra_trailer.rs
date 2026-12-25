//! The music of the trailer: 35 bars at 150 BPM, 56 seconds, played once. Electro from 1983 that was fed to a chainsaw.
//!
//! The hook is the motif of the soundtrack, 1 1 b3 b2 1 b5 in 3+3+2+3+3+2 sixteenths, and it hangs on the tritone. The bar
//! after it starts on the fifth and falls home in the same rhythm: 5 b5 b3 b2 1. A bass that is half a chainsaw plays it, and
//! above it a lead that is half a guitar; in the second drop a hoover screams it.
//!
//!     bars  1- 4  raw        a heart, a drone, a clock
//!     bars  5- 8  heat       the hook behind a door, hats, a roll; the robot says the name, on the last two beats alone
//!     bars  9-16  drop one   broken machine beat, a drummer beside it, bass and lead; later the low string runs
//!     bars 17-20  kills      a blow on every one and three, the motor runs on the spot
//!     bars 21-24  slow       the tape stops: no floor, the motif over four bars, "well done"
//!     bars 25-32  drop two   straight hard kick, the break in pieces, first the hoover leads, then the saw
//!     bars 33-35  card       one blow, and a saw that runs out
use super::prelude::*;
use crate::desk::Film;
use palette::{drummer, kicks, moves, riff, synth as syn, voice};

const BPM: f64 = 150.0;
/// Every second sixteenth is a little late.
const SWING: f64 = 0.55;
/// F1, the root. Every kick and every blow is tuned to it.
const ROOT: f64 = 29.0;

/// The hook, for the bass: the call, and the way home.
const CALL: &str = "F1!:2 . F1:2 . Ab1!:2 Gb1!:2 . F1:2 . B1!:2";
const HOME: &str = "C2!:2 . B1:2 . Ab1!:2 Gb1!:2 . F1!:2 . .:2";

/// The kick of the old machine, shorter than its maker wanted.
fn machine_kick() -> Sound {
    let s = kicks::electro(ROOT).cut(0.0, 0.36).fade_out(0.12);
    s.lows(50.0, -2.0).eq(100.0, 0.9, 2.5).highs(2500.0, 4.0).peak_to(-1.0)
}

/// The kick of the second drop: clean below 110 Hz, and above that whatever a clipper does to it.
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

/// A heart: a soft blow and a softer one, without any click.
fn heart() -> Sound {
    let one = kicks::warehouse(ROOT).low_pass(190.0).peak_to(0.0);
    one.clone().add(&one.speed(1.12), 0.3, -7.0).peak_to(-1.0)
}

/// Every crash of the piece: bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(260.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Iron on iron, with a bite of the chainsaw in it. The blow for a cut.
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

pub fn song() -> Score {
    let mut s = Score::new("ULTRAQOOKED (trailer)", "Electro", BPM, "F", Scale::Phrygian, (SWING * 1000.0) as u16);

    // Kicks -----------------------------------------------------------------------------------------------------------

    s.kit("Kick Heart", &[(K, heart())]).mix(-6.0, 0.0, 0.0, 0.0).pat("A", &["K X... .... .... ...."]);
    s.kit("Kick Thin", &[(K, machine_kick().high_pass(200.0).peak_to(-6.0))])
        .bus(Drums)
        .pat("A", &["K x... x... x... x... | x... x... x... x... | x... x... x... x... | x... x... .... ...."]);
    s.kit("Kick Machine", &[(K, machine_kick())])
        .pat(
            "A",
            &["K X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. .... | X..x ..x. .x.. .xx. \
               | X..x ..x. ..x. .... | X..x ..x. ..x. ..x. | X..x ..x. ..x. .... | X..x ..x. X... ...."],
        )
        .pat("B", &["K X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X..x ..x. | X..x ..x. X... ...."]);
    s.kit("Kick Hard", &[(K, hard_kick())]).pat(
        "A",
        &["K X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X.x. X.x. \
           | X... X... X... X... | X... X... X... X..x | X... X... X... X... | X... X... X... X..."],
    );

    // Drums -----------------------------------------------------------------------------------------------------------

    s.play("Whip", drummer::whip())
        .bus(Drums)
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        .pat(
            "A",
            &[". . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
               | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
               | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . . \
               | . . . . C4! . . . . . . . C4! . . . | . . . . C4! . . . . . . . C4! . . ."],
        )
        .pat("B", &[". . . . C4! . . . . . . . C4! . . ."])
        // Under the break: its own snares do the talking, this only gives them weight.
        .pat("C", &[". . . . C4v90 . . . . . . . C4v90 . . ."]);
    // Hats need a push into the tape, or only their first millisecond is loud.
    let hats = |lines: &[&str], seed: u64| {
        let s = drummer::play(lines, BPM, SWING, 0.0, seed).high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
        s.high_pass(700.0).peak_to(-1.0)
    };
    let low = hats(&["H g.o. g.o. g.o. g.o. | g.o. ggo. g.o. ggo. | o.x. ogx. o.x. ogx. | ogxg o... .... ...."], 5);
    // The roll comes with them. It is over when the robot says its name.
    let low = low.high_pass(4000.0).add(&drummer::roll(4, BPM), moves::seconds(8.0, BPM), -4.0);
    s.play("Hats low", low).bus(Drums).mix(-6.0, 0.0, 0.0, 0.0).pat("A", &["C4:64"]);
    // The open hat between the beats: it lifts the second half of a drop.
    let open = hats(
        &[
            "O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ....",
            "H x..g x..g x..g x..g | x..g x..g x..g x.og | x..g x..g x..g x..g | x..g x..g x... ....",
        ],
        6,
    );
    s.play("Hats", open)
        .bus(Drums)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("A", &[".:64 C4:64"])
        .pat("B", &["C4:64 C4:64"]);
    // A drummer beside the machine, on a worn record: four bars for the first drop and four for the kills. The numbers of a
    // pattern are pieces of the record, thirty-two of them.
    let beside = drummer::play(
        &[
            "K o..o ..o. ..o. .... | o..o ..o. ..o. ..o. | o..o ..o. ..o. .... | o..o ..o. .o.. .oo. \
             | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x... ....",
            "S .... X..g .g.. X..g | ..g. X..g .g.g X.g. | .... X..g .g.. X..g | ..g. X..g .... X... \
             | .... X..g .g.g X..o | ..g. X..g .g.g X.g. | .... X..g .g.g X..o | ..g. X..g .... ....",
            "H X.og x.og X.og x.og | X.og x.og X.og x.g. | X.og x.og X.og x.og | X.og x.og X.og x... \
             | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo .... ....",
            "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... ..x. \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
            "R .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X... x... x... x... | X... x... x... x... | X... x... x... x... | X... x... .... ....",
        ],
        BPM,
        SWING,
        0.0,
        9,
    );
    s.play("Drummer", drummer::worn(beside, 0.35).high_pass(130.0).peak_to(-1.0))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &["16:64"]);
    // Two bars of him by himself, cut into sixteenths.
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
    s.play("Break", alone.clone())
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(2.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        .pat(
            "A",
            &["0:16 | 16:8 4:4 28:4 | 0:4 4:4 0:2 4:2 12:4 | 16:4 20:4 .:8 \
               | 0:16 | 16:8 4:4 20:4 | 0:4 4:4 0:4 12:4 | 0:4 4:4 .:8"],
        );
    // Five fills by hand, each different: mostly toms, a few snares, one flam, and air between the strokes.
    let by_hand = |all: &[(f64, char, f64)], seed: u64| {
        let s = drummer::worn(drummer::fill(all, 8.0, BPM, seed), 0.3).high_pass(75.0).peak_to(0.0);
        s.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
    };
    let fills = [
        // Bar 12: he looks up.
        vec![
            (0.97, 'S', -14.0),
            (2.04, 'T', -6.0),
            (3.07, 'T', -9.0),
            (4.0, 'L', -3.0),
            (6.05, 'L', -5.0),
            (7.0, 'F', -1.0),
        ],
        // Bar 16: down the stairs to the breath before the kills, with a flam on the last beat.
        vec![
            (0.0, 'S', -1.0),
            (1.05, 'S', -12.0),
            (1.95, 'T', -2.0),
            (3.06, 'T', -7.0),
            (3.73, 'S', -10.0),
            (4.0, 'S', -0.5),
            (5.08, 'L', -5.0),
            (5.95, 'F', -6.0),
            (6.03, 'F', 0.0),
        ],
        // Bar 20: a gallop into the wall.
        vec![
            (0.0, 'T', -2.0),
            (2.05, 'T', -6.0),
            (3.02, 'T', -4.0),
            (3.97, 'L', -1.0),
            (6.06, 'L', -6.0),
            (6.95, 'F', 0.0),
        ],
        // Bar 28: the second half is all toms.
        vec![
            (0.0, 'S', -2.0),
            (1.9, 'S', -11.0),
            (3.03, 'T', -4.0),
            (4.0, 'L', -1.0),
            (5.55, 'T', -7.0),
            (6.04, 'L', -3.0),
            (7.05, 'F', -0.5),
        ],
        // Bar 32: into the last blow. The blows themselves are on the beats, he stays between them.
        vec![
            (0.0, 'S', -3.0),
            (2.04, 'T', -4.0),
            (3.05, 'L', -7.0),
            (4.0, 'S', -1.0),
            (5.08, 'L', -5.0),
            (5.93, 'F', -1.0),
        ],
    ];
    // They lie on one record that has room for eight, half a bar each. A piece of it is an eighth note.
    let half = moves::seconds(2.0, BPM);
    let record = fills.iter().enumerate().fold(Sound::silence(8.0 * half), |s, (i, f)| {
        let one = by_hand(f, 11 + i as u64).cut(0.0, half).fade_out(0.03);
        s.add(&one, i as f64 * half, 0.0)
    });
    s.play("Fills", record.cut(0.0, 8.0 * half))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-11.0)
        .cave(-21.0)
        .pat("A", &[".:56 0:8 .:56 4:8"])
        .pat("B", &[".:56 8:8"])
        .pat("C", &[".:56 12:8 .:56 16:8"]);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-2.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:15 | .:16 | .:16 | .:16 | C4! .:15 | .:16 | .:16 | .:16"])
        .pat("B", &["C4! .:15 | .:16 | C4! .:15 | .:16"])
        .pat("C", &["C4! .:47"])
        .pat("D", &["C4! .:15 | .:16 | .:16 | .:16 | C4v55 .:15 | .:16 | .:16 | .:16"]);

    // Bass ------------------------------------------------------------------------------------------------------------

    let line = |bars: &[&str], open: f64| riff::bass(&bars.join(" | "), BPM, SWING, open);
    let door =
        line(&[CALL, "F1!:4 .:12", CALL, "F1!:4 .:12"], 0.3).high_pass(80.0).low_pass(700.0).mono().peak_to(-1.0);
    s.play("Riff, door", door)
        .bus(Bass)
        .mix(-8.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:64"])
        .auto(inst(sampler::CUTOFF), &[(0, 260.0), (32, 520.0), (56, 1100.0)]);
    let drop = [
        CALL,
        HOME,
        CALL,
        "C2!:2 . B1:2 . Ab1!~:3 .:3 F1!' F2!' F1' Eb1'",
        CALL,
        HOME,
        "F1!:2 . F2!:2 . Ab1!:2 Gb1!:2 . F2!:2 . B1!:2",
        "C2!:2 . B1:2 . Ab1!:2 .:8",
    ];
    s.play("Riff", line(&drop, 1.0)).bus(Bass).room(-20.0).pat("A", &["C4:128"]).duck("Whip", -30.0, 5.0, 0.09);
    // Between the blows on one and three it runs on the spot.
    let kills = ["F1", "Gb1", "Ab1", "F1", "F1", "Gb1", "Ab1", "B1"].map(|n| spread(n, "*!:3 . *' *' *!' *'"));
    s.play("Riff, kills", line(&[&kills.join(" ")], 1.3))
        .bus(Bass)
        .room(-20.0)
        .pat("A", &["C4:64"])
        .duck("Whip", -30.0, 5.0, 0.09);
    // Straight between the kicks, for the second drop. It sounds an octave deeper than it is written.
    palette::bass::drive(&mut s, "Drive")
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &[&[
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' Ab2! Gb2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . Gb2v60' Gb2! Gb2v80' . F2v60' F2! F2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' Ab2! Gb2v80'",
                ". Ab2v60' Ab2! Ab2v80' . Ab2v60' Ab2! Ab2v80' . Gb2v60' Gb2! Gb2v80' . Gb2v60' Eb2! Eb2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' F2! F2v80' . F2v60' Ab2! Gb2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . Gb2v60' Gb2! Gb2v80' . F2v60' F2! F2v80'",
                ". F2v60' F2! F2v80' . F2v60' F2! F2v80' . Gb2v60' Gb2! Gb2v80' . Gb2v60' Gb2! Gb2v80'",
                ". Ab2v60' Ab2! Ab2v80' . Ab2v60' Ab2! Ab2v80' . B2nv60' B2n! B2nv80' . B2n! B2n! .",
            ]
            .join(" | ")],
        )
        .lock(
            inst(synth::CUTOFF),
            260.0,
            900.0,
            ".253 .253 .263 .485 | .253 .253 .263 .485 | .253 .253 .263 .485 | .253 .253 .363 .585 \
             | .253 .253 .263 .485 | .253 .253 .263 .485 | .364 .364 .475 .475 | .486 .486 .597 .88.",
        );
    // The chainsaw plays the hook, for the last four bars.
    voice::saw_riff(&mut s, "Saw riff")
        .mix(-9.0, 0.0, 0.0, 0.0)
        .set(inst(sampler::RESONANCE), 0.25)
        // The drive below it has the lows.
        .fx(Filter, &[("type", 2.0), ("cutoff", 160.0), ("resonance", 0.0)])
        .pat(
            "A",
            &[".:16 | .:16 | .:16 | .:16 | F1!:2 . F1:2 . Ab1:2 Gb1!:2 . F1:2 . B1n:2 | C2!:2 . B1n:2 . Ab1:2 Gb1!:2 . F1:2 . .:2 \
               | F1!:3 . F1!:3 . Gb1!:3 . Gb1!:3 . | Ab1!:3 . Ab1!:3 . B1n!:3 . B1n!:2 .:2"],
        )
        // For two bars it leads, then the hoover does, and it only carries.
        .auto(chan(strip::VOLUME), &[(0, -5.0), (95, -5.0), (96, -10.0)]);

    // The robot. It speaks twice --------------------------------------------------------------------------------------

    // Its name takes all of bar 8: "ultra" over the last of the riser, "qooked" on the third beat, where everything else stops.
    // The hall is cut off by the drop.
    s.play("Robot, name", voice::threat(&[41.0, 48.0, 53.0], 0.8, 1.592))
        .bus(Voice)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:16 | .:16 | .:16 | C4:16"]);
    s.play("Robot, praise", voice::say("well_done", &[41.0, 48.0, 53.0]))
        .bus(Voice)
        .mix(4.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:16 | C4:16 | .:16 | .:16"]);

    // Music -----------------------------------------------------------------------------------------------------------

    syn::bed(&mut s, "Drone", syn::drone(ROOT, 4, BPM)).mix(-12.0, 0.0, 0.0, 0.0).pat("A", &["C4:64"]);
    // Far behind everything: it is cold there.
    syn::pad_cold(&mut s, "Strings")
        .mix(-3.0, 0.0, 0.0, 0.0)
        .pat("A", &["C3,F3,Ab3:32 | Db3,Gb3,Bb3:16 C3,F3,Ab3:16 | C3,F3,Ab3:32 | Eb3,Ab3,C4:16 Db3,Gb3,B3n:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0), (127, 3000.0)])
        // Farther back than in the slow part: the lead has the same range.
        .auto(chan(strip::VOLUME), &[(0, -6.5)])
        .pat("B", &["C4,F4:24 C4,Eb4,Ab4:8 Bb3,Db4,Gb4:12 C4,F4:12 B3n,F4:4 .:4"])
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (32, 3000.0), (59, 6500.0)])
        .auto(chan(strip::VOLUME), &[(0, -3.0)]);
    // The hook over four bars: three beats for every note that had three sixteenths.
    syn::pad_dark(&mut s, "Pad")
        .duck("Robot, praise", -34.0, 3.0, 0.25)
        .mix(-12.0, 0.0, 0.0, 0.0)
        .pat("A", &["F2,C3,F3:12 F2,C3,F3:12 Ab2,Eb3,Ab3:8 Gb2,Db3,Gb3:12 F2,C3,F3:12 B2n,F3,B3n:4 .:4"])
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (32, 1500.0), (59, 5000.0)]);
    syn::choir(&mut s, "Choir")
        .duck("Robot, praise", -34.0, 3.0, 0.25)
        .mix(-17.0, 0.0, 0.0, 0.0)
        .cave(-4.0)
        .pat("A", &["F3:12 F3:12 Ab3:8 Gb3:12 F3:12 B3n:4 .:4"])
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (59, 7000.0)]);
    // The lead: strings, a motor and an amplifier that is too small. Four bars of the hook, then the same hook with the low
    // string running between its notes.
    let hook = [
        "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!:2",
        "C4!~:2 . B3:2 . Ab3!:2 Gb3!~:2 . F3!:3 .",
        "F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!~:2",
        "C4!~:2 . B3~:2 . Ab3!~_:6 .:4",
        "F3!:2 F2' F3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' B3!~:2",
        "C4!~:2 F2' B3!:2 F2' Ab3!~:2 Gb3!:2 F2' F3!:2 F2' F2' F2'",
        "F3!:2 F2' F4!~:2 F2' Ab3!~:2 Gb3!:2 F2' F4!~:2 F2' B3!~:2",
        "C4!~:2 F2' B3!:2 F2' Ab3!~_:6 .:4",
    ];
    s.play("Lead", riff::lead(&hook.join(" | "), BPM, SWING, 1.25))
        .bus(Synth)
        // It ends with its note, for the second drop needs only two bars of it.
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-17.0)
        .pat("A", &["C4:128"])
        // In the second drop it stands behind the chainsaw for two bars.
        .pat("B", &[".:64 C4:32 .:32"])
        .duck("Whip", -30.0, 4.0, 0.08);
    syn::stab_rave(&mut s, "Stab")
        .mix(-6.0, 0.0, 0.0, 0.0)
        .eq(-4.0, 0.0, 2.0)
        // It joins the hook in the second half of the first drop.
        .pat(
            "A",
            &[".:16 | .:16 | .:16 | .:16 | F3!:2 .:14 | C4!:2 .:14 | F3!:2 .:4 Ab3!:2 Gb3!:2 .:4 B3n!:2 | C4!:2 . B3n:2 . Ab3!:2 .:8"],
        )
        // The blows for the cuts.
        .pat("B", &["F3!:3 .:5 Gb3!:3 .:5 | Ab3!:3 .:5 F3!:3 .:5 | F3!:3 .:5 Gb3!:3 .:5 | Ab3!:3 .:5 B3n!:3 .:5"])
;
    syn::lead_hoover(&mut s, "Hoover").mix(-1.0, 0.0, 0.0, 0.0).pat(
        "A",
        &["F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:3 F3~:3 .:2 \
           | F3!:3 F3:3 Ab3!~:2 Gb3!~:3 F3~:3 B3n!~:2 | C4!~:3 B3n~:3 Ab3~:2 Gb3!~:4 F3~:3 . \
           | .:16 | .:16 \
           | F4!:4 F4!:4 Gb4!~:4 Gb4!:4 | Ab4!~:4 Ab4!:4 B4n!~:4 B4n!:3 ."],
    );

    // Effects ---------------------------------------------------------------------------------------------------------

    // What is heard once lies on one tape per section: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, moves::seconds(*beat, BPM), *by))
    };
    // What rises stops dead: before both drops there is a beat of silence.
    let up = |beats: f64, s: Sound| s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.012);
    s.kit("Clock", &[(A, palette::drums::tick()), (A, palette::drums::tick().speed(0.96))])
        .bus(Effects)
        .mix(-24.0, 0.0, 0.0, 0.0)
        .pat("A", &["A x... x... x... x..."]);
    let heat = tape(&[
        (8.0, -5.0, up(6.0, moves::riser(6.0, BPM))),
        (8.0, -1.0, up(6.0, voice::saw_rev(6.0, BPM, ROOT))),
        (8.0, -7.0, swell(6.0)),
    ]);
    s.play("Tape, heat", heat.high_pass(200.0).width(0.5)).bus(Effects).mix(-11.0, 0.0, 0.0, 0.0).pat("A", &["C4:64"]);
    let first = tape(&[
        (0.0, 0.0, moves::blast(ROOT, 2).high_pass(75.0)),
        (12.0, -4.0, voice::saw_gate("...x ..xo ..xo X-xx", BPM, 41.0)),
        (29.0, 0.0, voice::saw_rev(3.0, BPM, ROOT)),
        (28.0, -5.0, swell(4.0)),
    ]);
    s.play("Tape, drop", first).bus(Effects).mix(-4.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    // Time stands still: the tape stops, and what follows is as long as everything before was short.
    let groove = alone.add(&line(&[CALL, HOME], 1.0), 0.0, -2.0);
    let deep = |by: f64| riff::bell().speed(2f64.powf((by - 7.0) / 12.0)).space(&CAVE, 0.0);
    let late = drummer::whip().speed(0.5).space(&CAVE, -3.0);
    let slow = tape(&[
        (0.0, 0.0, kicks::boom(ROOT)),
        (0.0, -3.0, moves::stop(groove, 3.0, BPM)),
        (0.0, -9.0, moves::horn(ROOT, 6.0, BPM)),
        (3.0, -9.0, deep(0.0)),
        (6.0, -9.0, deep(3.0)),
        (8.0, -9.0, deep(1.0)),
        (11.0, -9.0, deep(0.0)),
        // The chainsaw idles at half speed.
        (2.0, -10.0, voice::saw_die(4.5).speed(0.5)),
        (3.0, -7.0, late.clone()),
        (9.0, -7.0, late),
        (9.0, -3.0, up(6.0, drummer::roll(6, BPM))),
        (8.0, -4.0, up(7.0, moves::climb(41.0, 7.0, BPM))),
        (8.0, -2.0, up(7.0, voice::saw_rev(7.0, BPM, ROOT))),
        (8.0, -6.0, swell(7.0)),
    ]);
    s.play("Tape, slow", up(15.0, slow))
        .duck("Robot, praise", -34.0, 3.0, 0.25)
        .bus(Effects)
        .mix(-7.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:64"]);
    s.play("Blast", moves::blast(ROOT, 2).high_pass(75.0))
        .bus(Effects)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:127"]);
    s.play("Bite", bite())
        .bus(Effects)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .cave(-14.0)
        .pat("A", &["C4! .:15 | .:16 | C4 .:15 | .:16"])
        .pat("B", &["C4! . . . . . . . C4 . . . . . . ."])
        .pat(
            "C",
            &["C4! .:15 | .:16 | C4 .:15 | .:16 | C4! .:15 | .:16 | Ab3! . . . Ab3 . . . Bb3! . . . Bb3 . . . | C4! . . . C4 . . . Db4! . . . Db4! . . ."],
        );
    let end = tape(&[
        (0.0, 0.0, moves::blast(ROOT, 3)),
        (0.0, 1.0, kicks::boom(ROOT)),
        (0.0, -8.0, moves::horn(ROOT, 6.0, BPM)),
        // It has run out after two and a half seconds, and the hall is what remains.
        (2.0, -10.0, voice::saw_die(2.55).add(&voice::saw_die(2.55).only_space(&CAVE), 0.0, -7.0)),
    ]);
    s.play("Tape, end", end).bus(Effects).mix(-3.0, 0.0, 0.0, 0.0).pat("A", &["C4! .:47"]);

    // Silence before both drops, a breath before the kills and before the last blow.
    s.desk.film = Some(Film {
        loud: (9, 20),
        ceiling: -1.0,
        hush: &[(8.5, 9.0), (16.9375, 17.0), (24.75, 25.0), (32.9375, 33.0)],
        // Here the guns and the chainsaw of the game have to be heard.
        shade: &[(9.25, 21.0, 3000.0, 0.8, -3.5), (25.25, 28.5, 3400.0, 0.8, -3.0), (28.5, 33.0, 3800.0, 0.7, -5.5)],
    });
    s.desk.strip(Kick).gain = -0.5;
    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Drums).air = 1.5;
    s.desk.strip(Bass).duck = 11.0;
    s.desk.strip(Bass).gain = 2.5;
    s.desk.strip(Synth).low_cut = 35.0;
    // The robot brings a sub of its own.
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Synth).width = 1.3;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.lows = -1.0;
    s.desk.sum.highs = 0.5;
    //                        kicks drums    bass   robot music    effects
    //                        hrt   whp      dor    nam   drn      clk
    //                        |thn  |hlo     |rif   |pra  |str     |heat
    //                        ||mch ||hat    ||kil        ||pad    ||drop
    //                        |||hrd|||drm   |||drv       |||chr   |||slow
    //                        ||||  ||||brk  ||||saw      ||||lea  ||||blast
    //                        ||||  |||||fil |||||        |||||stb |||||bite
    //                        ||||  ||||||crs|||||        ||||||hov||||||end
    s.scene("Raw", /*    */ "A---  -------  -----  --  A------  A------");
    s.scene("Heat", /*   */ "-A--  -A-----  A----  A-  -------  -A-----");
    s.scene("Drop one", /**/ "--A-  A-AA-AA  -A---  --  -A--AA-  --A--A-");
    s.scene("Kills", /*  */ "--B-  B--B-BB  --A--  --  -----B-  -----B-");
    s.scene("Slow", /*   */ "A---  -------  -----  -A  -BAA---  ---A---");
    s.scene("Drop two", /**/ "---A  C-B-ACD  ---AA  --  ----B-A  ----AC-");
    s.scene("Card", /*   */ "----  ------C  -----  --  -------  ------A");
    s.song(&[
        (Intro, "Raw", 4),
        (Build, "Heat", 4),
        (Drop, "Drop one", 8),
        (Main, "Kills", 4),
        (Breakdown, "Slow", 4),
        (Drop, "Drop two", 8),
        (Outro, "Card", 3),
    ]);
    s
}
