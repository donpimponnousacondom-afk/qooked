//! The score between two levels: 48 bars at 120 BPM, 96 seconds, round and round. A tired cook counts his plates to calm
//! electro, one of them slips and does not break, and everybody plays on.
//!
//! The hook is the count, on a dark pluck, with a plate put down for each note: one in the first bar, two in the second,
//! three, four, E G A B; then three, two, one on the way back. Its notes lie between the strokes of kick and snare. The second
//! time all four come in one bar, and somebody at the far end of the kitchen answers.
//! The motif of the soundtrack comes in the break, friendly at last: 1 1 b3 2 1 5 instead of 1 1 b3 b2 1 b5, and the strings
//! sing the way home, 5 4 b3 2 1. After the break the whole band asks and the strings answer.
//!
//!     bars  1- 8  plates     beat, bass, cold strings; he counts to four, and a whisper has a bar for itself: "well done"
//!     bars  9-16  shift      the count is a tune now, with answers; a drummer beside the machine, bells far away
//!     bars 17-24  lift       other chords, climbing: the strings have the tune, a chainsaw hums the roots behind a door
//!     bars 25-32  slip       no floor: the motor dies, the motif alone, then for two; in the middle of the answer a plate slips,
//!                            reels and lies still: "well done"
//!     bars 33-40  everybody  the motif in one voice, the answer in the other, hands on two and four; in bar 40 the chainsaw
//!                            plays the motif as it knows it, with b2 and b5
//!     bars 41-48  the pile   a straight kick for the first time; motif and count take turns, the tune of the strings climbs a
//!                            fourth higher than before, and the plates count to eight
use super::prelude::*;
use palette::{
    bass, drummer,
    drums::{self, strokes},
    kicks, moves, synth as syn, voice,
};

const BPM: f64 = 120.0;
/// Every second sixteenth is late: he is tired.
const SWING: f64 = 0.56;
/// E1, the root. The kick is tuned to it.
const ROOT: f64 = 28.0;

/// The round kick of the old machine at half its weight.
fn kick() -> Sound {
    let s = kicks::electro(ROOT).cut(0.0, 0.31).fade_out(0.13);
    s.lows(50.0, -3.5).eq(100.0, 0.9, 2.5).highs(3000.0, -2.0).peak_to(-1.0)
}

/// A snare that wakes nobody: a soft stroke on a deep drum, turned up, and two pairs of hands behind it. `n` is the stroke.
fn snare(n: usize) -> Sound {
    let one = |names: [&str; 3], by: usize| sound::take(names[(n + by) % 3]);
    let skin = one(["ghost_a", "ghost_b", "ghost_c"], 0).speed(0.8);
    let skin = skin.add(&one(["snare_b", "snare_c", "snare_a"], n / 3).speed(0.74), 0.0, -7.0).high_pass(130.0);
    let hands = one(["clap_b", "clap_c", "clap_a"], 0).pan(-0.5);
    let hands = hands.add(&one(["clap_c", "clap_a", "clap_b"], 0).pan(0.5), 0.009, -2.0);
    let hands = hands.high_pass(1200.0).low_pass(8000.0).peak_to(0.0);
    let skin = skin.peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(0.0);
    skin.add(&hands, 0.002, -10.5).eq(3400.0, 0.7, -2.0).cut(0.0, 0.3).fade_out(0.12).peak_to(-1.0)
}

