//! Breaks: two bars of a drummer, taken from a dusty record by a sampler of 1992. There is no recording behind them. The
//! skins, the wires under the snare drum, the cymbals, the microphones, the room, the tape, the record and the sampler are
//! computed here, stroke by stroke.
//!
//! Every break is exactly 32 sixteenths long and a loop. No stroke begins before its sixteenth, so a sampler can cut it
//! into 32 slices: that is what `slices` does.
use super::List;
use crate::desk::Bus;
use crate::dsp::{Biquad, Frame, Rng, SR, Shape, Sound, Squash, amp, chain, fall, frames, rise};
use crate::notation::{Part, Score, inst};
use crate::space::{Room, echo, fold};
use pf_model::sampler;
use std::f64::consts::{PI, TAU};

pub const LIST: List =
    &[("dusty", || dusty(128.0)), ("tight", || tight(130.0)), ("rush", || rush(165.0)), ("broken", || broken(140.0))];

/// Adds a track that plays a break in pieces: `"0:4 4:4 8 8r 10:2"`. A number is the sixteenth of the break where a note
/// begins, and `0:32` is all of it. The rows of `Beat` in the functions below say which drum is where. The name begins with
/// "Break", as that of a kick begins with "Kick": in a song that swings, the break then does it too. A break made for
/// another tempo is played faster or slower, so higher or lower.
pub fn slices<'a>(s: &'a mut Score, name: &str, sound: Sound) -> Part<'a> {
    if !name.starts_with("Break") {
        s.errors.push(format!("{name}: the name of a break begins with \"Break\""));
    }
    let tune = 12.0 * (s.p.tempo.bpm() * sound.seconds() / 480.0).log2();
    s.play(name, sound)
        .set(inst(sampler::TUNE), tune as f32)
        // As long as the note, and one note at a time.
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.015)
        .bus(Bus::Drums)
}

/// What the drummer plays: a character for every sixteenth. 1 to 9 is the force of a stroke, `.` a rest.
#[derive(Clone, Copy)]
struct Beat {
    /// The tempo at which the drummer played. The sampler plays it faster and higher.
    tempo: f64,
    kick: &'static str,
    snare: &'static str,
    /// The snare drum again, half a sixteenth later.
    again: &'static str,
    /// `o` is open until the next stroke.
    hat: &'static str,
    ride: &'static str,
    tom: &'static str,
    /// How much every second sixteenth is late, as a share of one.
    swing: f64,
    /// How late a hand may be, in seconds, and how late the snare drum always is.
    loose: f64,
    lazy: f64,
}

/// Nobody plays.
const REST: Beat = Beat {
    tempo: 100.0,
    kick: "",
    snare: "",
    again: "",
    hat: "",
    ride: "",
    tom: "",
    swing: 0.0,
    loose: 0.0,
    lazy: 0.0,
};

struct Stroke {
    at: usize,
    force: f64,
    what: char,
}

/// The strokes of one row. `step` is a sixteenth in frames, `shift` moves the row by a part of it, `lag` by seconds.
fn strokes(row: &str, b: &Beat, step: f64, shift: f64, lag: f64, rng: &mut Rng) -> Vec<Stroke> {
    let row = row.chars().filter(|c| !" |".contains(*c)).enumerate();
    row.filter(|(_, c)| *c != '.')
        .map(|(i, what)| {
            let force = what.to_digit(10).unwrap_or(7) as f64 / 9.0 * (1.0 + 0.08 * rng.white());
            // Never early, or a slice would begin behind its stroke. What is quiet is played less exactly.
            let late = 0.0012 + lag + b.loose * (1.15 - force).clamp(0.1, 1.0) * rng.unit();
            let swing = if i % 2 == 1 { b.swing } else { 0.0 };
            Stroke { at: ((i as f64 + shift + swing) * step + late * SR) as usize, force, what }
        })
        .collect()
}

// Bodies that ring ---------------------------------------------------------------------------------------------------

/// One way in which a body can swing.
#[derive(Clone, Copy)]
struct Mode {
    hz: f64,
    /// Seconds until -60 dB.
    decay: f64,
    level: f64,
    /// In turns.
    phase: f64,
}

