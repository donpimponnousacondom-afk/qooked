//! The kitchen and the forge as they are: pans, lids, an anvil, a press, knives, doors, clocks, fire and water, all of them
//! recorded (`samples/kitchen/`). `metal.rs` computes such things, this file has them from life. First come single sounds
//! for a kit or a sampler; those that take `bpm` move in time with the song. Then `hands`, the cook: he reads the notation
//! of the drum machines and plays on all of it as the drummer of `drummer.rs` does, no stroke like the one before. `tune`
//! gives him a melody.
use super::List;
use super::drummer::worn;
use super::metal::warp;
use crate::dsp::{Rng, SR, Shape, Sound, Squash, amp, fall, glide, hz, rise};
use crate::sound::take;
use crate::space::{CAVE, PLATE, ROOM};
use std::f64::consts::{FRAC_PI_2, PI};

pub const LIST: List = &[
    ("cook", || {
        let lines = [
            "H .... X... .... X... | .... X... .... X..o",
            "D ..g. ..g. .g.. ..g. | ..g. .g.. ..g. .3..",
            "A X..o ..X. .... o... | X..o ..X. ..o. ....",
            "W ..x. ..x. ..x. .ox. | ..x. ..x. ..x. ..x.",
            "K .... .... ...o x.x. | .... .... ...x .xo.",
            "T x.o. x.o. x.o. x.o. | x.o. x.o. x.o. x.o.",
        ];
        worn(hands(&lines, 138.0, 0.53, 1), 0.3)
    }),
    // Three, three, two, three, three, two sixteenths, in F.
    ("tune", || {
        let notes =
            [(0, 53), (3, 53), (6, 56), (8, 54), (11, 53), (14, 59), (16, 53), (19, 53), (22, 56), (24, 54), (27, 53)];
        let all: Vec<_> =
            notes.iter().map(|(at, n)| (*at as f64, *n as f64, if at % 8 == 0 { 0.0 } else { -4.0 })).collect();
        tune(&all, 32.0, 138.0, 1)
    }),
    ("pan_low", || pan(53.0)),
    ("pan_mid", || pan(65.0)),
    ("pan_high", || pan(77.0)),
    ("lid", || lid(53.0)),
    ("dull_a", || dull(0)),
    ("dull_b", || dull(1)),
    ("anvil_soft", || anvil(0.0)),
    ("anvil_mid", || anvil(0.5)),
    ("anvil_hard", || anvil(1.0)),
    ("hammer", || hammer(0.42)),
    ("hammer_long", || hammer(1.3)),
    ("chain", chain),
    ("links", || links(138.0)),
    ("ratchet", || ratchet(4.0, 138.0)),
    ("knife", || knife(138.0)),
    ("whet", whet),
    ("chop", chop),
    ("cutlery", cutlery),
    ("door", door),
    ("clock", || clock(138.0)),
    ("bell", || bell(104.0)),
    ("ring", || ring(4.0, 138.0)),
    ("strike", strike),
    ("burner", || burner(138.0)),
    ("sear", sear),
    ("sizzle", || sizzle(2.0)),
    ("boil", || boil(138.0)),
    ("steam", || steam(0.8)),
    ("valve", || steam(0.16)),
    ("whistle", || whistle(89.0, 3.5)),
];

/// Where the five strokes of `links` and of `ratchet` begin.
const LINKS: [f64; 5] = [0.0, 0.109, 0.208, 0.302, 0.417];
const CLICKS: [f64; 5] = [0.0, 0.104, 0.193, 0.283, 0.400];
/// The timer says tick, and this much later tock.
const TOCK: f64 = 0.216;

/// Semitones as a ratio of two speeds.
fn up(semitones: f64) -> f64 {
    2f64.powf(semitones / 12.0)
}

/// Seconds of a sixteenth.
fn step(bpm: f64) -> f64 {
    15.0 / bpm
}

/// The end of every chain: one more stage that takes the sound and its room together, `hot` dB into it, an end in silence,
/// one level.
fn done(s: Sound, hot: f64, seconds: f64) -> Sound {
    let s = s.high_pass(28.0).peak_to(0.0).drive(Shape::Tanh, hot).cut(0.0, seconds);
    let all = s.seconds();
    s.fade_out(all * 0.5).peak_to(-1.0)
}

