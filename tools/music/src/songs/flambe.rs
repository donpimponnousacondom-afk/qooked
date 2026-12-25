//! Flambé: 104 bars at 168 BPM in A# Phrygian, two minutes and a half, round and round. Hardcore with a drummer who is as
//! fast as the machine.
//!
//! The hook is the name of the song, short and long, three sixteenths and five: flam-BÉ. The robot says it into a hole, and
//! from then on a hoover sings it on the same two notes. There is no bass: the kick has a tail that sings, and it plays the
//! bass line itself. The motif of the soundtrack, 1 1 b3 b2 1 b5, is what that kick has to say when it is alone, and at
//! double speed it is the second tune, for a lead that is half a guitar.
//!
//!     bars   1-  8  spark       kick and drummer at full speed; twice he stops for a hoover far away; then the name
//!     bars   9- 24  drop one    the hook, then the drummer beside it, then other chords and higher; a mob shouts "fire"
//!     bars  25- 32  duel        the kick by itself against the drummer, a bar each, half a bar, a beat, together
//!     bars  33- 48  burn        the motif at double speed over roots that climb; gas catches fire, and from there the
//!                               hoover howls for a bar and the whole band answers with the slow motif, higher every time
//!     bars  49- 64  hook two    hoover and lead take turns, two bars each; at the end the whole band hammers the name
//!     bars  65- 72  embers      no drums: strings and bells sing the hook at half speed; a match; "fire"
//!     bars  73- 88  last drop   the hook, and above it the tune of the embers; the kick climbs into the same hook, which is
//!                               now doubled an octave higher
//!     bars  89- 96  duel two    kick, drummer, hoover and chainsaw, half a bar each, then all of them; the name again
//!     bars  97-104  finale      the hook in two octaves, the motif in its gaps; "fire", and the snare is twice as fast; a
//!                               chainsaw revs into bar 1
use super::prelude::*;
use crate::dsp::SR;
use palette::{drummer, kicks, metal, moves, riff, synth as syn, voice};
use sound::Speech;

const BPM: f64 = 168.0;
/// Bb1, the root. The kick is tuned to it, and every blow.
const ROOT: f64 = 34.0;

// The kick, which is the bass as well -----------------------------------------------------------------------------------

/// The notes that it can sing.
const SUNG: [(&str, f64); 8] = [
    ("E1", 28.0),
    ("F1", 29.0),
    ("Gb1", 30.0),
    ("Ab1", 32.0),
    ("Bb1", ROOT),
    ("B1", 35.0),
    ("Db2", 37.0),
    ("Eb2", 39.0),
];
/// The place of one kick on the record, in seconds: a beat.
const PLACE: f64 = 0.36;

/// One kick for every note, three times over: from a full throat, with its mouth half shut, and short.
fn throat() -> Sound {
    let mut rng = Rng::new(3);
    let click = Sound::new(0.02, |t| rng.white() * fall(t, 0.018)).high_pass(5500.0).peak_to(0.0);
    let one = |note: f64, how: usize| {
        let s = match how {
            0 => kicks::gabber(note),
            // Under a tune: a softer knock, and then only what lies below 200 Hz sings on.
            1 => {
                let s = kicks::gabber(note);
                let top = s.clone().high_pass(200.0).map(|t, x| x.map(|v| v * fall((t - 0.05).max(0.0), 0.42)));
                s.low_pass(200.0).add(&top, 0.0, -3.0)
            }
            _ => kicks::gabber_short(note),
        };
        // The blow in front, the song behind it: the tail gives way, so that the next blow has room.
        let s = s.map(|t, x| x.map(|v| v * (1.0 - 0.45 * rise(t - 0.07, 0.22)))).lows(58.0, 1.5).eq(900.0, 0.5, -3.0);
        s.peak_to(0.0).add(&click, 0.0, -4.0).peak_to(0.0).drive(Shape::Tanh, 2.0).peak_to(-1.0)
    };
    (0..24).fold(Sound::silence(32.0 * PLACE), |s, i| s.add(&one(SUNG[i % 8].1, i / 8), i as f64 * PLACE, 0.0))
}

/// A line for the kick, as the track that plays the record reads it. A word is a note and its length in sixteenths, a beat
/// if there is none. `!` is the full throat, `'` the short one, and without a mark it leaves room for the hoover.
fn sing(bars: &[&str]) -> String {
    let word = |w: &str| {
        let Some(i) = SUNG.iter().position(|(n, _)| w.starts_with(n)) else { return w.to_string() };
        let rest = &w[SUNG[i].0.len()..];
        let (how, rest) = match rest.chars().next() {
            Some('!') => (0, &rest[1..]),
            Some('\'') => (16, &rest[1..]),
            _ => (8, rest),
        };
        format!("{}{}{rest}", i + how, if rest.contains(':') { "" } else { ":4" })
    };
    bars.join(" | ").split_whitespace().map(word).collect::<Vec<_>>().join(" ")
}

// Voices ----------------------------------------------------------------------------------------------------------------

/// Behind the end of a word there is nothing.
const NEVER: f64 = 1e6;
/// From the start of the name to its first vowel, which belongs on the beat.
const PICKUP: f64 = 0.13;

/// The robot says the name of the song on two notes, three sixteenths and five. The last of the five is silent.
fn name() -> Sound {
    let v = Speech::of("flambe");
    let second = PICKUP + moves::seconds(0.75, BPM);
    let end = second + moves::seconds(1.0, BPM);
    let at = sound::path(vec![
        (0.0, 0.0),
        (PICKUP, 0.13),
        (second - 0.12, 0.29),
        (second - 0.04, 0.41),
        (second, 0.47),
        (end, 0.90),
        (end, NEVER),
    ]);
    let tune = |t: f64| 3.0 * rise(t - second + 0.06, 0.06) - 1.5 * rise(t - end + 0.15, 0.15);
    let notes = [46.0, 53.0, 58.0];
    // A large one in front, a crowd at the walls, and an amplifier for both.
    let front = voice::front(&v, &notes, end, &at, tune).peak_to(0.0);
    let behind = voice::crowd(&v, &notes, end, 0.3, &at, tune).high_pass(300.0);
    let words = front.add(&behind, 0.0, -8.0).peak_to(0.0);
    let words = words.high_pass(80.0).lows(260.0, 3.0).eq(750.0, 0.6, -4.0).eq(2400.0, 0.7, 5.0).highs(5500.0, -2.0);
    let words = words.peak_to(0.0).squash(Squash { threshold: -16.0, ratio: 4.0, attack: 0.006, release: 0.07 });
    let words = words.peak_to(0.0).drive(Shape::Tube, 8.0).peak_to(0.0);
    let hall = words.clone().only_space(&CAVE).high_pass(200.0).peak_to(0.0);
    let mut o = Osc::default();
    let sub = Sound::new(end, |t| o.sine(hz(ROOT + tune(t)), 0.0) * rise(t - 0.08, 0.03) * rise(end - t, 0.05));
    let sub = sub.drive(Shape::Tube, 5.0).low_pass(160.0).peak_to(0.0);
    let s = words.add(&hall, 0.0, -13.0).add(&sub, 0.0, -7.0).peak_to(0.0);
    s.drive(Shape::Tanh, 3.0).cut(0.0, end + 0.02).fade_out(0.012).peak_to(-1.0)
}