/// What a body does after a blow: all its modes together, eight at a time.
fn ring(modes: &[Mode], seconds: f64) -> Vec<f32> {
    let mut out = vec![0.0f32; frames(seconds)];
    for eight in modes.chunks(8) {
        let lane = |f: &dyn Fn(&Mode) -> f64| -> [f32; 8] {
            std::array::from_fn(|i| eight.get(i).map_or(0.0, |m| f(m) as f32))
        };
        let shrink = |m: &Mode| 10f64.powf(-3.0 / (m.decay * SR));
        let c = lane(&|m| shrink(m) * (TAU * m.hz / SR).cos());
        let s = lane(&|m| shrink(m) * (TAU * m.hz / SR).sin());
        let mut x = lane(&|m| m.level * (TAU * m.phase).sin());
        let mut y = lane(&|m| m.level * (TAU * m.phase).cos());
        let longest = eight.iter().fold(0.0, |a: f64, m| a.max(m.decay));
        for o in out.iter_mut().take(frames(longest * 1.3)) {
            let mut sum = 0.0;
            for i in 0..8 {
                sum += x[i];
                let turned = x[i] * c[i] + y[i] * s[i];
                y[i] = y[i] * c[i] - x[i] * s[i];
                x[i] = turned;
            }
            *o += sum;
        }
    }
    out
}

/// Reads `x` at other places: `at` turns the frame that is wanted into the one that is there.
fn warp(x: &[f32], at: impl Fn(f64) -> f64) -> Vec<f32> {
    let get = |i: isize| usize::try_from(i).ok().and_then(|i| x.get(i)).copied().unwrap_or(0.0) as f64;
    (0..x.len())
        .map(|i| {
            let p = at(i as f64);
            let (k, t) = (p.floor() as isize, p - p.floor());
            let [a, b, c, d] = [get(k - 1), get(k), get(k + 1), get(k + 2)];
            let (m, n, w) = ((c - a) / 2.0, (d - b) / 2.0, b - c);
            ((((2.0 * w + m + n) * t - 3.0 * w - 2.0 * m - n) * t + m) * t + b) as f32
        })
        .collect()
}

/// A skin under a hard blow is tighter at first: it begins higher by the share `by` and is back after about `seconds`.
fn bend(x: &[f32], by: f64, seconds: f64) -> Vec<f32> {
    let n = seconds * SR;
    warp(x, |i| i + by * n * (1.0 - (-i / n).exp()))
}

/// Bessel function of the first kind: how far a round skin swings, from its middle to its rim.
fn bessel(m: usize, x: f64) -> f64 {
    const N: usize = 80;
    let turn = |k: usize| PI * (k as f64 + 0.5) / N as f64;
    (0..N).map(|k| (m as f64 * turn(k) - x * turn(k).sin()).cos()).sum::<f64>() / N as f64
}
/// The lowest zero of all: there lies the rim in the deepest mode.
const DEEPEST: f64 = 2.4048;

/// The modes of a round skin, from low to high: how many lines through the middle rest, and which zero lies at the rim.
struct Skin(Vec<(usize, f64)>);

/// A blow on a skin.
#[derive(Clone, Copy)]
struct Blow {
    /// The deepest note of the skin, how long it rings, and how much shorter the others do: a mode of `damp` Hz loses 60 dB
    /// within a second by itself.
    hz: f64,
    long: f64,
    damp: f64,
    /// Where the stick and the microphone are: distance from the middle, 1 is the rim.
    place: f64,
    ear: f64,
    /// How long the stick stays on the skin, in seconds.
    soft: f64,
    /// How much less the higher modes are heard: 1 is 6 dB per octave.
    tilt: f64,
}

impl Skin {
    fn new() -> Self {
        const STEP: f64 = 0.1;
        let mut all = vec![];
        for m in 0..56 {
            let mut x = m as f64 + 1.0;
            let mut y = bessel(m, x);
            while x < 58.0 {
                let next = bessel(m, x + STEP);
                if y * next < 0.0 {
                    all.push((m, x + STEP * y / (y - next)));
                }
                (x, y) = (x + STEP, next);
            }
        }
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        Self(all)
    }
    fn hit(&self, b: Blow, rng: &mut Rng) -> Vec<Mode> {
        // The way around the drum from the stick to the microphone.
        let turn = rng.unit() * TAU;
        let mut all = vec![];
        for &(m, zero) in &self.0 {
            let hz = b.hz * zero / DEEPEST;
            let shape = bessel(m, zero * b.place) * bessel(m, zero * b.ear) * zero;
            let level = shape * (DEEPEST / zero).powf(1.0 + b.tilt) / (1.0 + (hz * b.soft).powi(2));
            let decay = 1.0 / (1.0 / b.long + hz / b.damp);
            if m == 0 {
                // The round modes move air and are over sooner.
                all.push(Mode { hz, decay: decay * 0.7, level, phase: 0.0 });
            } else {
                // No skin is equally tight all around: the others come in pairs that beat.
                let (s, c) = (m as f64 * turn).sin_cos();
                all.push(Mode { hz: hz * 0.994, decay, level: level * 2.0 * c * c, phase: 0.0 });
                all.push(Mode { hz: hz * 1.006, decay, level: level * 2.0 * s * c, phase: 0.0 });
            }
        }
        all
    }
}