/// A steady sound that lasts: pieces of the recording melt into each other, each from another place and at another speed,
/// and never the same on both sides. So it does not repeat, and it is wide.
fn steady(s: &Sound, seconds: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let long = s.seconds() * 0.6;
    let mut out = Sound::silence(seconds + long);
    for side in [-1.0, 1.0] {
        let mut at = 0.25 * long * (1.0 + side);
        while at < seconds + long {
            let piece = s.clone().cut((s.seconds() - long) * rng.unit(), long).speed(1.0 + 0.04 * rng.white());
            let all = piece.seconds();
            let piece = piece.map(|t, x| x.map(|v| v * (PI * t / all).sin()));
            out = out.add(&piece.pan(side), at, 0.0);
            at += long / 2.0;
        }
    }
    out.cut(long, seconds).width(0.75)
}

/// What rings on after `seconds` lies over the beginning: the piece plays in circles.
fn circle(s: Sound, seconds: f64) -> Sound {
    let ring = s.clone().cut(seconds, 9.0);
    s.cut(0.0, seconds).add(&ring, 0.0, 0.0).cut(0.0, seconds).peak_to(-1.0)
}

// Pans and lids -----------------------------------------------------------------------------------------------------

/// A real pan for melodies. `note` is the pitch one hears, from 52 to 84: up to 61 it is a large lid, up to 72 a pan, above
/// that a small pot, none of them bent by more than a fifth. Always the same spoon hits it.
pub fn pan(note: f64) -> Sound {
    // The recording, one for each side, its own pitch, and by how many dB its ring is weaker than its blow.
    let (left, right, own, weak) = match note {
        n if n < 62.0 => ("lid", "lid_b", 57.22, 10.0),
        n if n < 72.5 => ("pan", "pan", 66.07, 3.0),
        _ => ("pot", "pot", 79.3, 14.0),
    };
    let ring = take(left).speed(up(note - own - 0.01)).pan(-0.7);
    let ring = ring.add(&take(right).speed(up(note - own + 0.01)).pan(0.7), 0.0, 0.0).peak_to(0.0);
    // The pan sings nearly like a flute. The high tones of a lid of the same pitch make iron of it.
    let ring = if left == "pan" {
        let lid = take("lid_b").speed(up(note - 57.22)).high_pass(hz(note) * 2.2).peak_to(0.0).drive(Shape::Clip, 6.0);
        ring.add(&lid, 0.0, 1.0).peak_to(0.0)
    } else {
        ring
    };
    // The blow is cut off until the ring is as strong. A valve gives it grit, and a hand that lies on the rim damps it.
    let ring = ring.drive(Shape::Clip, weak).peak_to(0.0).drive(Shape::Tube, 7.0);
    let ring = ring.map(|t, x| x.map(|v| v * fall(t, 1.5))).peak_to(0.0);
    let spoon = take("dull_b").cut(0.0, 0.1).add(&take("fork_b").cut(0.0, 0.12).fade_out(0.08), 0.0, -4.0).peak_to(0.0);
    let s = ring.add(&spoon, 0.0, 0.0).peak_to(0.0).drive(Shape::Clip, 5.0).peak_to(0.0);
    done(s.space(&ROOM, -9.0), 3.0, 1.1)
}

/// The large lid, struck hard and left alone: a crash that has a pitch. `note` from 50 to 60.
pub fn lid(note: f64) -> Sound {
    let own = 57.22;
    let far = take("lid").speed(up(note - own + 0.04)).pan(0.8);
    let s = take("lid_b").speed(up(note - own - 0.04)).pan(-0.8).add(&far, 0.006, 0.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -20.0, ratio: 2.5, attack: 0.008, release: 0.2 }).peak_to(0.0);
    let s = s.drive(Shape::Tube, 8.0).highs(5000.0, 3.0).peak_to(0.0);
    done(s.space(&PLATE, -10.0), 3.0, 1.9)
}

/// A saucepan that hangs in somebody's hand and hardly rings, for ghost notes: 0 answers with a short tone, 1 is dry.
pub fn dull(which: usize) -> Sound {
    let s = take(["dull_a", "dull_b"][which % 2]).drive(Shape::Tube, 7.0).peak_to(0.0);
    done(s.space(&ROOM, -9.0), 2.0, 0.24)
}