/// A mob shouts "fire": many mouths, none on the note of the next one, and a wall that throws it back.
fn shout() -> Sound {
    let v = Speech::of("fire");
    let (seconds, at) = v.held(0.8);
    let falls = |t: f64| 2.5 * rise(t, 0.07) - 6.0 * rise(t - 0.22, 0.45);
    let mob = voice::crowd(&v, &[46.0, 51.0, 56.0, 58.0, 63.0], seconds, 2.2, &at, falls).high_pass(220.0);
    let front = voice::front(&v, &[46.0, 53.0, 58.0], seconds, &at, falls).peak_to(0.0);
    let s = front.add(&mob, 0.0, 1.0).eq(900.0, 0.7, 3.0).eq(2600.0, 0.7, 5.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -18.0, ratio: 5.0, attack: 0.004, release: 0.06 }).peak_to(0.0);
    s.drive(Shape::Clip, 9.0).high_pass(140.0).low_pass(9000.0).peak_to(0.0).space(&PLATE, -13.0).peak_to(-1.0)
}

// What burns and what breaks --------------------------------------------------------------------------------------------

/// A match on its box, very close: once in vain, then the head jumps over the grit and catches, flares up and settles.
fn matchstick() -> Sound {
    let mut rng = Rng::new(9);
    let (mut turn, mut ridge) = (0.0, 0.0);
    // How hard it is pressed. The harder, the faster the ridges go by.
    let press = |t: f64| 0.4 * rise(t, 0.01) * rise(0.10 - t, 0.04) + rise(t - 0.23, 0.02) * rise(0.44 - t, 0.03);
    let scratch = Sound::stereo(0.5, |t| {
        turn += (170.0 + 420.0 * press(t)) / SR;
        if turn >= 1.0 {
            (turn, ridge) = (turn - 1.0, 0.35 + 0.65 * rng.unit());
        }
        let x = ridge * fall(turn, 1.6) * press(t);
        [rng.white() * x, rng.white() * x]
    });
    let scratch = scratch.high_pass(1500.0).eq(3600.0, 0.8, 7.0).peak_to(0.0).drive(Shape::Tube, 6.0).peak_to(0.0);
    let (mut slow, mut flutter) = (Svf::default(), Rng::new(4));
    let flare = Sound::stereo(1.3, |t| {
        let wind = 1.0 + 9.0 * slow.run(flutter.white(), 22.0, 0.7)[0];
        let level = rise(t, 0.012) * (0.75 * fall(t, 0.5) + 0.25 * fall(t, 1.6)) * wind.max(0.15);
        let spark = if flutter.unit() < 0.0009 * fall(t, 0.8) { 5.0 * flutter.white() } else { 0.0 };
        [rng.white() * level + spark, rng.white() * level + spark]
    });
    let deep = flare.clone().low_pass(220.0).peak_to(0.0);
    let flare = flare.high_pass(500.0).low_pass(8500.0).eq(1200.0, 0.6, 4.0).peak_to(0.0).add(&deep, 0.0, -6.0);
    scratch.add(&flare.peak_to(0.0), 0.42, 0.0).peak_to(-1.0)
}

/// What is left of a fire, very close: small dry cracks, and no two alike.
fn glow(seconds: f64) -> Sound {
    let mut rng = Rng::new(12);
    let (mut s, mut at) = (Sound::silence(seconds), 0.1);
    while at < seconds - 0.1 {
        let force = rng.unit();
        let mut grain = Rng::new(40 + (at * 1000.0) as u64);
        let crack = Sound::new(0.03, |t| grain.white() * fall(t, 0.003 + 0.007 * force));
        let crack = crack.high_pass(1200.0 + 3000.0 * rng.unit()).peak_to(0.0).pan(1.6 * rng.unit() - 0.8);
        s = s.add(&crack, at, -20.0 * (1.0 - force));
        at += 0.02 - 0.15 * (1.0 - rng.unit()).ln();
    }
    s.peak_to(-1.0)
}