/// A short burst of noise between `low` and `high` Hz.
fn burst(seconds: f64, low: f64, high: f64, rng: &mut Rng) -> Vec<f32> {
    let mut f = [Biquad::pass(low, true), Biquad::pass(high, false)];
    (0..frames(seconds * 1.2))
        .map(|i| {
            let t = i as f64 / SR;
            (chain(&mut f, rng.white()) * fall(t, seconds) * rise(t, 0.0002)) as f32
        })
        .collect()
}

// The drums ----------------------------------------------------------------------------------------------------------

/// One microphone over the whole loop. What rings over the end is heard at the beginning.
#[derive(Clone)]
struct Stem(Vec<f32>);

impl Stem {
    fn new(len: usize) -> Self {
        Self(vec![0.0; len])
    }
    fn add(&mut self, at: usize, y: &[f32], gain: f64) {
        let n = self.0.len();
        for (i, y) in y.iter().enumerate() {
            self.0[(at + i) % n] += *y * gain as f32;
        }
    }
    fn high_pass(mut self, hz: f64) -> Self {
        let mut f = [Biquad::pass(hz, true); 2];
        for _ in 0..2 {
            self.0.iter().for_each(|x| _ = chain(&mut f, *x as f64));
        }
        self.0.iter_mut().for_each(|x| *x = chain(&mut f, *x as f64) as f32);
        self
    }
    /// The loudest blow gets the level 1.
    fn even(mut self) -> Self {
        let peak = self.0.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
        self.0.iter_mut().for_each(|x| *x /= peak);
        self
    }
}

fn peak(x: &[f32]) -> f64 {
    x.iter().fold(1e-9f32, |a, x| a.max(x.abs())) as f64
}

/// The drums, and how they are tuned.
#[derive(Clone, Copy)]
struct Kit {
    /// Deepest note of the kick drum and of the snare drum as the drummer heard them, and how long they ring.
    kick: (f64, f64),
    snare: (f64, f64),
    /// How dark the skin of the snare drum is: 1 loses 6 dB per octave more than 0.
    dark: f64,
    /// How firmly the wires lie on the lower skin of the snare drum: 1 is normal, 3 is short and dry.
    wires: f64,
    /// Level of the metal rim when the stick hits it together with the skin.
    rim: f64,
}

fn kick(k: &Kit, skin: &Skin, hits: &[Stroke], len: usize, rng: &mut Rng) -> Stem {
    let mut out = Stem::new(len);
    let (hz, long) = k.kick;
    for h in hits {
        // The foot hits another place each time, and what is soft stays longer on the skin.
        let blow = Blow {
            hz: hz * (1.0 + 0.01 * rng.white()),
            long,
            damp: 70.0,
            place: 0.1 + 0.25 * rng.unit(),
            ear: 0.3 + 0.3 * rng.unit(),
            soft: 0.0036 - 0.0020 * h.force,
            tilt: 0.5,
        };
        let mut modes = skin.hit(blow, rng);
        // The front skin and the wooden shell.
        let top = modes[0].level;
        for (ratio, level) in [(1.7, 0.3), (2.6, 0.22), (4.3, 0.15), (6.1, 0.12)] {
            let hz = hz * ratio * (1.0 + 0.03 * rng.white());
            let level = top * level * (0.6 + 0.8 * rng.unit());
            modes.push(Mode { hz, decay: 1.0 / (1.0 / long + hz / 60.0), level, phase: 0.0 });
        }
        let y = bend(&ring(&modes, long), 0.25 * h.force, 0.012);
        let gain = h.force / peak(&y);
        out.add(h.at, &y, gain);
        // Felt on a dry skin.
        out.add(h.at, &burst(0.02, 900.0, 3000.0, rng), 0.9 * h.force.powf(1.6));
    }
    out.even()
}