// The forge ---------------------------------------------------------------------------------------------------------

/// A hammer on an anvil. `force` 0 is a tap on glowing steel, 1 a full blow on the bare back of it.
pub fn anvil(force: f64) -> Sound {
    let steel = take(match force {
        f if f < 0.35 => "steel_soft",
        f if f < 0.7 => "steel_mid",
        _ => "steel_hard",
    });
    // The block of wood below it, which the microphone at the anvil did not hear.
    let block = take("dull_b").speed(0.5).low_pass(600.0).peak_to(0.0);
    // Its long high tone would whistle through the whole song.
    let steel = steel.eq(5347.0, 4.0, -7.0).peak_to(0.0).drive(Shape::Tube, 5.0 + 5.0 * force).peak_to(0.0);
    let s = steel.add(&block, 0.0, -1.0).peak_to(0.0).drive(Shape::Clip, 3.0 + 2.0 * force).peak_to(0.0);
    done(s.space(&ROOM, -8.0), 3.0, 0.5 + 0.3 * force)
}

/// The press: a ton falls, and all the iron of the hall jumps. Over after `seconds`: 0.3 to 0.45 is for the backbeat, from
/// 1.0 on it is the end of a section, with the hall behind it.
pub fn hammer(seconds: f64) -> Sound {
    let weight = take("press").low_pass(700.0).peak_to(0.0);
    let iron = take("stomp").high_pass(260.0).peak_to(0.0);
    let edge =
        take("door").high_pass(900.0).peak_to(0.0).add(&take("steel_soft").cut(0.0, 0.3), 0.0, -7.0).peak_to(0.0);
    let s = weight.eq(62.0, 0.9, 4.0).add(&iron, 0.0, -2.0).add(&edge, 0.0, -3.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -18.0, ratio: 4.0, attack: 0.006, release: 0.08 }).peak_to(0.0);
    let s = s.drive(Shape::Clip, 9.0).peak_to(0.0).space(&ROOM, -7.0);
    let s = if seconds < 1.0 { s } else { s.space(&CAVE, -9.0) };
    // Loudest where it lands, although the machine goes on shaking.
    done(s.map(|t, x| x.map(|v| v * (0.5 * fall(t, 0.25) + 0.5 * fall(t, seconds * 1.6)))), 6.0, seconds)
}

/// A chain thrown into a corner.
pub fn chain() -> Sound {
    let s = take("chain").pan(-0.6).add(&take("chain").speed(0.84).pan(0.6), 0.013, -1.0).peak_to(0.0);
    done(s.drive(Shape::Tube, 6.0).peak_to(0.0).space(&ROOM, -8.0), 3.0, 0.45)
}

/// A chain runs over its wheel, a bar long, in time: a shaker made of iron. Plays in circles.
pub fn links(bpm: f64) -> Sound {
    let all = 16.0 * step(bpm);
    let s = hands(&["K X.ox .oX. oxo. X.o2"], bpm, 0.54, 3).peak_to(0.0);
    circle(s.drive(Shape::Tube, 5.0).peak_to(0.0).space(&ROOM, -9.0), all)
}

/// A ratchet that somebody winds up over so many beats: from eighths to thirty-seconds, every click louder and higher than
/// the last. The next bar belongs behind it.
pub fn ratchet(beats: f64, bpm: f64) -> Sound {
    let all = beats * 4.0 * step(bpm);
    let mut rng = Rng::new(11);
    let mut s = Sound::silence(all);
    let (mut t, mut k) = (0.0, 0);
    while t < all - 0.02 {
        let part = t / all;
        let click =
            take("ratchet").cut(CLICKS[k % 5], 0.085).fade_out(0.04).speed(up(7.0 * part - 3.0 + 0.4 * rng.white()));
        s = s.add(&click.pan(if k % 2 == 0 { -0.4 } else { 0.4 }), t, -11.0 + 11.0 * part + 1.5 * rng.white());
        t += step(bpm) * glide(part, 2.0, 0.5, 1.0) * (1.0 + 0.06 * rng.white());
        k += 1 + usize::from(rng.unit() > 0.6);
    }
    let s = s.cut(0.0, all).peak_to(0.0).drive(Shape::Tube, 6.0).peak_to(0.0).space(&ROOM, -9.0);
    s.high_pass(28.0).peak_to(0.0).drive(Shape::Tanh, 3.0).cut(0.0, all).fade_out(0.02).peak_to(-1.0)
}