/// One stroke on a cymbal in the next room.
fn crash() -> Sound {
    let s = sound::take("crash_b").add(&sound::take("ride"), 0.003, -3.0).high_pass(350.0).low_pass(9000.0);
    s.peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// Porcelain: a plate that somebody puts down. Its tones do not belong together, and after `long` seconds they are gone: on
/// a pile it is dull, by itself it rings. `n` is the plate, no two are alike.
fn plate(n: u64, long: f64) -> Sound {
    // Pitch, level, how long it rings compared to the others.
    const TONES: [(f64, f64, f64); 8] = [
        (0.44, 0.5, 0.4),
        (1.0, 0.8, 1.0),
        (2.31, 1.0, 0.9),
        (3.07, 0.6, 0.8),
        (4.12, 0.7, 0.6),
        (5.9, 0.5, 0.45),
        (7.3, 0.3, 0.3),
        (8.9, 0.2, 0.25),
    ];
    let mut rng = Rng::new(70 + n);
    let mut all: Vec<_> = TONES
        .iter()
        .map(|(by, level, ring)| {
            (Osc::default(), 930.0 * by * (1.0 + 0.05 * rng.white()), level * (0.7 + 0.3 * rng.unit()), ring * long)
        })
        .collect();
    let mut grain = Biquad::band(3400.0, 0.7);
    let late = 0.011 + 0.005 * rng.unit();
    let once = Sound::new(long + 0.05, |t| {
        let ring: f64 = all.iter_mut().map(|(o, hz, level, ring)| o.sine(*hz, 0.0) * *level * fall(t, *ring)).sum();
        (ring + 4.0 * grain.run(rng.white()) * fall(t, 0.012)) * rise(t, 0.0004)
    });
    // One side of its rim comes down first.
    let once = once.peak_to(0.0);
    let s = once.clone().add(&once.speed(1.03), late, -6.0);
    s.peak_to(0.0).drive(Shape::Tube, 5.0).low_pass(8500.0).peak_to(-1.0)
}

/// The plate that slipped: it falls, reels round and round on its rim, faster and flatter, and after `seconds` it lies still.
fn reel(seconds: f64) -> Sound {
    let mut rng = Rng::new(9);
    let rims: Vec<Sound> = (6..11).map(|n| plate(n, 0.5)).collect();
    let mut s = Sound::silence(seconds + 0.4).add(&rims[0], 0.0, 8.0).add(&rims[3], 0.1, 2.0);
    let (mut at, mut turn) = (0.27, 0);
    while at < seconds - 0.03 {
        let x = at / seconds;
        // Flat on the floor it cannot ring any more.
        let long = 0.5 - 0.42 * x;
        let rim = rims[turn % rims.len()].clone().cut(0.0, long).fade_out(0.8 * long);
        s = s.add(&rim.pan(0.75 * (1.1 * turn as f64).sin()), at, -2.0 * x + rng.white());
        // From three turns in a second to thirty.
        at += 0.3 * 0.11f64.powf(x);
        turn += 1;
    }
    s.add(&plate(3, 0.2), seconds, 2.0).high_pass(300.0).peak_to(-1.0)
}

/// One stroke on the cymbal backwards: it ends exactly on the beat.
fn swell(beats: f64) -> Sound {
    let all = moves::seconds(beats, BPM);
    let back = sound::take("crash_a").cut(0.0, all.min(2.6)).reverse();
    let start = (all - back.seconds()).max(0.0);
    let s = Sound::silence(start).add(&back, start, 0.0).high_pass(500.0);
    s.map(|t, x| x.map(|v| v * (t / all).powi(2))).cut(0.0, all).fade_out(0.004).peak_to(-1.0)
}

pub fn song() -> Score {
    let mut s = Score::new("Well Done", "Electro", BPM, "E", Scale::Minor, (SWING * 1000.0) as u16);

    // Drums -----------------------------------------------------------------------------------------------------------

    s.kit("Kick", &[(K, kick())])
        .pat(
            "A",
            &["K X... ...x ..x. .... | X... ...x ..x. ...o | X... ...x ..x. .... | X... ...x ..x. .o.. \
               | X... ...x ..x. .... | X... ...x ..x. ...o | X..x ...x ..x. .... | X... ...x .... ...."],
        )
        // It grows a little from part to part, until the door of the oven falls shut.
        .auto(chan(strip::VOLUME), &[(0, -1.2)])
        .pat(
            "B",
            &["K X... ...x ..x. .... | X..o ...x ..x. ...o | X... ...x ..x. .... | X... ...x ..x. .ox. \
               | X... ...x ..x. .... | X..o ...x ..x. ...o | X... ...x ..x. ..x. | X... ...x .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -0.8)])
        // Under the climbing chords it hardly moves.
        .pat(
            "C",
            &["K X... ...x X... .... | X... ...x X... ..o. | X... ...x X... .... | X... ...x X... ..xo \
               | X... ...x X... .... | X... ...x X... ..o. | X... ...x X... .... | X... ...x .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -0.4)])
        // Between the notes of the motif.
        .pat(
            "D",
            &["K X... ...x ..x. .... | X... ...x ..x. ..x. | X... ...x ..x. ...o | X... ...x ..x. ..xo \
               | X... ...x ..x. .... | X... ...x ..x. ..x. | X... ...x X... ..x. | X... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, 0.4)])
        // Straight, for the first time: now he dances. Two and four belong to the snare.
        .pat(
            "E",
            &["K X... x... X... x... | X... x... X... x..o | X... x... X... x... | X... x... X... x.x. \
               | X... x... X... x... | X... x... X... x..o | X... x... X... x... | X... x... .... ...."],
        );
    // Four strokes on one record, half a second each: 0, 8, 16 and 24 are where they begin. It drags a little.
    let takes = (0..4).fold(Sound::silence(2.0), |s, n| s.add(&snare(n), 0.5 * n as f64, 0.0));
    let two = ". . . . 0!>10:3 .:5 8!>10:3 . | . . . . 16!>10:3 .:5 24!>10:3 .";
    s.play("Snare", takes)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .mix(-1.5, 0.0, 0.0, 0.0)
        .room(-12.0)
        .plate(-20.0)
        .pat("A", &[two])
        .human(2, 5)
        // The last beat of bar 24 belongs to the fill.
        .pat("B", &[&format!("{two} | {two} | {two} | . . . . 0!>10:3 .:5 8!>10:3 . | . . . . 16!>10:3 .:9")])
        .human(2, 5)
        // Against the straight kick.
        .pat("C", &[two])
        .auto(chan(strip::VOLUME), &[(0, -0.5)])
        .human(2, 5);
    drums::hats(&mut s, "Hats", drums::hat_dark, drums::hat_open)
        .mix(0.5, 0.1, 0.0, 0.0)
        // Only what is above the snare: it has to stay soft.
        .fx(Filter, &[("type", 2.0), ("cutoff", 5000.0), ("resonance", 0.0)])
        .set(inst(sampler::DECAY), 0.28)
        .pat(
            "A",
            &[&strokes(
                "g.g. g.xg g.o. g.xg | g.g. ..x. g.og g.O. | g.g. ..x. ..og g.xg | g.g. ..x. ..o. g.xo \
                 | O... .... ..o. g.xg | g.g. ..x. ..og g.O. | g.g. ..xg g.o. ogxg | g.g. o.xo g.x. ....",
            )],
        )
        .auto(chan(strip::VOLUME), &[(0, 2.0)])
        // Open between the beats, and longer from bar to bar.
        .pat(
            "B",
            &[&strokes(
                "o.O. x.Og o.O. x.O. | o.O. x.Og o.Og x.O. | o.O. x.Og o.O. x.O. | o.O. x.Og o.O. xgOg \
                 | o.O. x.Og o.O. x.O. | o.O. x.Og o.Og x.O. | o.O. x.Og o.O. x.O. | o.O. x.O. .... ....",
            )],
        )
        .auto(inst(sampler::DECAY), &[(0, 0.12), (112, 0.45)])
        .pat(
            "C",
            &[&strokes(
                "x.Og xgO. xgOg x.Oo | x.Og xgO. xoOg xgO. | x.Og xgO. xgOg x.Oo | xgOg xgO. xoOg xg2g \
                 | x.Og xgO. xgOg x.Oo | x.Og xgO. xoOg xgO. | x.Og xgO. xgOg x.Oo | xgOg xgO. x... ....",
            )],
        )
        .auto(inst(sampler::DECAY), &[(0, 0.22), (112, 0.4)])
        // Between the kicks that go straight.
        .pat(
            "D",
            &[&strokes(
                "x.O. xgOg x.O. xgO. | x.O. xgOg x.Oo xgO. | x.O. xgOg x.O. xgO. | x.O. xgOg x.Oo x2O. \
                 | x.O. xgOg x.O. xgO. | x.O. xgOg x.Oo xgO. | x.O. xgOg x.O. xgOg | x.O. xgO. .... ....",
            )],
        )
        .auto(inst(sampler::DECAY), &[(0, 0.25), (112, 0.5)]);
    // The drummer beside the machine, on a worn record. He knows that it is late.
    let beside = |lines: &[&str], seed: u64| {
        let s = drummer::worn(drummer::play(lines, BPM, SWING, -1.0, seed), 0.3);
        s.high_pass(150.0).peak_to(-1.0)
    };
    let soft = beside(
        &[
            "K o... ...g ..o. .... | o..g ...g ..o. ...g | o... ...g ..o. .... | o... ...g ..o. .go. \
             | o... ...g ..o. .... | o..g ...g ..o. ...g | o... ...g ..o. ..o. | o... ...g .... ....",
            "S .... o..g .g.. o..g | .... o..g .g.g o... | .... o..g .g.. o.gg | .... o.g. .g.. o..g \
             | .... o..g .g.. o..g | .... o..g .g.g o... | .... o..g .g.. o.gg | .... o..g .... ....",
            "H o.g. o.go o.g. o.g. | o.g. o.go o.gg o.g. | o.g. o.go o.g. o.g. | o.g. o.go o.gg o... \
             | o.g. o.go o.g. o.g. | o.g. o.go o.gg o.g. | o.g. o.go o.g. o.g. | o.g. o.go .... ....",
            "O .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ..g. \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
        ],
        3,
    );
    let full = beside(
        &[
            "K o..o ...o ..o. .... | o... ...o ..o. ..o. | o..o ...o ..o. .... | o... .o.. ..o. ..o. \
             | o..o ...o ..o. .... | o... ...o ..o. ..o. | o..o ...o ..o. ...o | o... ...o .... ....",
            "S .... x..g .g.g x..g | ..g. x..g .g.. x.g. | .... x..g .g.g x..o | ..g. x.g. .g.. x.gg \
             | .... x..g .g.g x..g | ..g. x..g .g.. x.g. | .... x..g .g.g x..o | ..g. x..g .... ....",
            "R x.g. o.g. x.g. o.g. | x.g. o.gg x.g. o.g. | x.g. o.g. x.g. o.g. | x.g. o.gg x.g. o... \
             | x.g. o.g. x.g. o.g. | x.g. o.gg x.g. o.g. | x.g. o.g. x.g. o.g. | x.g. o.g. .... ....",
            "O .... .... .... .... | .... .... .... ..o. | .... .... .... .... | .... .... .... ..o. \
             | .... .... .... .... | .... .... .... ..o. | .... .... .... .... | .... .... .... ....",
        ],
        8,
    );
    for (name, record, by) in [("Drummer, soft", soft, -1.0), ("Drummer", full, 1.0)] {
        s.play(name, record).bus(Drums).mix(by, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    }
    // Five fills by hand, half a bar each, none like the other: a few toms, a few strokes on the edge, and air.
    let fills: [&[(f64, char, f64)]; 5] = [
        // Bar 8: he clears his throat.
        &[(1.03, 'S', -15.0), (2.05, 'S', -12.0), (3.04, 'T', -9.0), (5.55, 'T', -12.0), (6.05, 'L', -7.0)],
        // Bar 16: up the stairs into the lift.
        &[
            (0.0, 'L', -6.0),
            (1.55, 'L', -11.0),
            (2.06, 'T', -7.0),
            (3.05, 'S', -10.0),
            (5.05, 'S', -12.0),
            (6.0, 'S', -5.0),
            (7.06, 'S', -9.0),
        ],
        // Bar 24: down the stairs, alone.
        &[
            (0.0, 'S', 0.0),
            (1.06, 'S', -9.0),
            (2.0, 'T', 0.0),
            (3.07, 'T', -5.0),
            (4.02, 'L', 0.0),
            (5.6, 'L', -6.0),
            (6.1, 'F', 0.0),
        ],
        // Bar 40: he does not know what to say about the solo.
        &[(3.06, 'S', -13.0), (5.55, 'T', -9.0), (7.05, 'L', -3.0)],
        // Bar 48: back to the first plate.
        &[
            (0.0, 'S', -6.0),
            (1.52, 'S', -13.0),
            (2.05, 'T', -7.0),
            (3.04, 'S', -9.0),
            (5.03, 'T', -6.0),
            (6.05, 'L', -4.0),
            (7.1, 'L', -10.0),
        ],
    ];
    let half = moves::seconds(2.0, BPM);
    let record = fills.iter().enumerate().fold(Sound::silence(8.0 * half), |s, (i, f)| {
        let one = drummer::worn(drummer::fill(f, 8.0, BPM, 21 + i as u64), 0.25).high_pass(70.0).peak_to(-1.0);
        s.add(&one.cut(0.0, half).fade_out(0.05), i as f64 * half, 0.0)
    });
    // A number is an eighth of a bar of that record.
    s.play("Fills", record.cut(0.0, 8.0 * half))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(6.0, 0.0, 0.0, 0.0)
        .room(-10.0)
        .cave(-18.0)
        .pat("A", &[".:120 0:8"])
        .pat("B", &[".:120 4:8"])
        .pat("C", &[".:120 8:8"])
        .pat("D", &[".:120 12:8"])
        .pat("E", &[".:120 16:8"]);
    s.play("Crash", crash()).bus(Effects).mix(-3.0, 0.0, 0.0, 0.0).cave(-16.0).pat("A", &["C4 .:127"]);
    // The whole kitchen claps along, at the end.
    s.play("Hands", drummer::claps())
        .bus(Drums)
        .mix(-8.5, 0.0, 0.0, 0.0)
        .pat("A", &[". . . . C4 . . . . . . . C4 . . ."])
        .human(3, 6)
        .pat(
            "B",
            &[". . . . C4 . . . . . . . C4 . . . | . . . . C4 . . . . . . . C4 . . C4v70 \
               | . . . . C4 . . . . . . . C4 . . . | . . . . C4 . . C4v70 . . C4v80 . C4 . . ."],
        )
        .human(3, 6);
    // Now and then a stroke flies off into the cave.
    s.play("Snare, far", snare(1).high_pass(250.0).only_space(&CAVE).cut(0.0, 3.0).fade_out(1.5).peak_to(-1.0))
        .bus(Drums)
        .mix(-13.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:60 C4:68"])
        .pat("B", &[".:28 C4:36 .:28 C4:36"]);
    // He counts: one, two, three, four, and back.
    let pile: Vec<_> = (1..=5).map(|n| (Z, plate(n, 0.16))).collect();
    s.kit("Plates", &pile)
        .bus(Effects)
        .mix(-2.5, 0.35, 0.0, 0.0)
        .room(-12.0)
        .cave(-20.0)
        .pat(
            "A",
            &["Z ..X. .... .... .... | ..X. .x.. .... .... | ..X. .x.. x... .... | ..X. .x.. x..x .... \
               | .... .... .... .... | ..X. .x.. x... .... | ..X. .x.. .... .... | ..X. .... .... ...."],
        )
        .human(8, 8)
        // Four at a time, and once five.
        .pat(
            "B",
            &["Z ..X. .x.. x..x .... | .... .... .... .... | ..X. .x.. x..x .... | .... .... .... .... \
               | ..X. .x.. x..x ..X. | .... .... .... .... | ..X. .x.. x..x .... | ..X. .... .... ...."],
        )
        .human(8, 8)
        // With the motif.
        .pat(
            "C",
            &["Z X..o ..x. X..o ..x. | .... .... .... .... | X..o ..x. X..o ..x. | .... .... .... .... \
               | X..o ..x. X..o ..x. | .... .... .... .... | .... .... .... .... | .... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -4.5)])
        .human(8, 8)
        // And on, to eight.
        .pat(
            "D",
            &["Z X... .... .... .... | X.x. .... .... .... | X.x. x... .... .... | X.x. x.x. .... .... \
               | X.x. x.x. x... .... | X.x. x.x. x.x. .... | X.x. x.x. x.x. x... | X.x. x.x. x.x. x.X."],
        )
        .auto(chan(strip::VOLUME), &[(0, -3.5)])
        .human(8, 8);

    // The whisper. It speaks twice ------------------------------------------------------------------------------------

    s.play("Whisper", voice::whisper("well_done"))
        .bus(Voice)
        .mix(5.0, 0.0, 0.0, 0.0)
        // After "four" it has a bar for itself.
        .pat("A", &[".:65 C4:16 .:47"])
        // The plate lies still, and nothing else is there.
        .pat("B", &[".:115 C4:13"])
        .auto(chan(strip::VOLUME), &[(0, -3.5)]);

    // Bass ------------------------------------------------------------------------------------------------------------

    // Eight bars of climbing chords from two bars that take turns: `*` is the root, `^` a note far above it, and the last two
    // steps lead to the next chord.
    let climb = |shapes: [&str; 2]| {
        let first = [("A2", "A3", "E3"), ("B2", "A3", "F#3"), ("C3", "G3", "B2"), ("D3", "A3", "A2")];
        let then = [("A2", "A3", "E3"), ("B2", "A3", "F#3"), ("C3", "G3", "G2")];
        let play = |(i, (root, far, to)): (usize, (&str, &str, &str))| {
            format!("{} {to}:2 | ", shapes[i % 2].replace('*', root).replace('^', far))
        };
        let bars: String = first.into_iter().chain(then).enumerate().map(play).collect();
        bars + ". . D3!:2 . D3' . . .:8"
    };
    // It rests while the kick begins, pushes darkly under the first note of the count, barks behind the last one, and walks to the
    // next chord.
    bass::electro(&mut s, "Electro")
        .mix(-6.0, 0.0, 0.0, 0.0)
        .duck("Snare", -30.0, 4.0, 0.09)
        .pat(
            "A",
            &[". . E2:2 .:5 E2' . . . D2' E2!:2 | . . C3:2 .:5 C3' . . . D3' B2!:2 \
               | . . A2:2 .:5 A2' . . . G2' A2!:2 | . . G2:2 .:5 G2' . . . D3' B2!:2 \
               | . . E2:2 .:5 E2' . . . D2' E2!:2 | . . C3:2 .:5 C3' . . . D3' B2!:2 \
               | . . A2:2 .:5 A2' . . . G2' A2!:2 | . . F#2:2 .:5 F#2' . . . A2' F#2!:2"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 280.0), (127, 400.0)])
        .pat(
            "B",
            &[". . E2:2 . . E2' . . B2' . . . D3' E3!:2 | . . C3:2 . . C3' . . G2' . . . C3' B2!:2 \
               | . . A2:2 . . A2' . . E3' . . . D3' A2!:2 | . . G2:2 . . G2' . . D3' . . . B2' D2!:2 \
               | . . E2:2 . . E2' . . B2' . . . D3' E3:2 | . . C3:2 . . C3' . . E3' . . . D3' B2!:2 \
               | . . A2:2 . . A2' . . E3' . . . A2' G2!:2 | . . F#2:2 . . F#2' . . A2' .:6"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 340.0), (127, 600.0)])
        .pat("C", &[&climb([". . *!:2 . *' . . . *' . *v70' . *'", ". . *!:2 . *' . . . *v70' *' . . ^'"])])
        .auto(inst(synth::CUTOFF), &[(0, 420.0), (120, 900.0)])
        // It plays the motif with everybody and walks under the answer.
        .pat(
            "D",
            &["E2!:3 E2 . . G2 . F#2!:2 . E2 . . B2!:2 | . . C3:2 . . C3' . . G2' . . . E3' D3!:2 \
               | E2!:3 E2 . . G2 . F#2!:2 . E2 . . B2!:2 | . . G2:2 . . G2' . . D3' . . . D3' D2!:2 \
               | E2!:3 E2 . . G2 . F#2!:2 . E2 . . B2!:2 | . . C3:2 . . C3' . . E3' . . . D3' B2!:2 \
               | . . A2!:2 . . A2' . . E3' . . . A2' G2:2 | .:16"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 540.0), (127, 760.0)])
        // The same way up, between four straight kicks, with a jump in every beat.
        .pat(
            "E",
            &[&climb([
                ". *v60' *!:2 . *v70' ^' . . *v60' *!:2 . ^v80'",
                ". *v60' *:2 . ^v80' *' . . *v60' *!' *v70' . ^'",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, 520.0), (120, 840.0)]);
    // The chainsaw behind a door: it hums the roots, and later the motif.
    voice::saw_riff(&mut s, "Saw")
        .mix(-5.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .fx(Filter, &[("type", 2.0), ("cutoff", 160.0), ("resonance", 0.0)])
        .duck("Snare", -30.0, 4.0, 0.09)
        .pat(
            "A",
            &["A1:6 . . A1':2 . . . . . . | B1:6 . . B1':2 . . . . . . | C2:6 . . C2':2 . . . . . . | D2:6 . . D2':2 . . . . . . \
               | A1:6 . . A1':2 . . . . . . | B1:6 . . B1':2 . . . . . . | C2:6 . . C2':2 . . . . . . | D2:7 .:9"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 350.0), (112, 1100.0)])
        .pat(
            "B",
            &["E1!:2 . E1:2 . G1:2 F#1!:2 . E1:2 . B1:2 | .:16 | E1!:2 . E1:2 . G1:2 F#1!:2 . E1:2 . B1:2 | .:16 \
               | E1!:2 . E1:2 . G1:2 F#1!:2 . E1:2 . B1:2 | .:16 | .:16 | E1!:2 . E1:2 . G1!:2 F1n!:2 . E1:2 . Bb1n!~:2"],
        )
        // In bar 40 somebody opens the door, and it plays the motif as it knows it, with b2 and b5, while the others clap.
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (111, 1100.0), (112, 2600.0)])
        .auto(chan(strip::VOLUME), &[(0, -6.0), (111, -6.0), (112, 3.0)]);

    // Music -----------------------------------------------------------------------------------------------------------

    syn::pluck_dark(&mut s, "Pluck")
        .mix(4.0, -0.1, 0.0, 0.0)
        .room(-15.0)
        .cave(-17.0)
        .pat(
            "A",
            &[". . E3!:2 .:12 | . . E3!:2 . G3!:2 .:9 | . . E3!:2 . G3:2 . A3!:2 .:6 | . . E3!:2 . G3:2 . A3:2 . B3!:2 .:3 \
               | .:16 | . . B3!:2 . A3:2 . G3!:2 .:6 | . . B3!:2 . A3!:2 .:9 | . . F#3!:2 .:12"],
        )
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 1700.0), (127, 2300.0)])
        // The echo keeps quiet while he counts, or one would be two. It has "four" and the last note.
        .fx_auto(0, "mix", &[(0, 0.06), (56, 0.06), (58, 0.4), (63, 0.35), (68, 0.1), (111, 0.06), (113, 0.45), (127, 0.45)])
        .fx_auto(0, "feedback", &[(0, 0.4), (110, 0.4), (113, 0.65), (127, 0.65)])
        // All four in one bar: now the count is a tune, and somebody answers it.
        .pat(
            "B",
            &[". . E3!:2 . G3:2 . A3:2 . B3!:2 .:3 | .:16 | . . E3!:2 . G3:2 . A3:2 . B3!:2 .:3 | .:16 \
               | . . E3!:2 . G3:2 . A3:2 . B3:2 . D4!:2 | .:16 | . . E3!:2 . G3:2 . A3:2 . B3!:2 .:3 | . . F#3!:4 .:10"],
        )
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 2300.0), (127, 3200.0)])
        .fx_auto(0, "mix", &[(0, 0.1), (110, 0.1), (113, 0.4), (127, 0.4)])
        // Below the tune of the strings it goes on counting, and then it runs.
        .pat(
            "C",
            &[". . E3!:2 . A3:2 . B3:2 . C4!:2 .:3 | . . F#3!:2 . A3:2 . B3:2 . D4!:2 .:3 \
               | . . G3!:2 . B3:2 . C4:2 . E4!:2 .:3 | . . A3!:2 . D4:2 . E4:2 . F#4!:2 .:3 \
               | A2v80' . E3v60' A3v90' . E3v55' C4v80' . B3v90' . E3v60' A3v80' . E3v55' B3v85' . \
               | B2v80' . F#3v60' A3v90' . F#3v55' D4v80' . B3v90' . F#3v60' A3v80' . F#3v55' B3v85' . \
               | C3v80' . G3v60' B3v90' . G3v55' E4v80' . D4v90' . G3v60' B3v80' . G3v55' D4v85' . \
               | D3v80' . A3v60' B3v90' . A3v55' F#3v80' . .:8"],
        )
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (64, 1300.0), (112, 2600.0)])
        .auto(chan(strip::VOLUME), &[(0, -1.0), (63, -1.0), (64, -3.0)])
        // The friendly motif, for the first time, alone, and once more for two.
        .pat("D", &[".:16 | .:16 | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | .:16 | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | .:16 | .:16 | .:16"])
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 1700.0), (80, 2800.0)])
        // It asks, the strings answer.
        .pat(
            "E",
            &["E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | .:16 | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | .:16 \
               | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | .:16 | C4!:2 . B3:2 . A3:2 G3!:2 . A3:2 . B3!:2 | .:16"],
        )
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 2800.0), (127, 3600.0)])
        // The motif, and between it the count, up the chords.
        .pat(
            "F",
            &["E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | . . F#3!:2 . A3:2 . B3:2 . D4!:2 .:3 \
               | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | . . A3!:2 . B3:2 . D4:2 . F#4!:2 .:3 \
               | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | . . F#3!:2 . A3:2 . B3:2 . D4:2 . E4!:2 \
               | E3!:2 . E3 . . G3:2 F#3!:2 . E3 . . B3!:2 | A3!:2 . F#3:2 . D3:2 .:8"],
        )
        .human(4, 8)
        .auto(inst(sampler::CUTOFF), &[(0, 3200.0), (96, 4200.0), (127, 1900.0)]);
    // Somebody at the far end of the kitchen.
    syn::pluck_dark(&mut s, "Pluck, far")
        .mix(-1.0, 0.25, 0.0, 0.0)
        .room(-14.0)
        .cave(-6.0)
        // He answers the count.
        .pat(
            "A",
            &[".:16 | . . D4!:4 . . B3:4 .:4 | .:16 | . . A3!:2 . G3:2 . E3!:4 .:4 \
               | .:16 | . . D4!:2 . B3:2 . D4:2 . E4!:4 . | .:16 | .:16"],
        )
        .human(6, 8)
        .auto(chan(strip::VOLUME), &[(0, 1.5)])
        // A third above the motif.
        .pat("B", &[".:16 | .:16 | .:16 | .:16 | G3!:2 . G3 . . B3:2 A3!:2 . G3 . . D4!:2 | .:16 | .:16 | .:16"])
        .human(6, 8)
        // An octave above it, and with the strings when they answer.
        .pat(
            "C",
            &[".:16 | B3!:2 . A3:2 . G3:2 F#3!:2 . E3:2 .:3 | .:16 | B3!:2 . A3:2 . G3:2 A3!:2 . B3:2 .:3 \
               | E4!:2 . E4 . . G4:2 F#4!:2 . E4 . . B4!:2 | D4!:2 . B3:2 . A3:2 G3!:2 . E3:2 .:3 | .:16 | .:16"],
        )
        .human(6, 8)
        .pat("D", &[".:16 | .:16 | .:16 | .:16 | E4!:2 . E4 . . G4:2 F#4!:2 . E4 . . B4!:2 | .:16 | E4!:2 . E4 . . G4:2 F#4!:2 . E4 . . B4!:2 | .:16"])
        .human(6, 8);
    // Cold strings, far behind him.
    syn::pad_cold(&mut s, "Strings")
        .mix(-7.5, 0.0, 0.0, 0.0)
        .plate(-13.0)
        .cave(-14.0)
        .duck("Whisper", -34.0, 3.0, 0.25)
        .pat(
            "A",
            &["E3,B3,D4,F#4:16 | E3,B3,D4,G4:16 | E3,B3,C4,G4:16 | D3,B3,D4,A4:16 \
               | D3,B3,F#4,B4:16 | E3,B3,D4,G4:16 | E3,B3,C4,E4:16 | D3,A3,D4,F#4:16"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 1200.0), (56, 1500.0), (64, 3200.0), (127, 2200.0)])
        .pat(
            "B",
            &["E3,G3,B3,C4:16 | D3,F#3,A3,B3:16 | E3,G3,B3,D4:16 | D3,F#3,A3,B3:16 \
               | E3,G3,B3,C4:16 | D3,F#3,A3,D4:16 | E3,G3,B3,D4:16 | D3,F#3,A3,D4:8 .:8"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (112, 3000.0)])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        // When the plate slips, they stop.
        .pat("C", &["E3,B3,D4,G4:32 | C3,E3,B3,D4:32 | C3,E3,A3,B3:16 D3,A3,D4,F#4:8 .:8 | .:32"])
        .auto(inst(sampler::CUTOFF), &[(0, 3200.0), (24, 700.0), (56, 1000.0), (88, 5000.0)])
        .auto(chan(strip::VOLUME), &[(0, -8.0), (32, -11.0), (64, -11.0), (88, -6.0)])
        // Only under the answers.
        .pat(
            "D",
            &[".:16 | E3,G3,B3,C4:15 . | .:16 | D3,G3,B3:8 D3,F#3,A3:7 . \
               | .:16 | E3,G3,B3,C4:15 . | E3,A3,C4:15 . | .:16"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 2800.0), (127, 4500.0)])
        .auto(chan(strip::VOLUME), &[(0, -10.0)])
        .pat(
            "E",
            &["C3,E3,B3,E4:16 | D3,F#3,A3,B3:16 | C3,E3,B3,D4:16 | D3,F#3,A3,D4:16 \
               | C3,E3,B3,E4:16 | D3,F#3,A3,D4:16 | C3,E3,B3,D4:16 | D3,F#3,A3,D4:16"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 3500.0), (112, 5500.0), (127, 2500.0)])
        .auto(chan(strip::VOLUME), &[(0, -9.5)]);
    // One string more, and it sings.
    syn::pad_cold(&mut s, "Strings, tune")
        .mix(-0.5, 0.1, 0.0, 0.0)
        .plate(-12.0)
        .cave(-12.0)
        .set(inst(sampler::ATTACK), 0.09)
        .set(inst(sampler::RELEASE), 0.6)
        .set(inst(sampler::CUTOFF), 5500.0)
        .duck("Snare", -30.0, 3.0, 0.09)
        .pat(
            "A",
            &["B4:10 C5:2 B4:4 | A4:10 B4:2 A4:4 | G4:8 A4:4 G4:4 | F#4:12 E4:4 \
               | E4:4 A4:4 C5:6 B4:2 | B4:10 A4:2 F#4:4 | G4:6 E4:6 B4:4 | A4:8 .:8"],
        )
        .auto(chan(strip::VOLUME), &[(0, 1.0)])
        // The answer to the motif is the way home of the soundtrack: 5 4 b3 2 1. The second time the plate comes between.
        .pat("B", &[".:16 | .:16 | .:16 | B4:3 A4:3 G4:2 F#4:3 E4:5 | .:16 | B4:3 A4:3 G4:2 .:8 | .:16 | .:16"])
        .auto(inst(sampler::ATTACK), &[(0, 0.05)])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        .pat(
            "C",
            &[".:16 | B4:3 A4:3 G4:2 F#4:3 E4:4 . | .:16 | B4:3 A4:3 G4:2 A4:3 B4:4 . \
               | .:16 | D5:3 B4:3 A4:2 G4:3 E4:4 . | C5:3 B4:3 A4:2 G4:3 A4:3 B4:2 | .:16"],
        )
        .auto(inst(sampler::ATTACK), &[(0, 0.015)])
        .auto(chan(strip::VOLUME), &[(0, 3.0)])
        // The tune once more, and the second time it begins a fourth higher.
        .pat(
            "D",
            &["B4:10 C5:2 B4:4 | A4:10 B4:2 A4:4 | G4:8 A4:4 G4:4 | F#4:8 A4:4 D5:4 \
               | E5:10 F#5:2 E5:4 | D5:10 E5:2 D5:4 | C5:6 B4:6 G4:4 | A4:8 F#4:8"],
        );
    syn::choir(&mut s, "Choir")
        .duck("Whisper", -34.0, 3.0, 0.25)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .cave(-8.0)
        .pat("A", &[".:32 E3:32 | A3:16 D3:8 .:40"])
        .pat("B", &["A3:16 | B3:16 | E3:16 | D3:16 | A3:16 | B3:16 | E3:16 | D3:12 .:4"]);
    // Far away, one now and then.
    syn::bells_far(&mut s, "Bells")
        .pat("A", &[".:24 E5v80:40 .:24 B4v70:40"])
        .pat("B", &[".:8 B4:24 E5v80:48 .:48"])
        .pat("C", &["E5v80:64 B4v70:64"]);

    // Effects ---------------------------------------------------------------------------------------------------------

    // What is heard once lies on one tape: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, moves::seconds(*beat, BPM), *by))
    };
    let slip = tape(&[
        // The shift is over: he switches the chainsaw off.
        (0.0, -13.0, voice::saw_die(2.6)),
        // It comes down in the middle of bar 30 and lies still on the one of bar 32.
        (22.0, 0.0, reel(moves::seconds(6.0, BPM))),
    ]);
    s.play("Tape, slip", slip).bus(Effects).mix(-1.0, 0.0, 0.0, 0.0).room(-12.0).cave(-14.0).pat("A", &["C4:128"]);
    s.play("Swell", swell(4.0)).bus(Effects).mix(-7.0, 0.0, 0.0, 0.0).pat("A", &[".:112 C4:16"]);
    // The door of the oven falls shut, and everybody is in.
    s.play("Door", palette::metal::oven_door().high_pass(90.0).peak_to(-1.0))
        .bus(Effects)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4 .:127"]);

    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Drums).air = 1.0;
    s.desk.strip(Synth).gain = -1.5;
    s.desk.strip(Synth).width = 1.3;
    s.desk.strip(Synth).duck = 2.5;
    s.desk.sum.clip = 4.0;
    s.desk.sum.lows = 0.6;
    //                         drums      v bass music      fx
    //                         kck        w ele  plu        slip
    //                         |snr       h |saw |far       |swell
    //                         ||hat      i ||   ||str      ||door
    //                         |||sft     s ||   |||tun     |||
    //                         ||||ful    p ||   ||||cho    |||
    //                         |||||fil   e ||   |||||bel   |||
    //                         ||||||crs  r ||   ||||||     |||
    //                         |||||||hnd   ||   ||||||     |||
    //                         ||||||||far  ||   ||||||     |||
    //                         |||||||||plt ||   ||||||     |||
    s.scene("Plates", /*   */ "AAA--AA--A  A A-   A-A---     ---");
    s.scene("Shift", /*    */ "BAAA-BA-AB  - B-   BAA--A     -A-");
    s.scene("Lift", /*     */ "CBBA-CA-B-  - CA   C-BA--     ---");
    s.scene("Slip", /*     */ "------A---  B --   DBCBAB     A--");
    s.scene("Everybody", /**/ "DAC-ADAAAC  - DB   ECDC-C     --A");
    s.scene("The pile", /* */ "ECD-AEABBD  - EA   FDEDB-     -A-");
    s.song(&[
        (Intro, "Plates", 8),
        (Main, "Shift", 8),
        (Build, "Lift", 8),
        (Breakdown, "Slip", 8),
        (Drop, "Everybody", 8),
        (Drop, "The pile", 8),
    ]);
    s
}