/// The snare drum without its wires, and how the lower skin moves: four of its modes.
fn snare(k: &Kit, skin: &Skin, hits: &[Stroke], len: usize, rng: &mut Rng) -> (Stem, Vec<Stem>) {
    let mut out = Stem::new(len);
    let mut ways = vec![Stem::new(len); 4];
    let (hz, long) = k.snare;
    let mut left = true;
    for h in hits {
        let f = h.force;
        // The hands take turns in every row, and hard strokes are for the right one.
        left = !left && f < 0.85;
        // Hard strokes land near the middle, ghosts near the rim, and the left hand always a little further out.
        let place = if f > 0.6 { 0.1 } else { 0.35 } + if left { 0.15 } else { 0.0 } + 0.2 * rng.unit();
        let blow = Blow {
            hz: hz * (1.0 + 0.006 * rng.white()),
            long,
            damp: 75.0,
            place,
            ear: 0.7 + 0.15 * rng.unit(),
            soft: (0.0009 - 0.0005 * f) * if left { 1.4 } else { 1.0 },
            tilt: k.dark,
        };
        let mut modes = skin.hit(blow, rng);
        modes[0].level *= 1.5;
        let top = modes[0].level.abs();
        // Air couples both skins. Against each other they swing faster.
        modes.push(Mode { hz: hz * 1.78, decay: long * 0.6, level: top * 0.35, phase: 0.0 });
        let sway = [modes[0], modes[1], modes[5], modes[modes.len() - 1]];
        if f > 0.7 {
            // The stick hits the rim as well.
            for r in [4.6, 5.42, 6.3, 7.7, 8.9, 10.1, 12.2, 13.6, 17.3] {
                modes.push(Mode {
                    hz: hz * r * (1.0 + 0.01 * rng.white()),
                    decay: 0.12 / (1.0 + 0.1 * r),
                    level: k.rim * top * (0.6 + 0.4 * rng.white()) / (1.0 + 0.05 * r),
                    phase: rng.unit(),
                });
            }
        }
        let y = bend(&ring(&modes, long), 0.06 * f, 0.010);
        out.add(h.at, &y, f.powi(2) / peak(&y));
        out.add(h.at, &burst(0.012, 1500.0, 3000.0 + 4000.0 * f, rng), 0.45 * f.powi(2));
        for (way, m) in ways.iter_mut().zip(sway) {
            // The lower skin is thin and nobody dampens it.
            way.add(h.at, &ring(&[Mode { decay: 0.45, level: m.level / top, ..m }], 0.5), f.powf(1.4));
        }
    }
    (out.even(), ways)
}

/// The wires lie on the lower skin. When it swings, they fly off, fall back and hit it, thousands of times. `ways` is how
/// the skin moves. Two microphones.
fn rattle(k: &Kit, skin: &Skin, ways: &[Stem], rng: &mut Rng) -> [Stem; 2] {
    const WIRES: usize = 20;
    let len = ways[0].0.len();
    let mut out = vec![vec![[0.0f32; 2]; len]; 2];
    for j in 0..WIRES {
        // The place of the wire, and with it how much each mode moves it.
        let share = [0.9 + 0.1 * rng.unit(), 0.35 * rng.white(), 0.35 * rng.white(), 0.8 + 0.2 * rng.unit()];
        let pull = 4e4 * k.wires * (0.8 + 0.4 * rng.unit());
        let spring = (TAU * (150.0 + 40.0 * rng.unit())).powi(2) * k.wires.sqrt();
        let bounce = 0.25 + 0.2 * rng.unit();
        let (mut z, mut v, mut last) = (0.0, 0.0, 0.0);
        // Twice around: the first time only to know what comes before the beginning.
        for i in 0..2 * len {
            let y: f64 = ways.iter().zip(share).map(|(w, s)| w.0[i % len] as f64 * s).sum();
            let up = (y - last) * SR;
            last = y;
            v -= (pull + spring * z) / SR;
            z += v / SR;
            if z < y {
                let hit = (up - v).max(0.0);
                let hard = hit > 12.0;
                (z, v) = (y, if hard { up + bounce * hit } else { up });
                if i >= len && hard {
                    out[j / 2 % 2][i - len][j % 2] += (hit / 1000.0) as f32;
                }
            }
        }
    }
    // Each of the small blows rings in the lower skin for a moment.
    let mut wet = [Stem::new(len), Stem::new(len)];
    for blows in &out {
        let mut ear = |place: f64| {
            let blow = Blow {
                hz: 1.35 * k.snare.0,
                long: 0.10,
                damp: 230.0,
                place,
                ear: 0.3 + 0.4 * rng.unit(),
                soft: 0.00008,
                tilt: -0.7,
            };
            ring(&skin.hit(blow, rng), 0.1)
        };
        let ears: Vec<Frame> = ear(0.25).into_iter().zip(ear(0.6)).map(|(a, b)| [a, b]).collect();
        for (i, x) in fold(blows, &ears).into_iter().enumerate() {
            wet[0].0[i % len] += x[0];
            wet[1].0[i % len] += x[1];
        }
    }
    // The blows come from one side only. What is left of that is far below the drum.
    wet = wet.map(|w| w.high_pass(180.0));
    let top = peak(&wet[0].0).max(peak(&wet[1].0)) as f32;
    wet.iter_mut().flat_map(|w| &mut w.0).for_each(|x| *x /= top);
    wet
}

/// The modes of a cymbal: hundreds, as many in every stretch of the scale, the loudest around `main` Hz. `long` is how
/// long the lowest and the highest ring.
fn cymbal(count: usize, (low, main, high): (f64, f64, f64), long: (f64, f64), seed: u64) -> Vec<Mode> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|i| {
            let x = (i as f64 + rng.unit()) / count as f64;
            let hz = low + (high - low) * x;
            // Thin at the bottom, and high up the air takes it.
            let shape = 1.0 / (1.0 + (main / hz).powi(2)) / (1.0 + (hz / main / 1.8).powi(4));
            let level = shape * amp(3.0 * rng.white());
            Mode { hz, decay: long.0 * (long.1 / long.0).powf(x), level, phase: 0.0 }
        })
        .collect()
}