// Blades ------------------------------------------------------------------------------------------------------------

/// A blade is drawn. It is free, and rings, exactly three sixteenths after the beginning: put it that much before a
/// downbeat.
pub fn knife(bpm: f64) -> Sound {
    const FREE: f64 = 0.261;
    let wait = 3.0 * step(bpm) - FREE;
    let blade = take("knife").cut((-wait).max(0.0), 9.0).fade_in(0.01);
    let ring = take("whet").cut(0.08, 0.4).speed(1.3).peak_to(0.0);
    let s = Sound::silence(0.0).add(&blade, wait.max(0.0), 0.0).add(&ring, 3.0 * step(bpm), -3.0).peak_to(0.0);
    done(s.drive(Shape::Tube, 6.0).peak_to(0.0).space(&PLATE, -6.0), 3.0, 1.5)
}

/// One stroke of a knife along the steel: a shaker, softer than any hat.
pub fn whet() -> Sound {
    let s =
        take("whet").cut(0.03, 0.4).fade_in(0.01).high_pass(1200.0).peak_to(0.0).drive(Shape::Tube, 5.0).peak_to(0.0);
    done(s.space(&ROOM, -11.0), 2.0, 0.28)
}

/// The big knife goes through something and stops in the board.
pub fn chop() -> Sound {
    let s = take("chop_a").speed(0.85).add(&take("chop_b"), 0.0, -2.0).peak_to(0.0);
    let s = s.eq(190.0, 1.0, 5.0).peak_to(0.0).drive(Shape::Clip, 8.0).peak_to(0.0);
    done(s.space(&ROOM, -7.0), 3.0, 0.2)
}

/// A handful of forks and spoons lands in the sink: a fill, or a crash without a cymbal.
pub fn cutlery() -> Sound {
    // The recording is loudest at its end. So here the end comes first, and its beginning rattles after it.
    let s = take("cutlery").cut(0.44, 0.46).add(&take("cutlery").cut(0.04, 0.5), 0.11, -3.0);
    let s = s.pan(-0.6).add(&take("cutlery").cut(0.04, 0.8).speed(0.88).pan(0.6), 0.004, -1.0).peak_to(0.0);
    let s = s.add(&take("fork_a"), 0.0, -2.0).add(&take("fork_b").speed(0.8), 0.021, -4.0).peak_to(0.0);
    let s = s.map(|t, x| x.map(|v| v * fall(t, 1.3))).drive(Shape::Tube, 6.0).peak_to(0.0);
    done(s.space(&ROOM, -8.0), 3.0, 0.85)
}

// Doors and clocks --------------------------------------------------------------------------------------------------

/// The door of the oven falls shut, and the grid in it rattles.
pub fn door() -> Sound {
    let s = take("door").speed(0.92).eq(105.0, 0.9, 3.0).peak_to(0.0).drive(Shape::Clip, 7.0).peak_to(0.0);
    done(s.space(&ROOM, -7.0), 3.0, 0.45)
}

/// The timer, a bar long: tick and tock on every eighth, never late. Plays in circles.
pub fn clock(bpm: f64) -> Sound {
    let parts = [take("tick").cut(0.0, 0.05), take("tick").cut(TOCK, 0.07)].map(|s| s.fade_out(0.025).peak_to(0.0));
    let all = 16.0 * step(bpm);
    let s = (0..8).fold(Sound::silence(all), |s, i| {
        let level = [0.0, -4.0, -1.5, -4.0][i % 4];
        s.add(&parts[i % 2], i as f64 * 2.0 * step(bpm), level)
    });
    circle(s.drive(Shape::Tube, 7.0).peak_to(0.0).space(&ROOM, -11.0), all)
}

/// The bell on the counter: the order is ready. `note` from 100 to 108; it is so high that one hears a ting before a pitch.
pub fn bell(note: f64) -> Sound {
    let s = take("bell").speed(up(note - 105.49)).peak_to(0.0).drive(Shape::Tube, 1.5).peak_to(0.0);
    done(s.map(|t, x| x.map(|v| v * fall(t, 1.6))).space(&PLATE, -7.0), 2.0, 1.4)
}