/// Every crash of the song: bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(260.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Iron on iron, with a bite of the chainsaw in it.
fn bite() -> Sound {
    let iron = sound::take("anvil").add(&sound::take("brake"), 0.0, -1.0).add(&sound::take("china"), 0.0, -8.0);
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
    let mut s = Score::new("Flambé", "Hardcore", BPM, "A#", Scale::Phrygian, 500);
    let bars = |all: &[&str]| all.join(" | ");

    // The kick -------------------------------------------------------------------------------------------------------------

    // The motif of the soundtrack at double speed: half a bar of blows, and the hoover or the drummer goes with them.
    let run = "Bb1':1.5 Bb1':1.5 Db2':1 B1':1.5 Bb1':1.5 E1':1";
    let with_run = |start: &str| format!("{start} {run}");
    s.play("Kick", throat())
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.005)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-15.0)
        // Spark: it stays on the root and falls home through b3 and b2.
        .pat(
            "A",
            &[&sing(&[
                "Bb1! Bb1! Bb1! Bb1!",
                "Bb1! Bb1! Bb1! Db2!:2 B1!:2",
                "Bb1! Bb1! Gb1! Gb1!",
                "Ab1! Ab1! B1! Db2!:2 B1!:2",
                "Bb1! Bb1! Bb1! Bb1!",
                "Bb1! Bb1! Bb1! Db2!:2 Eb2!:2",
                "Gb1! Gb1! Ab1! B1!",
                "Bb1! .:12",
            ])],
        )
        // Drop one: half open under the hoover, and with a full throat where the hoover takes a breath.
        .pat(
            "B",
            &[&sing(&[
                "Bb1 Bb1 Bb1 Bb1",
                "Bb1 Bb1 Bb1 Db2!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1",
                &with_run("Ab1 Bb1"),
                "Bb1 Bb1 Bb1 Bb1",
                "Bb1 Bb1 Bb1 Db2!:2 B1!:2",
                "Gb1 Gb1 Ab1 Ab1",
                "B1 Bb1 .:8",
            ])],
        )
        // The same tune over other roots.
        .pat(
            "C",
            &[&sing(&[
                "Bb1 Bb1 Bb1 Bb1",
                "Gb1 Gb1 Gb1 Ab1!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1",
                &with_run("Ab1 Ab1"),
                "Gb1 Gb1 Gb1 Gb1!:2 Gb1!:2",
                "Ab1 Ab1 Ab1 Ab1!:2 B1!:2",
                "B1 B1 Db2 Db2!:2 Db2!:2",
                "E1! Bb1! .:8",
            ])],
        )
        // Duel: the motif, and the way home.
        .pat(
            "D",
            &[&sing(&[
                "Bb1!:3 Bb1!:3 Db2!:2 B1!:3 Bb1!:3 E1!:2",
                ".:16",
                "F1!:3 E1!:3 Db2!:2 B1!:3 Bb1!:5",
                ".:16",
                "Bb1!:3 Bb1!:3 Db2!:2 .:8",
                "B1!:3 Bb1!:3 E1!:2 .:8",
                "Bb1! .:4 Gb1! .:4",
                &format!("{run} .:8"),
            ])],
        )
        // Burn: the roots climb, a bar and its echo each.
        .pat(
            "E",
            &[&sing(&[
                "Gb1 Gb1 Gb1 Gb1!",
                "Gb1 Gb1 Gb1 Gb1!:2 Gb1!:2",
                "Ab1 Ab1 Ab1 Ab1!",
                "Ab1 Ab1 Ab1 Ab1!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1!",
                "Bb1 Bb1 Bb1 Db2!:2 Bb1!:2",
                "B1 B1 B1 B1!:2 B1!:2",
                "Db2! B1! .:8",
            ])],
        )
        // Under the howls it goes straight on; every second bar it is the motif, climbing with the roots.
        .pat(
            "F",
            &[&sing(&[
                "Gb1 Gb1 Gb1 Gb1",
                "Gb1:3 Gb1:3 Bb1!:2 Ab1:3 Gb1:3 B1!:2",
                "Ab1 Ab1 Ab1 Ab1",
                "Ab1:3 Ab1:3 B1!:2 Bb1:3 Ab1:3 Db2!:2",
                "Bb1 Bb1 Bb1 Bb1",
                "Bb1:3 Bb1:3 Db2!:2 B1:3 Bb1:3 E1!:2",
                "B1 B1 Db2 Db2",
                "Eb2! Db2! F1!:3 F1!:3 .:2",
            ])],
        )
        // Hook two: more blows between the beats, then the name itself, the first syllable with its mouth half shut.
        .pat(
            "G",
            &[&sing(&[
                "Bb1 Bb1 Bb1 Bb1",
                "Bb1 Bb1 Bb1:2 Bb1!:2 Db2!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1",
                &with_run("Ab1 Bb1"),
                "Gb1 Gb1 Gb1 Gb1",
                "Db2 Db2 Db2:2 Db2!:2 Db2!:2 B1!:2",
                "Gb1 Gb1 Ab1 Ab1",
                "B1 Bb1 .:8",
            ])],
        )
        .pat(
            "H",
            &[&sing(&[
                "Gb1 Gb1 Gb1 Gb1!:2 Gb1!:2",
                "Ab1 Ab1 Ab1 Ab1!:2 Ab1!:2",
                "B1 B1 B1 B1!:2 B1!:2",
                "Db2 Db2 Db2 Db2!:2 B1!:2",
                "Bb1:3 Db2!:5 Bb1:3 B1!:5",
                "Bb1:3 F1!:5 F1':1.5 F1':1.5 Gb1':1 Ab1':1.5 B1':1.5 Db2':1",
                "Bb1:3 Db2!:5 Bb1:3 Eb2!:5",
                "Db2:3 Bb1!:5 .:8",
            ])],
        )
        // Last drop: under the hook lie the roots of the embers.
        .pat(
            "I",
            &[&sing(&[
                "Gb1 Gb1 Gb1 Gb1!:2 Gb1!:2",
                "Ab1 Ab1 Ab1:2 Ab1!:2 Ab1!:2 Gb1!:2",
                "F1 F1 F1 F1!:2 F1!:2",
                &with_run("F1 F1"),
                "Gb1 Gb1 Gb1 Gb1!:2 Gb1!:2",
                "B1 B1 B1:2 B1!:2 Db2!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1!:2 Bb1!:2",
                // No hole this time: it climbs into the second half.
                "B1 Bb1 Bb1':2 B1':2 Db2':2 Eb2':2",
            ])],
        )
        .pat(
            "J",
            &[&sing(&[
                "Bb1 Bb1 Bb1!:2 Bb1!:2 Bb1",
                "Gb1 Gb1 Gb1!:2 Gb1!:2 Ab1!:2 B1!:2",
                "Bb1 Bb1 Bb1!:2 Bb1!:2 Bb1",
                &with_run("Ab1 Ab1"),
                "Gb1 Gb1 Gb1!:2 Gb1!:2 Gb1",
                "Ab1 Ab1 Ab1!:2 Ab1!:2 Ab1!:2 B1!:2",
                "B1 B1!:2 B1!:2 Db2 Db2!:2 Db2!:2",
                "E1! Bb1! .:8",
            ])],
        )
        // Duel two.
        .pat(
            "K",
            &[&sing(&[
                &format!("{run} .:8"),
                ".:16",
                "F1':1.5 E1':1.5 Db2':1 B1':1.5 Bb1':2.5 .:8",
                ".:16",
                "Bb1! .:12",
                "Gb1!:2 Gb1!:2 .:12",
                "Bb1!:3 Bb1!:3 Db2!:2 B1!:3 Bb1!:3 E1!:2",
                "Bb1! .:12",
            ])],
        )
        // Finale.
        .pat(
            "L",
            &[&sing(&[
                "Bb1 Bb1 Bb1 Bb1!:2 Bb1!:2",
                "Gb1 Gb1 Gb1 Ab1!:2 B1!:2",
                "Bb1 Bb1 Bb1 Bb1!:2 Bb1!:2",
                &with_run("Ab1 Ab1"),
                "Gb1 Gb1 Gb1 Gb1",
                "Ab1 Ab1 Ab1 Ab1",
                "B1 B1 Db2 Db2",
                "Eb2! F1! .:8",
            ])],
        );

    // Drums ----------------------------------------------------------------------------------------------------------------

    let half = moves::seconds(2.0, BPM);
    // The snare of the two and the four, in four takes that are nearly the same.
    let takes = [1.0, 0.985, 1.01, 0.975].map(|by| drummer::whip().speed(by));
    let whip = (0..4).fold(Sound::silence(4.0 * PLACE), |s, i| s.add(&takes[i], i as f64 * PLACE, 0.0));
    let (back, also, stop) = (".:4 0!:4 .:4 8!:4", ".:4 16!:4 .:4 24!:4", ".:4 16!:4 .:8");
    let spoken = ".:3 0!:8 8!:5";
    let double = ".:2 0!:2 .:2 8v100:2 .:2 16!:2 .:2 24v100:2";
    s.play("Whip", whip.cut(0.0, 4.0 * PLACE))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.01)
        .mix(-3.5, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        .pat("A", &[&bars(&[back, also, back, also, back, also, back, stop])])
        // It rests while the kick runs.
        .pat("B", &[&bars(&[back, also, back, ".:4 16!:12", back, also, back, stop])])
        // While the band hammers the name it stands on the second syllable.
        .pat("C", &[&bars(&[back, also, back, also, spoken, ".:3 16!:13", spoken, ".:3 16!:13"])])
        // In the end it is twice as fast.
        .pat("D", &[&bars(&[back, also, back, ".:4 16!:12", double, double, double, ".:2 0!:2 .:12"])]);
    let (hands, last) = (".:4 0:8 0!:4", ".:4 0:12");
    s.play("Claps", drummer::claps())
        .bus(Drums)
        .mix(-7.0, 0.0, 0.0, 0.0)
        .room(-12.0)
        .pat("A", &[&bars(&[hands, hands, hands, hands, hands, hands, hands, last])]);
    // Hats need a push into the tape, or only their first millisecond is loud. Four bars that are shut, four that open.
    let hats = drummer::play(
        &[
            "H x.og X.og x.og X.gg | x.og X.og xgog X.og | x.og X.og x.og X.gg | x.og Xgog x.og Xgoo \
             | x..g x..g x..g x.g. | x..g x.g. x..g x..g | x..g x..g x..g x.g. | x..g x.g. x.gg x...",
            "O .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..X.",
        ],
        BPM,
        0.5,
        0.0,
        5,
    );
    let hats = hats.high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 4.0).high_pass(700.0).peak_to(-1.0);
    s.play("Hats", hats)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(-2.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &["16:64 16:56 .:8"])
        .pat("C", &["0:64 16:56 .:8"])
        // Embers: somebody keeps time, hardly there, and comes nearer.
        .pat("D", &[".:64 0v11:16 4v16:16 8v22:16 .:16"]);
    // A knife on the sharpening steel, in the rhythm of the motif: it keeps the time where nobody touches a hat.
    let steel = metal::whet(0.05);
    let knives = Sound::silence(2.0 * PLACE).add(&steel, 0.0, 0.0).add(&steel.clone().speed(1.07), PLACE, -1.0);
    let (soft, hard) = ("0v90:3 16v50:3 0v80:2 16v90:3 0v50:3 16v40:2", "0!:3 16v80:3 0!:2 16!:3 0v80:3 16v60:2");
    s.play("Knives", knives.cut(0.0, 2.0 * PLACE))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(-9.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        .pat("A", &[&bars(&[soft, soft, soft, soft, hard, hard, hard, "0!:3 16v80:3 0!:2 .:8"])])
        // Second duel: under the hoover and the chainsaw.
        .pat(
            "B",
            &[&bars(&[".:16", hard, ".:16", hard, ".:8 0!:3 16v80:3 0!:2", ".:8 16!:3 0v80:3 16!:2", ".:16", ".:16"])],
        );
    // The drummer, on a worn record of sixteen bars with four things that he can do. A piece of it is half a bar.
    let beside = drummer::play(
        &[
            // Beside the machine | punk: the ride and the crash instead of the hat | busy hands | a snare after every kick.
            "K x..o ..x. ...o ..x. | x..o ..x. .o.. ..x. | x..o ..x. ...o ..x. | x..o ..x. .o.. x.x. \
             | X... ..X. x... ..X. | X... ..X. x.x. ..X. | X... ..X. x... ..X. | X... ..X. x.x. x.X. \
             | x..x ..x. ..x. ..x. | x..x ..x. .x.. ..x. | x..x ..x. ..x. ..x. | x..x .xx. .x.. x.x. \
             | X... x... X... x... | X... x... X... x.x. | X... x... X... x... | X... x... X.x. x.x.",
            "S .g.. x.g. .g.g x..g | .g.g x..g ..gg x.gg | .g.. x.g. .g.g x..g | ..gg x.g. .ggg x.go \
             | .... X..g .g.. X..g | .... X..g .... X.gg | .... X..g .g.. X..g | .... X..g ..g. X.oo \
             | .g.g X.gg .gog X.gg | .gog X.g. ggog X.gg | .g.g X.gg .gog X.gg | .gog X.gg g.og XoXo \
             | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..xg | ..X. ..x. ..X. ..x. | ..X. ..xg ..X. .xXx",
            "H x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o. \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ....",
            "R .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X.o. X.o. X.o. X.o. | X.o. X.o. X.o. X.o. | X.o. X.o. X.o. X.o. | X.o. X.o. X.o. X...",
            "Y .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | x... o... x... o... | x... o... x... o... | x... o... x... o... | x... o... x... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | x... .... o... .... | o... .... o... .... | x... .... o... .... | o... .... o... ....",
        ],
        BPM,
        0.5,
        0.0,
        9,
    );
    // Where the tune lies, from 250 to 2000 Hz, he makes room.
    s.play("Drummer", drummer::worn(beside, 0.35).high_pass(130.0).eq(700.0, 0.45, -5.0).peak_to(-1.0))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(4.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &["8:64 8:56 .:8"])
        .pat("C", &["16:64 16:32 17:8 16:8 .:16"])
        .pat("D", &["8:64 24:56 .:8"])
        // A new tune has four bars to itself before he joins in.
        .pat("E", &[".:64 0:56 .:8"])
        .pat("F", &[".:64 8:56 .:8"]);
    // Him alone, for the first bars: four bars of a break, whose pieces are eighths.
    let alone = drummer::play(
        &[
            "K X..x ..X. ..x. .... | X..x ..X. .x.. ..x. | X..x ..X. ..x. ..x. | X..x .xX. .x.. x.x.",
            "S .g.. X..g .g.g X..g | .g.. X..g .gog X.gg | .g.g X.g. .g.g X..g | .gg. X.gg ..og X.Xx",
            "H X.o. x.o. X.o. x.o. | X.o. x.o. X.o. x... | X.o. x.o. X.o. x.o. | X.o. x.o. X.o. ....",
            "O .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... .... ....",
            "R x.x. x.x. x.x. x.x. | x.x. x.x. x.x. x.x. | x.x. x.x. x.x. x.x. | x.x. x.x. x.x. ....",
        ],
        BPM,
        0.5,
        1.0,
        2,
    );
    s.play("Break", drummer::worn(alone, 0.45).high_pass(120.0).peak_to(-1.0))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.012)
        .mix(4.0, 0.0, 0.0, 0.0)
        .room(-14.0)
        // Every second bar he breaks off for half a bar: twice the hoover calls there from far away, once he plays a fill.
        .pat("A", &["0:16 | 8:8 .:8 | 16:16 | 24:8 .:8 | 0:16 | 24:8 .:8 | 0:4 2:4 8:4 14:4 | .:16"])
        // Cut to pieces, between the blows of the last drop, and with room for the tune.
        .pat("B", &["0:16 | 8:8 2:4 14:4 | 16:16 | 24:8 .:8 | 0:16 | 8:8 10:4 14:4 | 16:8 2:4 6:4 | 0:4 2:4 .:8"])
        .auto(chan(strip::EQ_MID), &[(0, -5.0)])
        .auto(chan(strip::VOLUME), &[(0, 3.0)]);
    // The duel, stroke by stroke. Every place is a sixteenth from the beginning of the eight bars.
    let solo = drummer::fill(
        &[
            // The first answer is the motif as well, in accents of the snare and a few toms.
            (16.0, 'S', 0.0),
            (17.05, 'S', -13.0),
            (18.0, 'S', -10.0),
            (19.0, 'S', -1.0),
            (20.04, 'S', -14.0),
            (21.0, 'S', -9.0),
            (22.0, 'T', 0.0),
            (23.04, 'S', -11.0),
            (24.0, 'S', -0.5),
            (25.05, 'S', -13.0),
            (26.0, 'T', -8.0),
            (27.0, 'L', 0.0),
            (28.05, 'S', -12.0),
            (29.0, 'L', -7.0),
            (30.0, 'F', 0.5),
            // Triplets down the toms.
            (48.0, 'S', 0.0),
            (49.33, 'T', -4.0),
            (50.67, 'T', -7.0),
            (52.0, 'T', -1.0),
            (53.36, 'L', -6.0),
            (54.67, 'T', -5.0),
            (56.0, 'L', -0.5),
            (57.35, 'L', -7.0),
            (58.67, 'F', -5.0),
            (60.0, 'F', 0.0),
            (61.33, 'S', -8.0),
            (62.67, 'S', -3.0),
            // Half a bar: feet and hands in pairs.
            (72.0, 'S', 0.0),
            (72.98, 'K', -3.0),
            (74.0, 'K', -1.0),
            (75.0, 'S', -5.0),
            (75.96, 'S', -1.0),
            (77.0, 'K', -4.0),
            (78.0, 'T', -1.0),
            (79.0, 'L', -3.0),
            // Three flams and a hole.
            (87.7, 'S', -9.0),
            (88.0, 'S', 0.0),
            (90.7, 'T', -9.0),
            (91.0, 'S', -1.0),
            (93.7, 'L', -8.0),
            (94.0, 'F', 0.5),
            // A beat each.
            (100.0, 'S', -6.0),
            (101.0, 'S', -4.0),
            (102.0, 'S', -2.0),
            (103.0, 'S', 0.0),
            (108.0, 'T', -1.0),
            (109.0, 'T', -5.0),
            (110.0, 'L', -1.0),
            (111.0, 'F', 0.0),
            // Together with the kick.
            (112.0, 'S', 0.0),
            (113.5, 'S', -2.0),
            (115.0, 'T', -1.0),
            (116.0, 'S', 0.0),
            (117.5, 'L', -2.0),
            (119.0, 'F', 0.0),
        ],
        128.0,
        BPM,
        31,
    );
    let round_two = drummer::fill(
        &[
            (8.0, 'S', 0.0),
            (9.0, 'S', -8.0),
            (9.5, 'S', -6.0),
            (10.0, 'T', -1.0),
            (11.0, 'S', -3.0),
            (12.0, 'L', -1.0),
            (13.0, 'T', -6.0),
            (14.0, 'L', -3.0),
            (15.0, 'F', 0.0),
            // While the others have the word his feet keep the time.
            (16.0, 'K', -4.0),
            (20.0, 'K', -6.0),
            (22.0, 'H', -2.0),
            (24.0, 'K', -4.0),
            (28.0, 'K', -6.0),
            (30.0, 'H', -1.0),
            (40.0, 'T', 0.0),
            (40.67, 'T', -5.0),
            (41.33, 'T', -3.0),
            (42.0, 'S', 0.0),
            (43.0, 'S', -9.0),
            (44.0, 'L', 0.0),
            (44.67, 'L', -5.0),
            (45.33, 'L', -3.0),
            (46.0, 'S', 0.0),
            (47.0, 'K', -3.0),
            (48.0, 'K', -4.0),
            (52.0, 'K', -6.0),
            (54.0, 'H', -2.0),
            (56.0, 'K', -4.0),
            (60.0, 'K', -5.0),
            (62.0, 'K', -7.0),
            (63.0, 'S', -5.0),
            (68.0, 'S', 0.0),
            (69.0, 'S', -7.0),
            (70.0, 'S', -3.0),
            (71.0, 'S', -1.0),
            (84.0, 'T', 0.0),
            (85.0, 'L', -4.0),
            (86.0, 'L', -1.0),
            (87.0, 'F', 0.0),
            (96.0, 'S', 0.0),
            (97.0, 'S', -10.0),
            (98.0, 'S', -8.0),
            (99.0, 'S', 0.0),
            (100.0, 'S', -10.0),
            (101.0, 'S', -7.0),
            (102.0, 'T', 0.0),
            (103.0, 'S', -9.0),
            (104.0, 'S', 0.0),
            (105.0, 'S', -10.0),
            (106.0, 'S', -6.0),
            (107.0, 'L', 0.0),
            (108.0, 'S', -8.0),
            (109.0, 'L', -5.0),
            (110.0, 'F', 0.0),
        ],
        128.0,
        BPM,
        32,
    );
    let hot = |s: Sound| {
        let s = drummer::worn(s, 0.3).high_pass(75.0).peak_to(0.0).eq(2600.0, 0.8, 3.0).peak_to(0.0);
        s.drive(Shape::Tanh, 4.5).peak_to(-1.0)
    };
    let both = Sound::silence(16.0 * half * 2.0);
    let both = both.add(&hot(solo), 0.0, 0.0).add(&hot(round_two), 16.0 * half, 0.0).cut(0.0, 32.0 * half);
    s.play("Solo", both)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(6.0, 0.0, 0.0, 0.0)
        .room(-9.0)
        .cave(-16.0)
        .pat("A", &["0:128"])
        .pat("B", &["16:128"]);
    // The fills, half a bar each, and no two alike. They lie on one record with room for sixteen.
    let fills: [&[(f64, char, f64)]; 9] = [
        // Bar 4: he clears his throat.
        &[
            (0.0, 'S', -2.0),
            (1.03, 'S', -12.0),
            (1.5, 'S', -9.0),
            (2.0, 'S', -5.0),
            (3.05, 'T', -6.0),
            (4.0, 'S', -1.0),
            (6.05, 'L', -4.0),
            (7.0, 'F', -1.0),
        ],
        // Bar 16: down the stairs, two steps at a time.
        &[
            (0.0, 'T', -1.0),
            (1.02, 'T', -7.0),
            (1.98, 'T', -4.0),
            (3.04, 'L', -6.0),
            (3.96, 'L', -1.0),
            (5.05, 'L', -7.0),
            (6.0, 'F', -2.0),
            (7.03, 'F', 0.0),
        ],
        // Bar 40: a gallop.
        &[
            (0.0, 'K', -1.0),
            (1.0, 'S', -5.0),
            (2.0, 'S', -1.0),
            (3.0, 'K', -2.0),
            (4.04, 'S', -6.0),
            (5.0, 'S', 0.0),
            (6.0, 'L', -2.0),
            (7.0, 'F', 0.0),
        ],
        // Bar 48: he hits the crash with the kick and leaves the rest open.
        &[
            (0.0, 'Y', -3.0),
            (0.02, 'S', -1.0),
            (3.0, 'Y', -4.0),
            (3.02, 'S', -2.0),
            (6.0, 'S', -4.0),
            (6.67, 'S', -2.0),
            (7.33, 'S', 0.0),
        ],
        // Bar 56: triplets.
        &[(0.0, 'S', 0.0), (1.33, 'S', -7.0), (2.67, 'T', -3.0), (4.0, 'T', -1.0), (5.33, 'L', -5.0), (6.67, 'F', 0.0)],
        // Bar 80: a roll that swells, and one blow.
        &[
            (0.0, 'S', -9.0),
            (0.5, 'S', -10.0),
            (1.0, 'S', -8.0),
            (1.5, 'S', -8.0),
            (2.0, 'S', -5.0),
            (2.5, 'S', -6.0),
            (3.0, 'S', -3.0),
            (3.5, 'S', -4.0),
            (4.0, 'S', 0.0),
            (6.0, 'L', -1.0),
            (6.04, 'F', 0.0),
        ],
        // Bar 104, both halves: over the bar line into the beginning.
        &[
            (0.0, 'S', 0.0),
            (1.0, 'S', -8.0),
            (2.0, 'S', -6.0),
            (3.0, 'S', 0.0),
            (4.0, 'S', -8.0),
            (5.0, 'S', -5.0),
            (6.0, 'T', 0.0),
            (7.0, 'T', -4.0),
        ],
        &[
            (0.0, 'S', 0.0),
            (1.0, 'T', -5.0),
            (2.0, 'T', -3.0),
            (3.0, 'L', 0.0),
            (4.0, 'L', -4.0),
            (5.0, 'L', -2.0),
            (6.0, 'F', 0.0),
            (6.67, 'S', -3.0),
            (7.33, 'S', 0.0),
        ],
        // Bar 88: two crashes with the toms between them. He asks for the second duel.
        &[
            (0.0, 'S', 0.0),
            (0.02, 'Y', -3.0),
            (2.0, 'T', -2.0),
            (2.98, 'T', -5.0),
            (4.03, 'L', -1.0),
            (5.0, 'L', -6.0),
            (6.0, 'S', 0.0),
            (6.03, 'Y', -3.0),
        ],
    ];
    let record = fills.iter().enumerate().fold(Sound::silence(16.0 * half), |s, (i, f)| {
        let one = hot(drummer::fill(f, 8.0, BPM, 11 + i as u64)).cut(0.0, half).fade_out(0.03);
        s.add(&one, i as f64 * half, 0.0)
    });
    s.play("Fills", record.cut(0.0, 16.0 * half))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-11.0)
        .cave(-20.0)
        .pat("A", &[".:56 0:8 .:64"])
        .pat("B", &[".:120 2:8"])
        .pat("C", &[".:120 4:8"])
        .pat("D", &[".:120 6:8"])
        .pat("E", &[".:120 8:8"])
        .pat("F", &[".:120 10:8"])
        .pat("G", &[".:112 12:16"])
        .pat("H", &[".:120 16:8"]);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .pat("A", &["0!:64 0v70:64"])
        .pat("B", &["0!:32 0v60:32 0v90:32 0v60:32"])
        .pat("C", &["0!:128"]);

    // Bass, only while there is no kick ------------------------------------------------------------------------------------

    // It sounds an octave deeper than it is written.
    palette::bass::sub(&mut s, "Sub")
        .mix(-14.0, 0.0, 0.0, 0.0)
        .pat("A", &["Gb2:16 | Ab2~:16 | F2~:16 | F2:16 | Eb2~:16 | B2~:16 | Bb2~:14 .:2 | .:16"]);

    // Voices ---------------------------------------------------------------------------------------------------------------

    // The vowel comes `PICKUP` after the start, so the word begins on the third beat of a bar less that much.
    let early = moves::seconds(1.0, BPM) - PICKUP;
    s.play("Name", Sound::silence(early).add(&name(), early, 0.0))
        .bus(Voice)
        .mix(1.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:116 0:12"]);
    s.play("Shout", shout())
        .bus(Voice)
        .mix(0.0, 0.0, 0.0, 0.0)
        .cave(-12.0)
        .pat("A", &[".:120 0:8"])
        .pat("B", &[".:64 0:64"]);

    // Music ----------------------------------------------------------------------------------------------------------------

    // The hoover starts a short note on its pitch, bends into the second syllable, and howls only into the long one.
    let hook = [
        "Bb3:3 Db4~!:5 Bb3:3 B3~!:5",
        "Bb3:3 F4~!:9 .:4",
        "Bb3:3 Db4~!:5 Bb3:3 B3~!:5",
        "Ab3:3 Bb3~!:5 Bb3!:1.5 Bb3:1.5 Db4!:1 B3!:1.5 Bb3:1.5 E4n!:1",
        "Bb3:3 Db4~!:5 Bb3:3 Eb4~!:5",
        "Db4:3 F4~!:9 .:4",
        "Gb4:3 F4~!:5 Eb4:3 Db4~!:5",
        "B3:3 Bb3~!:5 .:8",
    ];
    let higher = [
        hook[0],
        hook[1],
        hook[2],
        hook[3],
        "Bb3:3 Db4~!:5 Bb3:3 Eb4~!:5",
        "Db4:3 F4~!:5 Eb4:3 Gb4~!:5",
        "F4:3 Ab4~!:5 F4:3 Bb4~!:5",
        "E4n:3 Bb3~!:5 .:8",
    ];
    // Two bars a step: a long howl, then the motif as slow as it was written, a fifth above the kick.
    let long = [
        "Bb3:3 Db4~!:13",
        "Db4!:3 Db4:3 F4!:2 Eb4!:3 Db4:3 Gb4!:2",
        "Db4:3 Eb4~!:13",
        "Eb4!:3 Eb4:3 Gb4!:2 F4!:3 Eb4:3 Ab4!:2",
        "Eb4:3 F4~!:13",
        "F4!:3 F4:3 Ab4!:2 Gb4!:3 F4:3 B4!:2",
        "F4:3 Gb4~!:13",
        "F4:3 Ab4~!:5 .:8",
    ];
    let hammer = [
        "Bb3:3 Db4~!:13",
        "Bb3:3 Eb4~!:13",
        "Bb3:3 F4~!:13",
        "Db4:3 Gb4~!:13",
        "Bb3:3 Db4~!:5 Bb3:3 B3~!:5",
        "Bb3:3 F4~!:5 .:8",
        "Bb3:3 Db4~!:5 Bb3:3 Eb4~!:5",
        "Db4:3 Bb3~!_12:13",
    ];
    let duel = [
        ".:16",
        "Bb3!:1.5 Bb3:1.5 Db4!:1 B3!:1.5 Bb3:1.5 E4n!:1 .:8",
        ".:16",
        "F4!:1.5 E4n:1.5 Db4!:1 B3!:1.5 Bb3~!:2.5 .:8",
        ".:8 Bb3!:2 Db4!:2 .:4",
        ".:8 B3!:2 E4n!:2 .:4",
        "Bb3!:3 Bb3:3 Db4!:2 B3!:3 Bb3:3 E4n!:2",
        "Bb3!:4 .:12",
    ];
    let mut hoover = syn::lead_hoover(&mut s, "Hoover")
        .duck("Whip", -18.0, 4.0, 0.06)
        .duck("Shout", -34.0, 3.0, 0.2)
        .mix(-3.5, 0.0, 0.0, 0.0)
        .set(inst(sampler::RELEASE), 0.07)
        .plate(-12.0)
        .cave(-14.0)
        .through(|x, _| {
            // Its lows belong to the kick, and it needs teeth.
            let x = x.high_pass(190.0).eq(1500.0, 0.6, 5.0).eq(3200.0, 0.8, 5.0).peak_to(0.0);
            x.drive(Shape::Tube, 5.0).peak_to(-1.0)
        });
    let far = [".:16", ".:8 Bb3:3 Db4~!:5", ".:16", ".:16", ".:16", ".:8 Bb3:3 B3~!:5", ".:16", ".:16"];
    let call = [hook[0], hook[1], ".:16", ".:16", hook[4], hook[5], ".:16", hook[7]];
    // Once more from far away, where the lead takes a breath.
    let echo = [".:16", ".:16", ".:16", ".:8 Bb3:3 Db4~!:5", ".:16", ".:16", ".:16", ".:16"];
    // Per part: what it sings, how loud it is among the parts (the fader moves them all), how far the filter opens on the
    // way, how loud the whip has to be before it makes way (where both fall on the same accent it stays), and where it steps
    // forward once more: from, to, how far. That is the run, which would drown in the kick, and the name that the band
    // hammers.
    let run = Some((56, 64, 3.5));
    for (pat, line, level, from, to, whip, more) in [
        ("A", bars(&far), 5.5, 1000.0, 2200.0, -18.0, None),
        ("B", bars(&hook), 0.0, 2800.0, 4500.0, -18.0, run),
        ("C", bars(&higher), 0.5, 4500.0, 8000.0, -18.0, run),
        ("D", bars(&long), -0.5, 2500.0, 9000.0, -18.0, None),
        ("E", bars(&hammer), 0.5, 5000.0, 9000.0, -6.0, Some((64, 127, 2.5))),
        ("F", bars(&duel), 5.5, 6000.0, 6000.0, -18.0, None),
        ("G", bars(&call), 1.0, 5000.0, 7000.0, -18.0, None),
        // Last drop and finale: the hook as in the beginning, with the filter open.
        ("H", bars(&hook), 2.0, 4500.0, 9000.0, -18.0, run),
        ("I", bars(&hook), 0.5, 6000.0, 9000.0, -8.0, run),
        ("J", bars(&echo), 5.5, 1000.0, 2200.0, -18.0, None),
    ] {
        let mut ride = vec![(0, level)];
        if let Some((start, end, by)) = more {
            ride.extend([(start, level), (start + 1, level + by), (end - 1, level + by), (end, level)]);
        }
        hoover = hoover
            .pat(pat, &[&line])
            .lock(inst(sampler::OFFSET), 0.0, 0.0698, &scoops(&line))
            .auto(chan(strip::VOLUME), &ride)
            .auto(inst(sampler::CUTOFF), &[(0, from), (127, to)])
            .fx_auto(4, "threshold", &[(0, whip)]);
    }
    // The hook an octave higher, for the end.
    let above = bars(&[
        "Bb4:3 Db5~!:5 Bb4:3 B4~!:5",
        "Bb4:3 F5~!:9 .:4",
        "Bb4:3 Db5~!:5 Bb4:3 B4~!:5",
        "Ab4:3 Bb4~!:5 .:8",
        "Bb4:3 Db5~!:5 Bb4:3 Eb5~!:5",
        "Db5:3 F5~!:5 Eb5:3 Gb5~!:5",
        "F5:3 Ab5~!:5 F5:3 Bb5~!:5",
        "E5n:3 Bb4~!:5 .:8",
    ]);
    // And the hook as it was, for the finale. The run in its fourth bar belongs to the others.
    let on_top = bars(&[
        "Bb4:3 Db5~!:5 Bb4:3 B4~!:5",
        "Bb4:3 F5~!:9 .:4",
        "Bb4:3 Db5~!:5 Bb4:3 B4~!:5",
        "Ab4:3 Bb4~!:5 .:8",
        "Bb4:3 Db5~!:5 Bb4:3 Eb5~!:5",
        "Db5:3 F5~!:9 .:4",
        "Gb5:3 F5~!:5 Eb5:3 Db5~!:5",
        "B4:3 Bb4~!:5 .:8",
    ]);
    syn::lead_hoover(&mut s, "High")
        .duck("Whip", -18.0, 4.0, 0.06)
        .mix(-8.5, 0.0, 0.0, 0.0)
        .through(|x, _| x.high_pass(400.0).eq(2600.0, 0.7, 4.0).width(1.4))
        .pat("A", &[&above])
        .lock(inst(sampler::OFFSET), 0.0, 0.0698, &scoops(&above))
        .pat("B", &[&on_top])
        .lock(inst(sampler::OFFSET), 0.0, 0.0698, &scoops(&on_top))
        .fx_auto(4, "threshold", &[(0, -8.0)]);
    // The second tune: the motif twice as fast, and its low string between the notes. It has a question, an answer, and in
    // the middle a breath.
    let burn = [
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:2 Bb2' Bb2'",
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 F4!~:1.5 E4:1.5 Db4!:1 B3!~:2 Bb2' Bb2'",
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:2 Bb2' Bb2'",
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 Ab4!~:1.5 F4:1.5 E4!:1 .:4",
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 F4!~:1.5 F4:1.5 Gb4!~:1 F4!:2 Bb2' Bb2'",
        "Bb3!:1.5 Bb3:1.5 Db4!~:1 B3!:1.5 Bb3:1.5 E4!:1 Eb4!~:1.5 Db4:1.5 B3!:1 Bb3!~:2 Bb2' Bb2'",
        "Db4!:1.5 Db4:1.5 F4!~:1 Eb4!:1.5 Db4:1.5 Gb4!:1 Db4!:1.5 Db4:1.5 F4!~:1 Eb4!:2 Bb2' Bb2'",
        "F4!:1.5 F4:1.5 Ab4!~:1 Gb4!~_:4 .:8",
    ];
    // While the hoover howls it runs an octave deeper; every second bar it plays the slow motif with everybody else.
    let low = "Bb2!:1.5 Bb2:1.5 Db3!:1 B2!:1.5 Bb2:1.5 E3!:1 Bb2!:1.5 Bb2:1.5 Db3!:1 B2!:2 .:2";
    let below = [
        low,
        "Gb3!:3 Gb3:3 Bb3!:2 Ab3!:3 Gb3:3 B3!:2",
        low,
        "Ab3!:3 Ab3:3 B3!:2 Bb3!:3 Ab3:3 Db4!:2",
        low,
        "Bb3!:3 Bb3:3 Db4!:2 B3!:3 Bb3:3 E4!:2",
        "Db3!:1.5 Db3:1.5 F3!:1 Eb3!:1.5 Db3:1.5 Gb3!:1 F3!:1.5 F3:1.5 Ab3!~:1 Gb3!:2 .:2",
        "F3!:3 Ab3!~:5 .:8",
    ];
    // Sixteen bars on one record. A piece of it is half a bar.
    s.play("Lead", riff::lead(&[bars(&burn), bars(&below)].join(" | "), BPM, 0.5, 1.25))
        .bus(Synth)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(-0.5, 0.0, 0.0, 0.0)
        .room(-17.0)
        .duck("Whip", -24.0, 4.0, 0.07)
        .duck("Shout", -34.0, 3.0, 0.2)
        .pat("A", &["0:128"])
        // Turn by turn with the hoover, two bars each.
        .pat("B", &[".:32 0:16 3:8 0:8 .:32 12:16 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -0.5), (56, -0.5), (57, 3.0), (63, 3.0), (64, -0.5)])
        .pat("C", &["16:128"])
        // Finale: it answers where the hoover holds its long note, and runs with the kick.
        .pat("D", &[".:24 0:8 .:24 0:8 .:24 12:8 .:32"])
        .auto(chan(strip::VOLUME), &[(0, 0.5), (56, 0.5), (57, 3.0), (63, 3.0), (64, 0.5)]);
    syn::stab_rave(&mut s, "Stab")
        .mix(-3.5, 0.0, 0.0, 0.0)
        .eq(-4.0, 0.0, 2.0)
        // On the second syllable, and alone in the gaps.
        .pat(
            "A",
            &[&bars(&[
                ".:16",
                ".:12 Bb3!:2 Bb3:2",
                ".:16",
                ".:16",
                ".:3 Bb3!:8 Eb4!:5",
                ".:12 Bb3!:2 Bb3:2",
                ".:16",
                ".:3 Bb3!:13",
            ])],
        )
        .pat(
            "B",
            &[&bars(&[
                ".:3 Bb3!:8 Bb3:5",
                ".:3 Bb3!:13",
                ".:3 Bb3!:8 Eb4:5",
                ".:3 Bb3!:13",
                ".:3 Bb3!:8 Bb3!:5",
                ".:3 Bb3!:13",
                ".:3 Bb3!:8 Eb4!:5",
                ".:3 Bb3!:13",
            ])],
        );
    // Embers: the hook at half speed, on top of the chords.
    syn::pad_cold(&mut s, "Strings")
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &[
                "Bb4!:6 Db5!:10 Bb4!:6 B4!:10 | Bb4!:6 F5!:26 | Gb5!:6 F5!:10 Eb5!:6 Db5!:10 | B4!:6 Bb4!:9 . .:16",
                "Gb3,Db4,Gb4v72:16 Ab3,Eb4,Ab4v72:16 | F3,Db4,Ab4v72:32 | Eb3,Bb3,Gb4v72:16 B2,Gb3,Eb4v72:16 | Bb2,F3,Db4v72:9 Bb3,E4nv80:6 . .:16",
            ],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 1400.0), (32, 2600.0), (96, 6000.0)])
        // It grows until the match, and that needs silence.
        .auto(chan(strip::VOLUME), &[(0, -9.0), (40, -6.0), (64, -4.0), (104, -2.0), (110, -2.0), (113, -50.0)])
        // The same tune above the last drop, while the hoover sings the hook at full speed.
        .pat(
            "B",
            &[
                "Bb4!:6 Db5!:10 Bb4!:6 B4!:10 | Bb4!:6 F5!:26 | Gb5!:6 F5!:10 Eb5!:6 Db5!:10 | B4!:6 Bb4!:26",
                "Db4,Gb4v72:16 Eb4,Ab4v72:16 | Db4,Ab4v72:32 | Eb4,Gb4v72:16 Eb4v72:16 | Db4,F4v72:32",
            ],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 4000.0), (127, 7000.0)])
        // Its second phrase lies where the hoover is thickest.
        .auto(chan(strip::VOLUME), &[(0, -7.0), (62, -7.0), (64, -5.0), (94, -5.0), (96, -7.0)]);
    syn::bells_far(&mut s, "Bells")
        .mix(-15.0, 0.0, 0.0, 0.0)
        .pat("A", &["Bb4:16 Bb4:16 | .:6 F5!:26 | .:6 F5:10 Eb5:16 | .:6 Bb4!:10 .:16"])
        .auto(chan(strip::VOLUME), &[(0, -15.0), (110, -15.0), (113, -50.0)]);

    // Effects --------------------------------------------------------------------------------------------------------------

    // What is heard once lies on one tape per section: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, moves::seconds(*beat, BPM), *by))
    };
    let up = |beats: f64, s: Sound| s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.012);
    // The chainsaw has a few words of its own, always the motif: in the beginning, and in the second duel.
    let gate = |pattern: &str| voice::saw_gate(pattern, BPM, 46.0);
    s.play(
        "Tape, spark",
        tape(&[(12.0, 0.0, gate("X--X--X-X--X--X-")), (24.0, 0.0, gate("X--X--X-")), (24.0, -4.0, swell(4.0))]),
    )
    .bus(Effects)
    .mix(-8.0, 0.0, 0.0, 0.0)
    .pat("A", &["0:128"]);
    s.play("Tape, duel", tape(&[(30.0, 0.0, up(2.0, voice::saw_rev(2.0, BPM, ROOT))), (28.0, -4.0, swell(4.0))]))
        .bus(Effects)
        .mix(0.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:128"]);
    // The igniter of a big burner ticks for two beats, and the second half of the part catches fire.
    s.play("Tape, burn", tape(&[(30.0, 0.0, metal::burner(BPM))]))
        .bus(Effects)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:128"]);
    s.play("Gas", metal::fire().high_pass(90.0)).bus(Effects).mix(-7.0, 0.0, 0.0, 0.0).pat("A", &["0!:128"]);
    s.play(
        "Tape, embers",
        tape(&[
            (0.0, -3.0, kicks::boom(30.0)),
            (0.5, -4.0, glow(moves::seconds(27.0, BPM))),
            (28.0, 4.0, matchstick()),
        ]),
    )
    .bus(Effects)
    .mix(-1.0, 0.0, 0.0, 0.0)
    .pat("A", &["0:128"]);
    s.play(
        "Tape, duel two",
        tape(&[
            (6.0, 0.0, gate("X--X--X-")),
            (14.0, 0.0, gate("X-X--X--")),
            (19.0, 0.0, gate("X-X-")),
            (23.0, 0.0, gate("XxX-")),
        ]),
    )
    .bus(Effects)
    .mix(-1.0, 0.0, 0.0, 0.0)
    .pat("A", &["0:128"]);
    s.play("Rev", voice::saw_rev(4.0, BPM, ROOT)).bus(Effects).mix(-3.0, 0.0, 0.0, 0.0).pat("A", &[".:112 0:16"]);
    s.play("Blast", moves::blast(ROOT, 2).high_pass(200.0)).bus(Effects).mix(-4.0, 0.0, 0.0, 0.0).pat("A", &["0!:128"]);
    // An anvil at the far end of the hall. In the duel it strikes whenever the other one has the word.
    s.play("Anvil, far", metal::far(metal::anvil(46.0)))
        .bus(Effects)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:40 0:56 0v80:32"])
        .pat("B", &[".:16 0:16 .:16 0:16 .:8 0:8 .:8 0:8 .:32"]);
    s.play("Bite", bite())
        .bus(Effects)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .cave(-14.0)
        .pat("A", &["0!:128"])
        .pat("B", &["0!:64 0!:3 0!:13 0!:3 0!:13 0!:3 0!:13 0!:3 0!:13"]);

    s.desk.strip(Kick).gain = -0.5;
    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Drums).air = 1.5;
    s.desk.strip(Synth).low_cut = 35.0;
    s.desk.strip(Synth).width = 1.3;
    // Down for the knock of the kick, and back before its tail is over: the tune lives between the blows.
    s.desk.strip(Synth).duck = 6.0;
    s.desk.strip(Synth).back = 0.13;
    s.desk.strip(Voice).low_cut = 30.0;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.highs = 0.5;
    // The whip falls together with a kick: their peaks are cut here and not by the limiter.
    s.desk.sum.clip = 4.0;
    //                         kick drums      bass voice music   effects
    //                         kck  whp        sub  nam   hoo     spa
    //                         |    |clp            |sho  |hig    |due
    //                         |    ||hat           ||    ||lea   ||bur
    //                         |    |||kni          ||    |||stb  |||gas
    //                         |    ||||drm         ||    ||||str ||||emb
    //                         |    |||||brk        ||    |||||bel|||||two
    //                         |    ||||||sol       ||    ||||||  ||||||rev
    //                         |    |||||||fil      ||    ||||||  |||||||bla
    //                         |    ||||||||crs     ||    ||||||  ||||||||anv
    //                         |    |||||||||       ||    ||||||  |||||||||bit
    s.scene("Spark", /*     */ "A    -----A-AA  -    A-    A-----  A------AA-");
    s.scene("Drop one", /*  */ "B    A-A-E--BA  -    --    B-----  -------A-A");
    s.scene("Higher", /*    */ "C    BAB-A---B  -    -A    C--A--  ----------");
    s.scene("Duel", /*      */ "D    ------A-C  -    --    ------  -A------B-");
    s.scene("Burn", /*      */ "E    A--AF--CA  -    --    J-A---  --A----A--");
    s.scene("Burn up", /*   */ "F    A-B-B--DA  -    --    D-C---  ---A-----A");
    s.scene("Hook two", /*  */ "G    BAB-C--EB  -    --    G-BA--  ---------A");
    s.scene("Hammer", /*    */ "H    C-B-C---B  -    --    E--B--  ---------B");
    s.scene("Embers", /*    */ "-    --D------  A    -A    ----AA  ----A-----");
    s.scene("Last drop", /* */ "I    BAB--B-FB  -    --    H---B-  ---A---A-A");
    s.scene("Last, high", /**/ "J    BAB-C--HB  -    --    CA-A--  ---------A");
    s.scene("Duel two", /*  */ "K    ---B--B-C  -    A-    F-----  -----A----");
    s.scene("Finale", /*    */ "L    D-B-D--GB  -    -B    IBD---  ---A--AA-A");
    s.song(&[
        (Intro, "Spark", 8),
        (Drop, "Drop one", 8),
        (Drop, "Higher", 8),
        (Main, "Duel", 8),
        (Drop, "Burn", 8),
        (Drop, "Burn up", 8),
        (Drop, "Hook two", 8),
        (Drop, "Hammer", 8),
        (Breakdown, "Embers", 8),
        (Drop, "Last drop", 8),
        (Drop, "Last, high", 8),
        (Main, "Duel two", 8),
        (Drop, "Finale", 8),
    ]);
    s
}

/// The digits of a lock on the start of the hoover's sound. Where a line slides into a long note it is 0, the whole howl;
/// into a short one it is 6, only the end of the howl, or the note would be over before it has its pitch. All others begin
/// on the note, behind the howl: 9.
fn scoops(line: &str) -> String {
    let (mut row, mut at) = (String::new(), 0.0);
    for w in line.split_whitespace().filter(|w| *w != "|") {
        let long: f64 = w.split_once(':').map_or(1.0, |(_, l)| l.parse().unwrap_or(1.0));
        let digit = match w.contains('~') {
            true if long < 8.0 => '6',
            true => '0',
            false => '9',
        };
        (0..at as usize - row.len()).for_each(|_| row.push('.'));
        row.push(if w.starts_with('.') { '.' } else { digit });
        at += long;
    }
    (0..at.round() as usize - row.len()).for_each(|_| row.push('.'));
    row
}