/// A stroke on a cymbal: never the same place twice, and what is soft is dull. `shut` is how soon it is over if somebody
/// holds it, in seconds.
fn touch(cymbal: &[Mode], force: f64, shut: f64, rng: &mut Rng) -> Vec<Mode> {
    let bright = 3000.0 + 9000.0 * force;
    cymbal
        .iter()
        .map(|m| Mode {
            decay: 1.0 / (1.0 / m.decay + 1.0 / shut),
            level: m.level * rng.white() * 1.6 * (-m.hz / bright).exp(),
            phase: rng.unit(),
            ..*m
        })
        .collect()
}

fn hat(hits: &[Stroke], len: usize, rng: &mut Rng) -> Stem {
    let plates = cymbal(1400, (300.0, 5000.0, 12_000.0), (0.45, 0.45), 21);
    let mut out = Stem::new(len);
    for (i, h) in hits.iter().enumerate() {
        let gain = h.force.powf(1.1);
        if h.what == 'o' {
            let mut y = ring(&touch(&plates, h.force, 0.8, rng), 0.5);
            // The foot shuts it at the next stroke.
            let next = hits.get(i + 1).map_or(hits[0].at + len, |n| n.at) - h.at;
            for (i, y) in y.iter_mut().enumerate().skip(next) {
                *y *= fall((i - next) as f64 / SR, 0.05) as f32;
            }
            out.add(h.at, &y, gain * 0.8);
        } else {
            // The foot does not always press equally hard, and between the plates there is some air.
            let shut = 0.07 + 0.05 * rng.unit();
            out.add(h.at, &ring(&touch(&plates, h.force, shut, rng), 0.2), gain);
            out.add(h.at, &ring(&touch(&plates, h.force * 0.5, 0.3, rng), 0.3), gain * 0.22);
        }
        out.add(h.at, &wood(rng), gain * 4.0);
    }
    out.even()
}

/// The tip of the stick on bronze.
fn wood(rng: &mut Rng) -> Vec<f32> {
    let tones = [(900.0, 0.8), (1700.0, 1.0), (2900.0, 0.8), (4300.0, 0.5)];
    ring(
        &tones.map(|(hz, level)| Mode { hz: hz * (1.0 + 0.06 * rng.white()), decay: 0.008, level, phase: rng.unit() }),
        0.01,
    )
}

fn ride(hits: &[Stroke], len: usize, rng: &mut Rng) -> Stem {
    let plate = cymbal(1500, (250.0, 2800.0, 9000.0), (2.4, 0.9), 34);
    // Where the tip lands, some modes answer more than others: the ping.
    let ping = cymbal(24, (1700.0, 2500.0, 4000.0), (0.5, 0.25), 35);
    let mut out = Stem::new(len);
    for h in hits {
        let gain = h.force.powf(1.1);
        out.add(h.at, &ring(&touch(&plate, h.force, 3.0, rng), 1.2), gain * 0.35);
        out.add(h.at, &ring(&touch(&ping, 1.0, 3.0, rng), 0.5), gain * 2.0);
        out.add(h.at, &wood(rng), gain * 3.0);
    }
    out.even()
}

fn tom(skin: &Skin, hits: &[Stroke], len: usize, rng: &mut Rng) -> Stem {
    let mut out = Stem::new(len);
    for h in hits {
        let place = 0.15 + 0.25 * rng.unit();
        let soft = 0.0016 - 0.0008 * h.force;
        let blow = Blow { hz: 74.0, long: 0.9, damp: 70.0, place, ear: 0.6, soft, tilt: 0.7 };
        let y = bend(&ring(&skin.hit(blow, rng), 0.7), 0.12 * h.force, 0.03);
        out.add(h.at, &y, h.force.powf(1.2) / peak(&y));
    }
    out.even()
}

// The record ---------------------------------------------------------------------------------------------------------

/// What the microphones above the drums hear beside the drums: the floor, the wall behind the drummer, the ceiling.
const BOOTH: Room =
    Room { gap: 0.0012, bloom: 0.002, decay: [0.35, 0.32, 0.26, 0.18], low: 60.0, high: 8_000.0, early: (0, 0.0) };
/// The far end of the same room.
const DEN: Room =
    Room { gap: 0.007, bloom: 0.012, decay: [0.8, 0.8, 0.65, 0.4], low: 70.0, high: 7000.0, early: (0, 0.0) };