/// An alarm clock rings for so many beats. Its clapper strikes six times a beat, in time with the song.
pub fn ring(beats: f64, bpm: f64) -> Sound {
    const STRIKE: f64 = 0.0739;
    let all = beats * 4.0 * step(bpm);
    let one = 4.0 * step(bpm) / 6.0;
    let clock = take("alarm").speed(STRIKE / one);
    // Twelve strikes at a time. One side is a strike ahead of the other, so that they differ.
    let mut s = Sound::silence(all);
    for k in 0..(all / (12.0 * one)).ceil() as usize {
        for (side, from) in [(-0.7, 0.0), (0.7, one)] {
            let piece = clock.clone().cut(from, 12.0 * one + 0.004).fade_in(0.004).fade_out(0.004);
            s = s.add(&piece.pan(side), k as f64 * 12.0 * one, 0.0);
        }
    }
    let s = s.cut(0.0, all).peak_to(0.0).drive(Shape::Tube, 5.0).peak_to(0.0).space(&ROOM, -11.0);
    s.high_pass(28.0).cut(0.0, all).fade_out(0.02).peak_to(-1.0)
}

// Fire --------------------------------------------------------------------------------------------------------------

/// A match is struck and flares up.
pub fn strike() -> Sound {
    let s = take("strike").pan(-0.3).add(&take("strike").speed(0.94).pan(0.4), 0.004, -3.0).peak_to(0.0);
    // The flare is the half that one waits for.
    let s = s.squash(Squash { threshold: -30.0, ratio: 3.5, attack: 0.003, release: 0.15 }).peak_to(0.0);
    done(s.drive(Shape::Tube, 5.0).peak_to(0.0).space(&ROOM, -12.0), 3.0, 0.86)
}

/// Gas for two bars and a beat: it hisses while the igniter clicks four times, on the second beat the flame catches with a
/// bang and burns, and in the last beat it goes out.
pub fn burner(bpm: f64) -> Sound {
    let beat = 4.0 * step(bpm);
    let all = 9.0 * beat;
    let bang = take("burner").cut(0.0, 0.3).fade_out(0.15);
    let roar = steady(&take("burner").cut(0.3, 1.15), all, 3).peak_to(0.0);
    // Close to a flame there is a hiss, which the microphone in the forge was too far away for.
    let hiss = steady(&take("sear").cut(0.1, 0.45), all, 4).high_pass(3500.0).peak_to(0.0);
    let burn = roar.add(&hiss, 0.0, -15.0).map(|t, x| {
        let level = rise(t, 0.09) * (0.55 + 0.45 * fall(t, 2.5)) * (1.0 - rise(t - 7.0 * beat, beat));
        x.map(|v| v * level)
    });
    let mut s = hiss.cut(0.0, beat).fade_in(0.08).gain(-25.0);
    for (at, side) in [(0.0, -0.3), (1.0, 0.3), (2.0, -0.2), (3.0, 0.2)] {
        s = s.add(&take("spark").speed(up(at * 0.7)).pan(side), at * step(bpm), -5.0 + at);
    }
    let s = s.add(&bang.eq(75.0, 1.0, 4.0).peak_to(0.0), beat, 0.0).add(&burn, beat, -5.0);
    let s = s.cut(0.0, all).peak_to(0.0).drive(Shape::Tube, 7.0).peak_to(0.0).space(&ROOM, -10.0);
    s.high_pass(28.0).peak_to(0.0).drive(Shape::Tanh, 3.0).cut(0.0, all).fade_out(0.05).peak_to(-1.0)
}

// Water -------------------------------------------------------------------------------------------------------------

/// Cold water hits a glowing plate: a crash made of steam.
pub fn sear() -> Sound {
    let edge = take("sizzle").cut(0.0, 0.12).fade_out(0.1);
    let burst = take("sear").pan(-0.8).add(&take("sear").cut(0.03, 1.2).speed(0.9).pan(0.8), 0.0, 0.0).peak_to(0.0);
    let s =
        burst.map(|t, x| x.map(|v| v * (0.35 + 0.65 * fall(t, 0.6)))).peak_to(0.0).add(&edge, 0.0, -2.0).peak_to(0.0);
    done(s.drive(Shape::Tube, 4.0).highs(9000.0, 2.0).peak_to(0.0).space(&ROOM, -12.0), 2.0, 1.25)
}

/// It sizzles in the pan for `seconds`, from the moment the meat goes in.
pub fn sizzle(seconds: f64) -> Sound {
    let edge = take("sizzle").cut(0.0, 0.3).fade_out(0.2);
    let bed = steady(&take("sizzle").cut(0.05, 1.1), seconds, 5).fade_in(0.05).peak_to(0.0);
    let s = bed.add(&edge, 0.0, -1.0).high_pass(400.0).peak_to(0.0).drive(Shape::Tube, 4.0).peak_to(0.0);
    s.cut(0.0, seconds).high_pass(28.0).fade_out((seconds * 0.4).min(0.5)).peak_to(-1.0)
}

/// A pot that boils over, two bars long: single bubbles, low and round. Plays in circles.
pub fn boil(bpm: f64) -> Sound {
    const MELT: f64 = 0.25;
    let all = 32.0 * step(bpm);
    let s = steady(&take("boil"), all + MELT, 6).peak_to(0.0).drive(Shape::Tube, 6.0).peak_to(0.0);
    let s = s.eq(420.0, 0.9, 3.0).highs(2500.0, 5.0).peak_to(0.0).space(&ROOM, -14.0).cut(0.0, all + MELT);
    // The end melts into the beginning, both at the power that they have together elsewhere.
    let end = s.clone().cut(all, MELT).map(|t, x| x.map(|v| v * (FRAC_PI_2 * t / MELT).cos()));
    let s = s.map(|t, x| x.map(|v| v * (FRAC_PI_2 * (t / MELT).min(1.0)).sin()));
    s.cut(0.0, all).add(&end, 0.0, 0.0).cut(0.0, all).peak_to(-1.0)
}

/// A valve opens for `seconds`: 0.16 is an open hat, 0.8 the whole breath of a machine.
pub fn steam(seconds: f64) -> Sound {
    let s = take("steam").pan(-0.7).add(&take("steam").speed(1.07).pan(0.7), 0.0, 0.0).high_pass(500.0).peak_to(0.0);
    let s = s.map(|t, x| x.map(|v| v * fall(t, seconds * 1.8))).drive(Shape::Tube, 6.0).peak_to(0.0);
    done(s.space(&ROOM, -11.0), 3.0, seconds)
}

/// The kettle: it wakes up more than an octave below, climbs for two thirds of the time and then screams on `note` (85 to
/// 96), until somebody takes it away after `seconds`. A riser that everybody knows.
pub fn whistle(note: f64, seconds: f64) -> Sound {
    const OWN: f64 = 90.46;
    // Long enough for the last part, in which it plays at full speed or above.
    let top = up(note - OWN);
    let long = steady(&take("whistle"), seconds * top.max(1.0) + 0.5, 7).width(0.6);
    let climb = seconds * 0.66;
    let mut place = 0.0;
    let mut rng = Rng::new(9);
    let mut shake = 0.0;
    let s = warp(long, |t| {
        shake += (rng.white() * 0.35 - shake) * 0.0006;
        place += top * up(-15.0 * (1.0 - rise(t, climb)) + 6.0 * shake) / SR;
        place - t
    });
    let steam = steady(&take("steam").cut(0.05, 0.4), seconds, 8).high_pass(2500.0).peak_to(0.0);
    let s = s.cut(0.0, seconds).peak_to(0.0).map(|t, x| x.map(|v| v * amp(-26.0 * (1.0 - rise(t, climb)))));
    let s = s.add(&steam.map(|t, x| x.map(|v| v * amp(-14.0 * (1.0 - t / seconds)))), 0.0, -17.0).peak_to(0.0);
    let s = s.drive(Shape::Tube, 5.0).peak_to(0.0).space(&PLATE, -12.0);
    s.high_pass(300.0).cut(0.0, seconds).fade_out(0.03).peak_to(-1.0)
}

// The cook ----------------------------------------------------------------------------------------------------------