/// Runs `f` over a loop as if it had been running for ever.
fn lap(x: &[Frame], f: impl FnOnce(Sound) -> Sound) -> Vec<Frame> {
    let (n, before, after) = (x.len(), frames(1.5).min(x.len()), 4000.min(x.len()));
    let all = x[n - before..].iter().chain(x).chain(&x[..after]).copied().collect();
    f(Sound(all)).0[before..before + n].to_vec()
}

/// Overdrive by loudness: the mean level goes to `mean` dB below the ceiling, and what is louder bends.
fn hot(s: Sound, mean: f64, by: Shape) -> Sound {
    let power = s.0.iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>() / (2 * s.0.len()) as f64;
    s.gain(mean - 10.0 * power.max(1e-12).log10()).drive(by, 0.0)
}

/// What a room answers to a loop.
fn around(x: &[Frame], r: &Room, seed: u64) -> Vec<Frame> {
    let mut out = vec![[0.0f32; 2]; x.len()];
    for (i, y) in fold(x, &echo(r, seed).0).into_iter().enumerate() {
        let o = &mut out[i % x.len()];
        *o = [o[0] + y[0], o[1] + y[1]];
    }
    out
}

/// Lays one drum into a stereo picture: `gain` in dB, `side` from -1 to 1, `late` in seconds (the way to the microphone).
fn lay(to: &mut [Frame], x: &Stem, gain: f64, side: f64, late: f64) {
    let n = to.len();
    let level = [amp(gain) * (1.0 - 0.45 * side.max(0.0)), amp(gain) * (1.0 + 0.45 * side.min(0.0))];
    for c in 0..2 {
        // The ear further away hears it a little later.
        let away = if c == 0 { side.max(0.0) } else { (-side).max(0.0) };
        let shift = frames(late + 0.0004 * away);
        for (i, v) in x.0.iter().enumerate() {
            to[(i + shift) % n][c] += *v * level[c] as f32;
        }
    }
}

/// How loud each drum is in each of the three pairs of microphones, in dB: at the drum, above the drums, in the room.
#[derive(Clone, Copy)]
struct Mix {
    kick: [f64; 3],
    skin: [f64; 3],
    wire: [f64; 3],
    hat: [f64; 3],
    ride: [f64; 3],
    tom: [f64; 3],
    /// Level of the room behind it all, pressed hard.
    hall: f64,
    /// Everything above 800 Hz by this many dB, before the tape.
    top: f64,
}
const MIX: Mix = Mix {
    kick: [0.0, -9.0, -3.0],
    skin: [0.0, -4.0, 0.0],
    wire: [-11.0, -10.0, -9.0],
    hat: [-36.0, -22.0, -19.0],
    ride: [-34.0, -20.0, -18.0],
    tom: [-2.0, -8.0, -4.0],
    hall: 0.4,
    top: 6.0,
};