/// A piece of a recording, `from` seconds from its beginning on, with a soft end.
fn bit(name: &str, from: f64, long: f64) -> Sound {
    let s = take(name).cut(from, long).fade_out(long * 0.6);
    if from > 0.0 { s.fade_in(0.002) } else { s }
}

/// What lies in front of the cook: the strokes of a lane, which take turns, and its level in dB.
fn thing(lane: char, soft: bool) -> (&'static [fn() -> Sound], f64) {
    match lane {
        // Heavy: the press, the door of the oven.
        'H' => (&[|| hammer(0.36), || hammer(0.3)], 0.0),
        'O' => (&[|| bit("door", 0.0, 0.4), || bit("door", 0.0, 0.3)], -2.0),
        // Steel: the anvil, a chain on its wheel, a ratchet.
        'A' if soft => {
            (&[|| anvil(0.0).cut(0.0, 0.3).fade_out(0.15), || anvil(0.2).cut(0.0, 0.22).fade_out(0.15)], -4.0)
        }
        'A' => (&[|| anvil(0.5).cut(0.0, 0.4).fade_out(0.25), || anvil(1.0).cut(0.0, 0.4).fade_out(0.25)], -5.0),
        'K' => (
            &[
                || bit("links", LINKS[0], 0.1),
                || bit("links", LINKS[1], 0.1),
                || bit("links", LINKS[2], 0.1),
                || bit("links", LINKS[3], 0.1),
                || bit("links", LINKS[4], 0.1),
            ],
            -7.0,
        ),
        'R' => (
            &[
                || bit("ratchet", CLICKS[0], 0.085),
                || bit("ratchet", CLICKS[1], 0.085),
                || bit("ratchet", CLICKS[2], 0.085),
                || bit("ratchet", CLICKS[3], 0.085),
                || bit("ratchet", CLICKS[4], 0.085),
            ],
            -7.0,
        ),
        // Pots that the other hand holds, now loosely and now tightly, and dull pans.
        'P' => (&[|| bit("pot", 0.0, 0.26), || bit("pot", 0.0, 0.13), || bit("pot", 0.0, 0.18)], -4.0),
        'D' => (&[|| bit("dull_a", 0.0, 0.2), || bit("dull_b", 0.0, 0.2)], -2.0),
        // Blades: on the board, along the steel.
        'C' => (&[|| bit("chop_a", 0.0, 0.2), || bit("chop_b", 0.0, 0.2)], -1.0),
        'W' => (&[|| bit("whet", 0.04, 0.22), || bit("whet", 0.06, 0.16)], -11.0),
        // Small things: forks, the timer, the igniter, a valve.
        'F' => (&[|| bit("fork_a", 0.0, 0.3), || bit("fork_b", 0.0, 0.3)], -8.0),
        'T' => (&[|| bit("tick", 0.0, 0.05), || bit("tick", TOCK, 0.07)], -9.0),
        'I' => (&[|| bit("spark", 0.0, 0.09)], -8.0),
        'S' => (&[|| bit("steam", 0.0, 0.14), || bit("steam", 0.2, 0.12)], -11.0),
        _ => panic!("the cook has no `{lane}`"),
    }
}

/// The cook plays with both hands. The lines are those of `drummer::play`: a lane, then a character per sixteenth, `X` an
/// accent, `x` a stroke, `o` a soft one, `g` a ghost, `2` to `8` as many strokes in one sixteenth.
///
/// The lanes: `H` the press, `O` the oven door, `A` the anvil, `K` a chain, `R` a ratchet, `P` pots, `D` dull pans, `C` a
/// knife on the board, `W` one on the steel, `F` forks, `T` the timer, `I` the igniter, `S` steam.
///
/// Accents and the timer are on time, everything else is up to 7 ms late, and every second sixteenth more, as `swing` says:
/// 0.5 is straight, 0.54 rolls. What rings on at the end goes to the beginning, so the piece plays in circles. It is dry;
/// `drummer::worn` gives it a room and presses it on tape.
pub fn hands(lines: &[&str], bpm: f64, swing: f64, seed: u64) -> Sound {
    let step = step(bpm);
    let mut rng = Rng::new(seed * 977 + 5);
    let mut out = Sound::default();
    let mut steps = 0;
    for line in lines {
        let (lane, row) = line.split_at(1);
        let lane = lane.chars().next().unwrap_or(' ');
        let row = row.chars().filter(|c| !" |".contains(*c));
        let mut last = 0;
        for (i, c) in row.enumerate() {
            steps = steps.max(i + 1);
            let all: Vec<(f64, f64)> = match c {
                'X' => vec![(0.0, 0.0)],
                'x' => vec![(0.0, -3.0)],
                'o' => vec![(0.0, -8.0)],
                'g' => vec![(0.0, -13.0)],
                '2'..='8' => {
                    let n = c as u32 - '0' as u32;
                    (0..n).map(|k| k as f64 / n as f64).map(|part| (part, -8.0 + 6.0 * part)).collect()
                }
                _ => vec![],
            };
            for (part, force) in all {
                let (takes, level) = thing(lane, force < -7.0);
                // Never the same stroke twice in a row, and each one has a side.
                last = (last + 1 + (rng.unit() * (takes.len().max(2) - 1) as f64) as usize) % takes.len();
                let side = if "HOC".contains(lane) { 0.0 } else { 0.35 * rng.white() };
                let hit = takes[last]().speed(up(0.3 * rng.white())).pan(side);
                // A soft stroke is a dull one.
                let hit = if force < -5.0 { hit.highs(5000.0, force * 0.4) } else { hit };
                let late = if force == 0.0 || lane == 'T' { 0.0 } else { 0.001 + 0.006 * rng.unit() };
                let late = late + if i % 2 == 1 && part == 0.0 { (2.0 * swing - 1.0) * step } else { 0.0 };
                out = out.add(&hit, (i as f64 + part) * step + late, level + force + 1.2 * rng.white());
            }
        }
    }
    let all = steps as f64 * step;
    circle(Sound::silence(all).add(&out, 0.0, 0.0), all)
}

/// A melody on the pans, `steps` sixteenths long: the place of every note in sixteenths, its pitch (see `pan`) and its force
/// in dB. Every stroke has another force, another place under the spoon and another moment, and the next one damps it. Plays
/// in circles.
pub fn tune(all: &[(f64, f64, f64)], steps: f64, bpm: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed * 571 + 9);
    let seconds = steps * step(bpm);
    let s = all.iter().enumerate().fold(Sound::silence(seconds), |s, (i, (at, note, force))| {
        let next = all.get(i + 1).map_or(steps + all[0].0, |n| n.0);
        let long = (next - at) * step(bpm) + 0.05;
        // A blow nearer to the rim is brighter.
        let hit = pan(note + 0.06 * rng.white()).highs(2600.0, 0.5 * force + 2.5 * rng.white());
        let hit = hit.cut(0.0, long).fade_out(0.07).pan(0.25 * rng.white());
        let late = if *force == 0.0 { 0.0 } else { 0.001 + 0.005 * rng.unit() };
        s.add(&hit, at * step(bpm) + late, force + rng.white())
    });
    circle(s, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_keeps_the_rules() {
        for (name, make) in LIST {
            let s = make();
            assert!((s.peak() - amp(-1.0)).abs() < 0.001, "{name}: peak {}", s.peak());
            for c in 0..2 {
                let mean = s.0.iter().map(|x| x[c] as f64).sum::<f64>() / s.0.len() as f64;
                assert!(mean.abs() < 0.002, "{name}: offset {mean}");
            }
            // Those that play in circles end where they begin. The others end in silence.
            let round = ["cook", "tune", "links", "clock", "boil"].contains(name);
            let end = s.0[s.0.len() - 12..].iter().flatten().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(round || end < 0.05, "{name}: ends at {end}");
        }
    }

    #[test]
    fn no_two_strokes_of_the_cook_are_alike() {
        // Four strokes on the same thing, a beat apart.
        for lane in "HOAKRPDCWFTIS".chars() {
            let s = hands(&[&format!("{lane} x... x... x... x...")], 120.0, 0.5, 1);
            let beat = |k: usize| &s.0[k * 24_000..k * 24_000 + 4_800];
            for (a, b) in [(0, 1), (1, 2), (2, 3)] {
                let far = beat(a).iter().zip(beat(b)).fold(0.0f32, |m, (x, y)| m.max((x[0] - y[0]).abs()));
                assert!(far > 0.02, "{lane}: strokes {a} and {b} are the same");
            }
        }
    }
}