fn play(bpm: f64, b: &Beat, k: &Kit, m: &Mix) -> Sound {
    let out = frames(480.0 / bpm);
    let pitch = (bpm / b.tempo).clamp(1.0, 1.5);
    let len = (out as f64 * pitch).round() as usize;
    let pitch = len as f64 / out as f64;
    let step = len as f64 / 32.0;
    let mut rng = Rng::new(b.tempo as u64);
    let skin = Skin::new();
    let kicks = kick(k, &skin, &strokes(b.kick, b, step, 0.0, 0.0, &mut rng), len, &mut rng);
    let mut hits = strokes(b.snare, b, step, 0.0, b.lazy, &mut rng);
    hits.extend(strokes(b.again, b, step, 0.5, 0.0, &mut rng));
    let (skins, mut ways) = snare(k, &skin, &hits, len, &mut rng);
    let toms = tom(&skin, &strokes(b.tom, b, step, 0.0, 0.0, &mut rng), len, &mut rng);
    // The other drums shake the wires as well.
    ways[0].add(0, &kicks.0, 0.3);
    ways[0].add(0, &toms.0, 0.3);
    let wires = rattle(k, &skin, &ways, &mut rng);
    let hats = hat(&strokes(b.hat, b, step, 0.0, 0.0, &mut rng), len, &mut rng);
    let rides = ride(&strokes(b.ride, b, step, 0.0, 0.0, &mut rng), len, &mut rng);

    // Three pairs of microphones: at the drums, above them, and at the far end of the room.
    let mut mics = vec![vec![[0.0f32; 2]; len]; 3];
    let all = [
        (&kicks, m.kick, -0.1),
        (&skins, m.skin, 0.15),
        (&wires[0], m.wire, -0.2),
        (&wires[1], m.wire, 0.3),
        (&hats, m.hat, 0.5),
        (&rides, m.ride, -0.5),
        (&toms, m.tom, -0.35),
    ];
    for (i, (drum, level, side)) in all.into_iter().enumerate() {
        // Not all drums are equally far from the microphones above them.
        let away = 0.0022 + 0.0003 * (i * 5 % 7) as f64;
        for (k, mic) in mics.iter_mut().enumerate() {
            lay(mic, drum, level[k], side * [0.3, 1.0, 0.6][k], [0.0, away, 0.0][k]);
        }
    }
    let booth = around(&mics[1], &BOOTH, 7);
    // The room is pressed hard: it comes up between the strokes.
    let hall = lap(&around(&mics[2], &DEN, 3), |s| {
        s.peak_to(0.0).squash(Squash { threshold: -30.0, ratio: 10.0, attack: 0.002, release: 0.25 }).peak_to(0.0)
    });
    let kit: Vec<Frame> = (0..len)
        .map(|i| [0, 1].map(|c| mics[0][i][c] + mics[1][i][c] * 0.6 + booth[i][c] * 0.9 + hall[i][c] * m.hall as f32))
        .collect();
    // Tape, record and sampler.
    let dust = dust(len, &mut rng);
    let glued = lap(&kit, |s| {
        let s = hot(s.highs(800.0, m.top), -12.0, Shape::Tube);
        let s = s.squash(Squash { threshold: -17.0, ratio: 4.0, attack: 0.003, release: 0.08 });
        hot(s.highs(3000.0, 3.0), -8.0, Shape::Tanh)
            .highs(3000.0, -3.0)
            .eq(110.0, 0.8, 1.5)
            .low_pass(8500.0)
            .width(0.75)
            .peak_to(-2.0)
    });
    let record: Vec<Frame> = glued.iter().zip(&dust).map(|(x, d)| [x[0] + d[0], x[1] + d[1]]).collect();
    let before = frames(1.5).min(len);
    let all: Vec<Frame> = record[len - before..].iter().chain(&record).chain(&record[..4000]).copied().collect();
    let sampled = Sound(all).speed(pitch).low_pass(10_500.0).crush(12.0, 26_040.0);
    let played = hot(sampled, -12.0, Shape::Tanh).low_pass(12_500.0);
    let from = (before as f64 / pitch).round() as usize;
    Sound(played.0[from..from + out].to_vec()).peak_to(-1.0)
}

/// What lies on the record: hiss, and some crackle.
fn dust(len: usize, rng: &mut Rng) -> Vec<Frame> {
    let mut out: Vec<Frame> = (0..len).map(|_| [rng.white() as f32 * 0.006, rng.white() as f32 * 0.006]).collect();
    for _ in 0..(len as f64 / SR * 14.0) as usize {
        let at = (rng.unit() * len as f64) as usize;
        let (size, hz) = (0.015 + 0.12 * rng.unit().powi(4), 1500.0 + 3000.0 * rng.unit());
        let side = rng.unit();
        for (i, y) in ring(&[Mode { hz, decay: 0.0012, level: size, phase: 0.2 }], 0.002).into_iter().enumerate() {
            let x = &mut out[(at + i) % len];
            *x = [x[0] + y * side as f32, x[1] + y * (1.0 - side) as f32];
        }
    }
    out
}

/// Funky and loose, for everything that has to swing: breakbeat and slow rave.
pub fn dusty(bpm: f64) -> Sound {
    let beat = Beat {
        tempo: 101.0,
        kick: "9... ..6. .8.. .... | 8..6 .... ..9. .5..",
        snare: ".... 9..3 ..2. 9..4 | .... 9.3. .4.. 9.35",
        again: ".... .... .... .... | .... .... .... ...3",
        hat: "7.52 7.5. 8.51 7.52 | 7.5. 7.53 8.5. 7.o.",
        swing: 0.07,
        loose: 0.010,
        lazy: 0.004,
        ..REST
    };
    let kit = Kit { kick: (46.0, 0.65), snare: (164.0, 0.36), dark: 0.5, wires: 1.7, rim: 0.25 };
    play(bpm, &beat, &kit, &MIX)
}

/// Dry and hard, straight on the beat, for electro and big beat.
pub fn tight(bpm: f64) -> Sound {
    let beat = Beat {
        tempo: 114.0,
        kick: "9..7 .... ..9. .... | 9.6. ...8 ..9. ..5.",
        snare: ".... 9... .... 9..2 | .... 9... .2.. 9..4",
        hat: "8.6. 8.6. 8.6. 8.6. | 8.6. 8.6. 8.6. 8.o.",
        swing: 0.02,
        loose: 0.006,
        lazy: 0.002,
        ..REST
    };
    let kit = Kit { kick: (50.0, 0.45), snare: (174.0, 0.28), dark: 0.5, wires: 2.8, rim: 0.4 };
    play(bpm, &beat, &kit, &Mix { hall: 0.25, top: 6.5, ..MIX })
}

/// Fast, with a ride and a busy left hand, for 160 to 172 BPM.
pub fn rush(bpm: f64) -> Sound {
    let beat = Beat {
        tempo: 118.0,
        kick: "9... .... .8.5 .... | ..8. .... .9.. ..5.",
        snare: ".... 9..4 .2.. 9.3. | .4.. 9.2. .3.. 9.25",
        again: ".... .... .... .... | .... .... ...2 ...4",
        hat: ".... 4... .... 4... | .... 4... .... 4...",
        ride: "8.6. 7.6. 8.6. 7.6. | 8.6. 7.6. 8.6. 7.6.",
        swing: 0.04,
        loose: 0.005,
        lazy: 0.001,
        ..REST
    };
    let kit = Kit { kick: (39.0, 0.75), snare: (146.0, 0.42), dark: 0.5, wires: 1.5, rim: 0.25 };
    let mix = Mix { kick: [3.0, -6.0, 0.0], ride: [-38.0, -22.0, -21.0], hat: [-38.0, -24.0, -24.0], top: 4.5, ..MIX };
    play(bpm, &beat, &kit, &mix)
}

/// Syncopated and dark: a deep kit in a loud room. The snare drum comes too early and too late.
pub fn broken(bpm: f64) -> Sound {
    let beat = Beat {
        tempo: 122.0,
        kick: "9... .7.. ...8 .... | .6.. ..9. .... 8..5",
        snare: ".... 9... ..8. ...3 | 2... 9..3 .... .9..",
        again: ".... .... .... ...2 | .... .... .... ....",
        hat: "6.4. 6.4o .... 6.4. | 6.4. 6.4. 6.o. ..4.",
        tom: ".... .... .... .... | .... .... ..7. ..8.",
        swing: 0.05,
        loose: 0.006,
        lazy: 0.004,
        ..REST
    };
    let kit = Kit { kick: (43.0, 0.75), snare: (152.0, 0.42), dark: 0.4, wires: 1.4, rim: 0.3 };
    let mix = Mix { hat: [-34.0, -20.0, -18.0], hall: 0.7, top: 7.5, ..MIX };
    play(bpm, &beat, &kit, &mix)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pf_model::Scale;

    /// All of them, at tempi that do not divide evenly.
    fn all() -> [(f64, Sound); 5] {
        [
            (127.3, dusty(127.3)),
            (90.0, dusty(90.0)),
            (130.0, tight(130.0)),
            (171.0, rush(171.0)),
            (139.9, broken(139.9)),
        ]
    }

    #[test]
    fn breaks_are_loops_of_two_bars() {
        for (bpm, s) in all() {
            assert_eq!(s.0.len(), frames(480.0 / bpm), "{bpm}");
            assert!((s.peak() - amp(-1.0)).abs() < 1e-3, "{bpm}: peak {}", s.peak());
            let mean = s.0.iter().map(|x| (x[0] + x[1]) as f64).sum::<f64>() / s.0.len() as f64;
            assert!(mean.abs() < 0.004, "{bpm}: offset {mean}");
            // The step over the seam is one like many others.
            let step = |a: &Frame, b: &Frame| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
            let mut steps: Vec<f32> = s.0.windows(2).map(|w| step(&w[0], &w[1])).collect();
            steps.sort_by(f32::total_cmp);
            let seam = step(&s.0[s.0.len() - 1], &s.0[0]);
            assert!(seam <= steps[steps.len() * 99 / 100], "{bpm}: a step of {seam} at the seam");
        }
    }

    #[test]
    fn strokes_are_never_early() {
        let beat = Beat { tempo: 100.0, kick: "9999 9999 | 1111 1111", swing: 0.0, loose: 0.01, ..REST };
        let step = SR * 0.15;
        for (i, s) in strokes(beat.kick, &beat, step, 0.0, 0.0, &mut Rng::new(1)).iter().enumerate() {
            let late = (s.at as f64 - i as f64 * step) / SR;
            assert!((0.001..0.015).contains(&late), "{i}: {late}");
        }
    }

    #[test]
    fn slices_follow_the_song() {
        let mut s = Score::new("t", "", 140.0, "F", Scale::Minor, 550);
        slices(&mut s, "Break", Sound::silence(480.0 / 70.0)).pat("A", &["0:4 4:4 8:4 12:4"]);
        assert_eq!(s.errors, Vec::<String>::new());
        let t = &s.p.tracks[0];
        assert!((t.base_value(inst(sampler::TUNE)).unwrap() - 12.0).abs() < 1e-3);
        // Every sixteenth that swings has a note of its own.
        assert_eq!(t.patterns[0].notes.len(), 16);
        slices(&mut s, "Drums", Sound::silence(4.0));
        assert_eq!(s.errors.len(), 1);
    }
}
