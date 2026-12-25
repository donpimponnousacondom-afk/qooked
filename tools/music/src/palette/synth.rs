//! Everything that plays chords and atmosphere. An instrument here is a finished track: a tone that we compute, the sampler
//! that plays it, its effects, its group and its rooms on the desk. The song gives it notes and moves its filter:
//!
//!     synth::pad_dark(&mut s, "Pad").pat("A", &["E3,B3,G4:32"]).auto(inst(sampler::CUTOFF), &[(0, 300.0), (31, 2400.0)]);
//!
//! Every note of a stab is a whole chord with that note at its foot. Beds (`drone` and `texture_radio`) are sounds that last
//! some bars and can follow each other without a seam: `synth::bed(&mut s, "Radio", synth::texture_radio(8, 136.0))`, and a
//! pattern of eight bars, `"C4:128"`.
use super::List;
use crate::desk::Bus::Synth;
use crate::dsp::{Biquad, Frame, Osc, Rng, SR, Shape, Sound, Squash, Svf, chain, fall, frames, glide, hz, rise};
use crate::notation::{Part, Score, inst};
use crate::space::{CAVE, PLATE, ROOM, Room};
use pf_model::EffectKind::{Chorus, Compressor, Delay, Distortion, Filter, Phaser};
use pf_model::modulation::source;
use pf_model::{modulation, sampler};
use std::f64::consts::{PI, SQRT_2, TAU};

/// What `qooked-music sounds synth` writes: a chord or a note of every instrument, without the desk.
pub const LIST: List = &[
    ("pad_dark", || chord(dark(), 52.0, &[52.0, 59.0, 67.0])),
    ("pad_cold", || chord(cold(), 64.0, &[64.0, 67.0, 71.0])),
    ("stab_techno", dub),
    ("stab_metal", metal),
    ("pluck_dark", wood),
    ("sequence", || chord(pulse(), 52.0, &[52.0])),
    ("bells_far", bell),
    ("drone", || drone(28.0, 4, 136.0)),
    ("texture_radio", || texture_radio(4, 136.0)),
];

/// Notes of a tone that goes round, for five seconds.
fn chord(tone: Sound, root: f64, notes: &[f64]) -> Sound {
    let sum =
        notes.iter().fold(Sound::silence(5.0), |s, n| s.add(&tone.clone().speed(up(n - root)).cut(0.0, 5.0), 0.0, 0.0));
    sum.fade_in(0.05).fade_out(1.0).peak_to(-1.0)
}

// Tools -------------------------------------------------------------------------------------------------------------

/// Seconds of sound whose end leads into its beginning. Everything that moves in it has to come back in time.
#[derive(Clone, Copy)]
struct Ring(f64);

impl Ring {
    fn new(seconds: f64) -> Self {
        Self(frames(seconds) as f64 / SR)
    }
    fn bars(bars: u32, bpm: f64) -> Self {
        Self::new(bars as f64 * 240.0 / bpm)
    }
    /// The nearest frequency that comes back.
    fn fit(self, hz: f64) -> f64 {
        (hz * self.0).round().max(1.0) / self.0
    }
    /// A slow wave from -1 to 1 that goes round `n` times.
    fn sway(self, t: f64, n: u32, phase: f64) -> f64 {
        (TAU * (n as f64 * t / self.0 + phase)).sin()
    }
    /// White noise that comes back.
    fn noise(self, seed: u64) -> impl FnMut() -> f64 {
        let mut rng = Rng::new(seed);
        let all: Vec<f64> = (0..frames(self.0)).map(|_| rng.white()).collect();
        let mut i = 0;
        move || {
            i += 1;
            all[(i - 1) % all.len()]
        }
    }
    /// Plays `make`, and `finish` on what comes out, until both have forgotten how it began. Then one round.
    fn round(self, make: impl FnMut(f64) -> [f64; 2], finish: impl FnOnce(Sound) -> Sound) -> Sound {
        const BEFORE: f64 = 5.0;
        finish(Sound::stereo(BEFORE + self.0, make)).cut(BEFORE, self.0).peak_to(-1.0)
    }
    /// One round as a bed: it fades in while the one before it fades out, and both together are the ring again.
    fn bed(self, one: &Sound) -> Sound {
        let fade = (self.0 / 4.0).min(3.0);
        let n = one.0.len();
        Sound((0..n + frames(fade)).map(|i| one.0[i % n]).collect()).fade_in(fade).fade_out(fade)
    }
}

/// How loud something is left and right, from -1 (left) to 1 (right). In the middle both are 1.
fn sides(place: f64) -> [f64; 2] {
    let a = (place + 1.0) * PI / 4.0;
    [a.cos() * SQRT_2, a.sin() * SQRT_2]
}
/// Semitones as a ratio of frequencies.
fn up(semitones: f64) -> f64 {
    2f64.powf(semitones / 12.0)
}

/// Saws a little apart in pitch, from left to right, and each drifts by itself. The first is in tune and in the middle, so
/// that something firm is left when both sides are played by one speaker.
struct Swarm(Ring, Vec<(Osc, f64, u32, f64, [f64; 2])>);

impl Swarm {
    fn new(r: Ring, rng: &mut Rng, hz: f64, count: usize, cents: f64) -> Self {
        let one = |i: usize| {
            let x = if count > 1 { 2.0 * i as f64 / (count - 1) as f64 - 1.0 } else { 0.0 };
            // Neither side is the higher one, and no two are equally far apart.
            let (off, place) = (x + 0.2 * rng.white(), if i.is_multiple_of(2) { 0.85 * x } else { -0.85 * x });
            let turns = 1 + (rng.unit() * 4.0) as u32;
            (Osc::at(rng.unit()), r.fit(hz * up(off * cents / 100.0)), turns, rng.unit(), sides(place))
        };
        let middle = (Osc::at(0.0), r.fit(hz), 1, 0.0, [1.1; 2]);
        Self(r, std::iter::once(middle).chain((0..count).map(one)).collect())
    }
    /// `bend` 1 is in tune.
    fn next(&mut self, t: f64, bend: f64) -> [f64; 2] {
        let level = 1.0 / (self.1.len() as f64).sqrt();
        let mut y = [0.0; 2];
        for (o, hz, turns, phase, side) in &mut self.1 {
            let x = o.saw(*hz * bend * (1.0 + 0.0026 * self.0.sway(t, *turns, *phase))) * level;
            y = [y[0] + x * side[0], y[1] + x * side[1]];
        }
        y
    }
}

/// Low-pass with 24 dB per octave that may move.
#[derive(Clone, Copy, Default)]
struct Steep([Svf; 2]);

impl Steep {
    fn low(&mut self, x: f64, hz: f64, q: f64) -> f64 {
        let y = self.0[0].run(x, hz, 0.6)[0];
        self.0[1].run(y, hz, q)[0]
    }
}

/// The sound between two frames, and silence outside.
fn between(f: &[Frame], at: f64) -> [f64; 2] {
    let i = at.floor();
    let x = at - i;
    let g = |k: i64| usize::try_from(i as i64 + k).ok().and_then(|k| f.get(k)).map_or([0.0; 2], |v| v.map(f64::from));
    let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
    [0, 1].map(|k| {
        let (m, n, w) = (0.5 * (c[k] - a[k]), 0.5 * (d[k] - b[k]), b[k] - c[k]);
        (((2.0 * w + m + n) * x - 3.0 * w - 2.0 * m - n) * x + m) * x + b[k]
    })
}

/// Three copies on moving delays, as in the string machines: a slow wave and a fast one, each with its speed in Hz and its
/// depth in ms. The left side hears the first two, the right side the last two.
fn ensemble(s: Sound, r: Ring, slow: (f64, f64), fast: (f64, f64)) -> Sound {
    let turns = |hz: f64| (hz * r.0).round().max(1.0) as u32;
    let (a, b) = (turns(slow.0), turns(fast.0));
    let dry = s.clone();
    s.map(|t, _| {
        let copy = |k: f64, side: usize| {
            let late = 8.0 + slow.1 * r.sway(t, a, k / 3.0) + fast.1 * r.sway(t, b, k / 3.0);
            between(&dry.0, (t - late / 1000.0) * SR)[side]
        };
        [copy(0.0, 0) + 0.6 * copy(1.0, 0), copy(2.0, 1) + 0.6 * copy(1.0, 1)]
    })
}

/// A track of the group `Synth` that plays `tone`, whose pitch is `root`. Its keys: attack, decay, sustain, release.
fn keys<'a>(s: &'a mut Score, name: &str, tone: Sound, root: f32, adsr: [f32; 4]) -> Part<'a> {
    let [a, d, u, r] = adsr;
    s.play(name, tone)
        .bus(Synth)
        .set(inst(sampler::ROOT), root)
        .set(inst(sampler::ATTACK), a)
        .set(inst(sampler::DECAY), d)
        .set(inst(sampler::SUSTAIN), u)
        .set(inst(sampler::RELEASE), r)
        .set(inst(sampler::VELOCITY), 0.5)
}
/// The same for a tone that goes round for as long as the key is down. Every note starts somewhere else in it, so that a chord
/// never moves as one.
fn endless<'a>(s: &'a mut Score, name: &str, ring: &Sound, root: f32, adsr: [f32; 4]) -> Part<'a> {
    // The sampler fades the end of the round into what lies before its beginning.
    let head = ring.clone().cut(ring.seconds() - 0.25, 0.25);
    let from = head.seconds() / (head.seconds() + ring.seconds());
    keys(s, name, Sound([head.0, ring.0.clone()].concat()), root, adsr)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::LOOP), 1.0)
        .set(inst(sampler::LOOP_START), from as f32)
        .set(inst(sampler::LOOP_FADE), 0.02)
        .route(0, source::RANDOM, sampler::OFFSET, 0.95, false)
}

// Pads --------------------------------------------------------------------------------------------------------------

/// E3: saws, a pulse an octave below, overtones that a narrow filter picks out, all growling. Bright enough that the filter of
/// the track has something to take away.
fn dark() -> Sound {
    let (r, f) = (Ring::new(14.0), hz(52.0));
    let mut rng = Rng::new(11);
    let (mut saws, mut high) = (Swarm::new(r, &mut rng, f, 6, 21.0), Swarm::new(r, &mut rng, f * 2.0, 4, 16.0));
    let (mut low, mut growl) = ([Osc::at(0.1), Osc::at(0.6)], Osc::default());
    let mut wind = [r.noise(5), r.noise(6)];
    let mut narrow = [[Svf::default(); 2]; 2];
    r.round(
        |t| {
            let (a, h) = (saws.next(t, 1.0), high.next(t, 1.0));
            // Two octaves below something turns. It comes and goes.
            let rough = 1.0 + (0.4 + 0.35 * r.sway(t, 3, 0.1)) * growl.sine(r.fit(f / 4.0), 0.0);
            [0, 1].map(|c| {
                let side = 0.22 * c as f64;
                let foot = low[c].pulse(r.fit(f / 2.0 * [0.9975, 1.0025][c]), 0.5 + 0.36 * r.sway(t, 5, side));
                let x = (a[c] + 0.45 * h[c] + 0.8 * foot) * rough;
                let over = narrow[c][0].run(x, f * 5.0 * 2f64.powf(0.7 * r.sway(t, 3, 0.2 + side)), 11.0)[1]
                    + narrow[c][1].run(x, f * 9.0 * 2f64.powf(0.5 * r.sway(t, 5, 0.7 - side)), 14.0)[1];
                // Hiss that follows the sound, as on tape.
                x + 1.4 * over + (0.03 + 0.12 * x.abs()) * wind[c]()
            })
        },
        |s| {
            s.peak_to(0.0)
                .drive(Shape::Tube, 11.0)
                .low_pass(5200.0)
                .high_pass(85.0)
                .eq(330.0, 0.6, 3.0)
                .eq(2600.0, 0.8, -3.0)
                .space(&CAVE, -9.0)
        },
    )
}
/// The dark pad: detuned, growling, always moving. Chords of three or four notes from E2 to E5, two bars and longer, one
/// running into the next. Move `sampler::CUTOFF` from 250 (a shadow) to 3000 Hz (all of it) over 8 or 16 bars.
pub fn pad_dark<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    endless(s, name, &dark(), 52.0, [1.1, 1.0, 1.0, 3.4])
        .set(inst(sampler::GAIN), -4.0)
        .set(inst(sampler::FILTER_TYPE), 0.0)
        .set(inst(sampler::CUTOFF), 620.0)
        .set(inst(sampler::RESONANCE), 0.3)
        .set(inst(sampler::MOD + modulation::ENV_ATTACK), 2.2)
        .set(inst(sampler::MOD + modulation::ENV_DECAY), 4.0)
        .set(inst(sampler::MOD + modulation::ENV_SUSTAIN), 0.3)
        .set(inst(sampler::MOD + modulation::LFO_RATE), 0.19)
        .route(1, source::ENV, sampler::CUTOFF, 0.13, false)
        .route(2, source::LFO, sampler::CUTOFF, 0.1, true)
        .fx(Distortion, &[("drive", 22.0), ("tone", 3400.0), ("output", -12.0)])
        .fx(Phaser, &[("rate", 0.11), ("depth", 0.8), ("center", 700.0), ("feedback", 0.5), ("mix", 0.42)])
        .fx(Filter, &[("type", 2.0), ("cutoff", 110.0), ("resonance", 0.0)])
        .mix(-6.0, 0.0, 0.0, 0.0)
        .cave(0.0)
}

/// E4: the octaves of one clock, as a string machine divides them, in two ensembles, on tape, in a hall.
fn cold() -> Sound {
    let (r, f) = (Ring::new(10.0), hz(64.0));
    let mut o = [Osc::default(); 6];
    let mut hiss = r.noise(8);
    r.round(
        |t| {
            let mut one = |k: usize, by: f64, phase: f64| {
                let wow = 1.0 + 0.0018 * r.sway(t, 3, phase) + 0.0007 * r.sway(t, 13, phase);
                // Half of it has to come back as well.
                let f = 2.0 * r.fit(f * by / 2.0) * wow;
                0.5 * o[k].saw(f) + 0.28 * o[k + 1].saw(2.0 * f) + 0.55 * o[k + 2].saw(f / 2.0)
            };
            [one(0, 0.9978, 0.1), one(3, 1.0022, 0.7)]
        },
        |s| {
            let s = s.high_pass(140.0).low_pass(4400.0);
            // Both ensembles together never stand still, and none of the copies is alone on its side.
            let a = ensemble(s.clone().mono(), r, (0.6, 3.0), (6.1, 0.42));
            let b = ensemble(s.mono(), r, (0.9, 2.1), (5.2, 0.3)).map(|_, x| [x[1], x[0]]);
            a.add(&b, 0.0, -2.0)
                .peak_to(0.0)
                .map(|_, x| x.map(|x| x + (0.008 + 0.06 * x.abs()) * hiss()))
                .drive(Shape::Tube, 13.0)
                .low_pass(4400.0)
                .eq(3000.0, 0.8, -3.0)
                .eq(380.0, 0.7, 3.5)
                .space(&CAVE, -10.0)
        },
    )
}
/// Cold strings of a drum machine age, wide and rough, for calm songs and breakdowns. Chords from B2 to B4, best without the
/// lowest third. Move `sampler::CUTOFF` from 500 to 6000 Hz, or `ATTACK` from 0.02 (a chord that is struck) to 2 s.
pub fn pad_cold<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    endless(s, name, &cold(), 64.0, [0.28, 1.0, 1.0, 1.8])
        .set(inst(sampler::GAIN), -6.0)
        .set(inst(sampler::CUTOFF), 3600.0)
        .set(inst(sampler::RESONANCE), 0.1)
        .set(inst(sampler::MOD + modulation::LFO_RATE), 0.2)
        .route(1, source::LFO, sampler::CUTOFF, 0.07, true)
        .fx(Distortion, &[("drive", 15.0), ("tone", 4200.0), ("output", -10.0)])
        .fx(Phaser, &[("rate", 0.13), ("depth", 0.7), ("center", 800.0), ("feedback", 0.3), ("mix", 0.35)])
        .fx(Filter, &[("type", 2.0), ("cutoff", 150.0), ("resonance", 0.0)])
        .mix(-9.0, 0.0, 0.0, 0.0)
        .plate(-10.0)
        .cave(-7.0)
}

// Chords that are struck ----------------------------------------------------------------------------------------------

/// A hall of concrete: shorter and brighter than the cave.
const CONCRETE: Room =
    Room { gap: 0.009, bloom: 0.02, decay: [2.0, 2.3, 1.9, 1.0], low: 150.0, high: 7_500.0, early: (12, 0.08) };
/// Where the bells hang: the first wall is far away, and all of them are wet.
const CAVERN: Room =
    Room { gap: 0.06, bloom: 0.11, decay: [7.5, 7.0, 3.4, 0.8], low: 150.0, high: 3_800.0, early: (14, 0.4) };

/// E3: each of `notes` (semitones above it, and level) as saws and a pulse, struck with wood, behind a filter with a voice of
/// its own that closes in `long` seconds. Then a valve and tape.
fn struck(notes: &[(f64, f64)], long: f64) -> Sound {
    let (r, f) = (Ring::new(60.0), hz(52.0));
    let mut rng = Rng::new(57);
    let mut voices: Vec<_> = notes
        .iter()
        .map(|n| (Swarm::new(r, &mut rng, f * up(n.0), 4, 12.0), [Osc::at(rng.unit()), Osc::at(rng.unit())], *n))
        .collect();
    let mut filter = [Steep::default(); 2];
    let mut wood = [Biquad::band(1700.0, 1.2); 2];
    let mut tape = (Rng::new(58), [Biquad::band(2400.0, 0.4); 2]);
    Sound::stereo(long * 3.1, |t| {
        let mut x = [0.0; 2];
        for (saws, pulse, (pitch, level)) in &mut voices {
            let y = saws.next(t, 1.0);
            for c in 0..2 {
                x[c] += *level * (y[c] + 0.5 * pulse[c].pulse(f * up(*pitch) * [0.9975, 1.0025][c], 0.38));
            }
        }
        let open = 230.0 + 1700.0 * rise(t, 0.004) * fall(t, long) + 2600.0 * fall(t, 0.07);
        let level = rise(t, 0.001) * fall(t, 3.1 * long) * (1.0 - rise(t - 2.2 * long, 0.9 * long));
        [0, 1].map(|c| {
            let hiss = rng.white() * (0.5 * fall(t, 0.12) + 0.08);
            let hit = 5.0 * wood[c].run(rng.white()) * fall(t, 0.028);
            (filter[c].low(x[c] + hiss, open * [0.93, 1.07][c], 2.6) + hit) * level
        })
    })
    .peak_to(0.0)
    .drive(Shape::Tube, 16.0)
    .crush(12.0, 24_000.0)
    .low_pass(3600.0)
    .high_pass(120.0)
    .eq(290.0, 0.8, 3.0)
    .eq(2700.0, 0.8, -3.0)
    .map(|t, x| {
        let level = 0.05 * rise(t, 0.01) * (1.0 - rise(t - long, 2.0 * long));
        [0, 1].map(|c| x[c] + level * tape.1[c].run(tape.0.white()))
    })
    .space(&ROOM, -14.0)
    .peak_to(-1.0)
}
/// A minor seventh over two octaves.
fn dub() -> Sound {
    struck(&[(-12.0, 0.6), (0.0, 1.0), (7.0, 0.9), (10.0, 0.8), (15.0, 1.0), (19.0, 0.6)], 0.65)
}
/// Five inserts that throw echoes three sixteenths apart, darker, dirtier and wider each time: the compressor turns up what is
/// quiet, so the last ones hit the overdrive hardest. The echo is insert 0.
fn echoes<'a>(p: Part<'a>, feedback: f32, mix: f32) -> Part<'a> {
    p.fx(Delay, &[("div", 7.0), ("feedback", feedback), ("tone", 1700.0), ("mix", mix)])
        .fx(Chorus, &[("rate", 0.8), ("depth", 0.4), ("delay", 0.016), ("mix", 0.5)])
        .fx(Compressor, &[("threshold", -34.0), ("ratio", 3.5), ("attack", 0.03), ("release", 0.3), ("makeup", 14.0)])
        .fx(Distortion, &[("drive", 13.0), ("tone", 2700.0), ("output", -9.0)])
        .fx(Phaser, &[("rate", 0.09), ("depth", 0.7), ("center", 700.0), ("feedback", 0.4), ("mix", 0.35)])
        .fx(Filter, &[("type", 2.0), ("cutoff", 130.0), ("resonance", 0.0)])
}
/// A dub chord, minor with a seventh, that throws echoes, darker, dirtier and wider each time. A note is the foot of its
/// chord, E3 is as it was made; in E Phrygian only E, A and D stay in the key. One or two in a bar are enough, the echoes
/// (three sixteenths apart) do the rest. Move `sampler::CUTOFF` from 400 to 6000 Hz over 8 bars, and the feedback of the
/// echo, `fx_auto(0, "feedback", ..)`, from 0.4 to 0.85 before a break.
pub fn stab_techno<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    let p = keys(s, name, dub(), 52.0, [0.001, 0.3, 1.0, 0.1])
        .set(inst(sampler::CUTOFF), 3400.0)
        .set(inst(sampler::RESONANCE), 0.15)
        .route(0, source::VELOCITY, sampler::CUTOFF, 0.14, true)
        .route(1, source::RANDOM, sampler::CUTOFF, 0.06, true);
    echoes(p, 0.68, 0.45).mix(-2.0, 0.0, 0.0, 0.0).plate(-11.0).cave(-4.0)
}

/// E3: pairs of operators that do not agree, steel that is dragged over steel, folded and clipped, in a hall of concrete,
/// and the hall is clipped as well.
fn metal() -> Sound {
    let f = hz(52.0);
    // Pitch, pitch of what bends it, how far, how long it rings, how loud.
    const PARTS: [[f64; 5]; 7] = [
        [0.5, 0.707, 2.4, 0.5, 1.0],
        [1.0, 1.414, 3.8, 0.9, 1.0],
        [1.059, 2.756, 3.0, 0.7, 0.8],
        [1.498, 0.707, 2.6, 0.8, 0.8],
        [2.12, 1.732, 3.2, 0.45, 0.7],
        [3.31, 4.236, 2.6, 0.32, 0.55],
        [6.404, 9.1, 2.0, 0.12, 0.5],
    ];
    let mut o = [[[Osc::default(); 2]; 2]; 7];
    let mut rng = Rng::new(7);
    let mut blow = [Biquad::band(700.0, 0.7), Biquad::pass(200.0, true)];
    let mut scrape = [Biquad::band(4600.0, 0.8); 2];
    let mut edge = [Biquad::pass(3500.0, true); 2];
    let mut teeth = Osc::default();
    let mut grit = 1.0;
    Sound::stereo(0.8, |t| {
        let thud = 3.5 * chain(&mut blow, rng.white()) * fall(t, 0.06);
        let level = rise(t, 0.0005) * (1.0 - 0.75 * rise(t - 0.2, 0.1)) * (1.0 - rise(t - 0.5, 0.3));
        // Teeth of uneven length: the wheel slows down.
        let tooth = teeth.pulse(glide(t, 420.0, 90.0, 0.25), 0.4);
        if rng.unit() < 0.01 {
            grit = 0.3 + rng.unit();
        }
        let drag = (0.55 + 0.45 * tooth) * grit * (1.3 * fall(t, 0.02) + 0.9 * rise(t, 0.02) * fall(t, 0.35));
        [0, 1].map(|c| {
            let ring: f64 = PARTS
                .iter()
                .zip(&mut o)
                .map(|([a, b, deep, long, loud], o)| {
                    let f = f * [0.996, 1.004][c] * (1.0 + 0.05 * fall(t, 0.03));
                    let bend = o[c][1].sine(f * b, 0.0) * deep * (0.25 + 0.75 * fall(t, *long)) / TAU;
                    o[c][0].sine(f * a, bend) * fall(t, long * 1.6) * loud
                })
                .sum();
            let crack = 4.0 * edge[c].run(rng.white()) * (fall(t, 0.014) + 0.6 * fall(t - 0.007, 0.012));
            (ring + thud + 3.0 * scrape[c].run(rng.white()) * drag + crack) * level
        })
    })
    .peak_to(0.0)
    .drive(Shape::Fold, 8.0)
    .drive(Shape::Clip, 13.0)
    .low_pass(9500.0)
    .high_pass(130.0)
    .eq(300.0, 0.8, 4.0)
    .eq(3000.0, 0.8, -4.0)
    .space(&CONCRETE, 0.0)
    .peak_to(0.0)
    .drive(Shape::Tube, 17.0)
    .squash(Squash { threshold: -17.0, ratio: 5.0, attack: 0.003, release: 0.2 })
    .peak_to(0.0)
    .drive(Shape::Clip, 5.0)
    .low_pass(7500.0)
    .cut(0.0, 2.6)
    .fade_out(1.5)
    .peak_to(-1.0)
}
/// A blow on a machine that is out of tune with itself, in a hall of concrete, for industrial songs. A note is its foot, C2 to
/// C4; low ones are heavy, high ones cut. No two are quite the same. Accents and gaps, against the kick. Move
/// `sampler::CUTOFF` from 500 (next door) to 14000 Hz, and `RELEASE` with `MODE` 1.0 to cut the hall off.
pub fn stab_metal<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    keys(s, name, metal(), 52.0, [0.001, 0.3, 1.0, 0.1])
        .route(0, source::VELOCITY, sampler::CUTOFF, 0.12, true)
        .route(1, source::RANDOM, sampler::CUTOFF, 0.12, true)
        .route(2, source::RANDOM, sampler::TUNE, 0.02, true)
        .route(3, source::RANDOM, sampler::PAN, 0.25, true)
        .set(inst(sampler::CUTOFF), 9000.0)
        .mix(-8.0, 0.0, 0.0, 0.0)
        .cave(-14.0)
}

// Notes that run ------------------------------------------------------------------------------------------------------

/// E3: made like the dub chord, but short, and only fifths and octaves.
fn wood() -> Sound {
    struck(&[(-12.0, 0.8), (0.0, 1.0), (7.0, 0.25), (12.0, 0.35)], 0.26)
}
/// A short, dark, dirty pluck for sixteenths behind the beat, E2 to E4, with an echo that runs against it. Force opens it and
/// makes it longer: write `v50` to `v120`, or let `human(6, 14)` do it. Move `sampler::CUTOFF` from 300 to 5000 Hz.
pub fn pluck_dark<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    let p = keys(s, name, wood(), 52.0, [0.001, 0.3, 0.0, 0.08])
        .set(inst(sampler::CUTOFF), 1900.0)
        .set(inst(sampler::RESONANCE), 0.2)
        .set(inst(sampler::VELOCITY), 0.75)
        .route(0, source::VELOCITY, sampler::CUTOFF, 0.3, true)
        .route(1, source::VELOCITY, sampler::DECAY, 0.15, true)
        .route(2, source::RANDOM, sampler::CUTOFF, 0.08, true)
        .route(3, source::RANDOM, sampler::DECAY, 0.07, true)
        .route(4, source::RANDOM, sampler::PAN, 0.2, true);
    echoes(p, 0.5, 0.33).mix(-3.0, 0.0, 0.0, 0.0).room(-16.0).cave(-9.0)
}

/// E3: two pairs of operators, one for the body and one of steel, which bend each other more and less, folded, above a square
/// an octave below. The filter that opens finds something new at every height.
fn pulse() -> Sound {
    let (r, f) = (Ring::new(6.0), hz(52.0));
    let mut o = [[Osc::default(); 4]; 2];
    let mut low = [Osc::at(0.2), Osc::at(0.7)];
    r.round(
        |t| {
            [0, 1].map(|c| {
                let (side, near) = (0.4 * c as f64, [0.9982, 1.0018][c]);
                let [a, b, d, e] = &mut o[c];
                let bend = b.sine(r.fit(f * 2.0 * near), 0.0) * (0.34 + 0.2 * r.sway(t, 2, side));
                let steel = e.sine(r.fit(f * 3.51), 0.0) * (0.3 + 0.24 * r.sway(t, 3, 0.3 - side));
                let foot = low[c].pulse(r.fit(f / 2.0 * near), 0.5 + 0.2 * r.sway(t, 2, side));
                a.sine(r.fit(f * near), bend) + 0.7 * d.sine(r.fit(f * near), steel) + 1.0 * foot
            })
        },
        |s| {
            s.peak_to(0.0)
                .drive(Shape::Fold, 5.0)
                .drive(Shape::Tube, 10.0)
                .high_pass(75.0)
                .low_pass(7000.0)
                .eq(3000.0, 0.8, -4.0)
        },
    )
}
/// A hypnotic pulse whose filter opens over 16 bars, with echoes that run against it. One note or two, sixteenths with a hole
/// or two, E2 to E4, always the same bar; accents (`!`) lunge. Move `sampler::CUTOFF` from 160 to 1800 Hz (farther up it gets
/// thin), `RESONANCE` from 0.2 to 0.6, `DECAY` from 0.08 (dry) to 0.5 s.
pub fn sequence<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    let p = endless(s, name, &pulse(), 52.0, [0.002, 0.2, 0.06, 0.07])
        .set(inst(sampler::FILTER_TYPE), 0.0)
        .set(inst(sampler::CUTOFF), 260.0)
        .set(inst(sampler::RESONANCE), 0.45)
        .set(inst(sampler::MOD + modulation::ENV_DECAY), 0.14)
        .route(1, source::ENV, sampler::CUTOFF, 0.18, false)
        .route(2, source::ACCENT, sampler::CUTOFF, 0.13, false)
        .route(3, source::RANDOM, sampler::CUTOFF, 0.05, true)
        .route(4, source::ACCENT, sampler::DECAY, 0.16, false)
        .route(5, source::ACCENT, sampler::RESONANCE, 0.12, false);
    echoes(p, 0.45, 0.28).mix(-3.0, 0.0, 0.0, 0.0).room(-16.0).cave(-10.0)
}

/// E5: a church bell, partial by partial, struck with iron, far down in a cavern: the blow first, then the walls.
fn bell() -> Sound {
    let f = hz(76.0);
    // Pitch, level, and how long it rings. The third is a minor one, as in every bell.
    const PARTS: [(f64, f64, f64); 12] = [
        (0.5, 0.8, 7.0),
        (1.0, 1.0, 5.0),
        (1.183, 0.75, 4.2),
        (1.506, 0.4, 3.2),
        (2.0, 0.9, 3.0),
        (2.514, 0.4, 1.9),
        (2.662, 0.35, 1.7),
        (3.011, 0.35, 1.5),
        (4.166, 0.3, 1.0),
        (5.433, 0.28, 0.7),
        (6.796, 0.24, 0.5),
        (8.215, 0.2, 0.35),
    ];
    let mut o = [[[Osc::default(); 2]; PARTS.len()]; 2];
    let mut rng = Rng::new(41);
    let mut iron = [Biquad::band(2600.0, 0.8), Biquad::pass(900.0, true)];
    let dry = Sound::stereo(6.5, |t| {
        let clap = 7.0 * chain(&mut iron, rng.white()) * (fall(t, 0.02) + 0.5 * fall(t - 0.013, 0.03));
        [0, 1].map(|c| {
            let ring: f64 = PARTS
                .iter()
                .zip(&mut o[c])
                .enumerate()
                .map(|(k, ((by, level, long), o))| {
                    // No bell is quite round: each partial is two, and they beat.
                    let (hz, apart) = (f * by * [0.9995, 1.0005][c], 0.35 + 0.13 * k as f64);
                    (o[0].sine(hz, 0.0) + 0.7 * o[1].sine(hz + apart, 0.0)) * level * fall(t, *long)
                })
                .sum();
            (ring + clap) * rise(t, 0.0006)
        })
    })
    .peak_to(0.0)
    .drive(Shape::Tube, 10.0)
    .high_pass(140.0)
    .fade_out(3.0);
    let near = dry.clone().low_pass(2400.0);
    dry.only_space(&CAVERN)
        .add(&near, 0.0, -12.0)
        .peak_to(0.0)
        .drive(Shape::Tanh, 4.0)
        .cut(0.0, 11.0)
        .fade_out(5.0)
        .peak_to(-1.0)
}
/// Bells far away in a cavern, whose walls are part of the sound. Single notes from E4 to E6 with much time between them, E5
/// is as it was made. Each brings its minor third with it: in E Phrygian ring E, A, B and D. Move `sampler::CUTOFF` from 600
/// to 6000 Hz.
pub fn bells_far<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    keys(s, name, bell(), 76.0, [0.001, 1.0, 1.0, 0.6])
        .route(0, source::RANDOM, sampler::PAN, 0.3, true)
        .mix(-12.0, 0.0, 0.0, 0.0)
        .cave(-12.0)
}

// Beds ----------------------------------------------------------------------------------------------------------------

/// A track that plays a bed, C4 as it is. `cave(-6.0)` puts it farther away. Move `sampler::CUTOFF` from 300 to 18000 Hz.
pub fn bed<'a>(s: &'a mut Score, name: &str, sound: Sound) -> Part<'a> {
    s.play(name, sound).bus(Synth).mix(-14.0, 0.0, 0.0, 0.0).cave(-16.0)
}

/// Something large that growls on `f`: saws on it and on its first two overtones, more overtones that a narrow filter picks
/// out, sheets of steel that somebody bows, wind, a valve that is pushed, a cave.
fn beast(r: Ring, f: f64) -> Sound {
    let mut rng = Rng::new(71);
    let mut low = Swarm::new(r, &mut rng, f, 2, 9.0);
    let mut mid = Swarm::new(r, &mut rng, f * 2.0, 5, 15.0);
    let mut fifth = Swarm::new(r, &mut rng, f * 3.0, 2, 8.0);
    let (mut turn, mut bow) = (Osc::default(), Osc::default());
    let mut wind = [r.noise(6), r.noise(7)];
    let mut filter = [Steep::default(); 2];
    let mut narrow = [[Svf::default(); 8]; 2];
    // Waves that fit the ring: about 7, 4 and 2 seconds long.
    let [slow, walk, quick] = [7.0, 4.0, 2.2].map(|s: f64| (r.0 / s).round().max(1.0) as u32);
    // Which overtone, how often it wanders, and from where.
    let picked = [(9.0, slow, 0.1), (13.0, walk, 0.5), (18.0, quick, 0.8)];
    // How a sheet sounds: its pitch, when it is bowed, how loud.
    let sheets = [(19.7, walk, 0.15, 1.0), (27.1, slow, 0.5, 0.9), (35.3, walk, 0.7, 0.6), (52.9, slow, 0.95, 0.4)];
    r.round(
        |t| {
            let (a, b, d) = (low.next(t, 1.0), mid.next(t, 1.0), fifth.next(t, 1.0));
            let rough = 1.0 + (0.3 + 0.3 * r.sway(t, walk, 0.3)) * turn.sine(r.fit(f), 0.0);
            // The bow sticks and slips.
            let slip = 0.4 + 0.6 * bow.saw(r.fit(f * 0.77) * (1.0 + 0.04 * r.sway(t, quick, 0.0))).max(0.0);
            [0, 1].map(|c| {
                let side = 0.3 * c as f64;
                let x = (0.8 * a[c] + b[c] + (0.4 + 0.4 * r.sway(t, slow, 0.2)) * d[c]) * rough;
                let open = f * 10.0 * 2f64.powf(1.1 * r.sway(t, 1, 0.75 + side / 3.0) + 0.6 * r.sway(t, slow, side));
                let mut y = filter[c].low(x, open, 1.9);
                for (k, (n, turns, phase)) in picked.iter().enumerate() {
                    let hz = f * n * 2f64.powf(0.6 * r.sway(t, *turns, phase + side));
                    y += 1.3 * narrow[c][k].run(x, hz, 16.0)[1];
                }
                let noise = wind[c]();
                for (k, (n, turns, phase, level)) in sheets.iter().enumerate() {
                    // Long silence, then it swells.
                    let bowed = (0.5 + 0.5 * r.sway(t, *turns, phase + 0.3 * side)).powi(3) * slip * level;
                    y += 5.0 * narrow[c][4 + k].run((noise + 0.3 * x) * bowed, f * n * [0.997, 1.003][c], 45.0)[1];
                }
                let gust = 1100.0 * 2f64.powf(0.8 * r.sway(t, slow, 0.9 - side));
                y + 0.35 * narrow[c][3].run(noise, gust, 1.5)[1] * (0.5 + 0.45 * r.sway(t, walk, 0.35 + side))
            })
        },
        |s| {
            s.peak_to(0.0)
                .drive(Shape::Tube, 16.0)
                .low_pass(3600.0)
                .high_pass(60.0)
                .eq(300.0, 0.7, 2.0)
                .space(&CAVE, -5.0)
        },
    )
}
/// A drone on `note` (24 to 40, 28 is E1) that changes slowly and comes back after `bars`. What it has above 130 Hz fills a
/// breakdown without a bass.
pub fn drone(note: f64, bars: u32, bpm: f64) -> Sound {
    let r = Ring::bars(bars, bpm);
    r.bed(&beast(r, hz(note)))
}

/// Grains fall into a ring: `make` gives the sound of one, and where it falls is up to chance. `swell` says how likely each
/// place is, from 0 to 1.
fn rain(
    r: Ring,
    rng: &mut Rng,
    count: usize,
    swell: impl Fn(f64) -> f64,
    mut make: impl FnMut(&mut Rng) -> Sound,
) -> Sound {
    let mut out = Sound::silence(r.0);
    let (n, mut fallen) = (out.0.len(), 0);
    while fallen < count {
        let t = rng.unit() * r.0;
        if rng.unit() <= swell(t) {
            fallen += 1;
            for (i, x) in make(rng).0.iter().enumerate() {
                // What hangs over the end lies over the beginning.
                let o = &mut out.0[(frames(t) + i) % n];
                *o = [o[0] + x[0], o[1] + x[1]];
            }
        }
    }
    out
}
/// Reads a ring over and over, for `Ring::round`.
fn again(one: &Sound) -> impl Fn(f64) -> [f64; 2] + '_ {
    |t| one.0[(t * SR).round() as usize % one.0.len()].map(f64::from)
}
/// Short wave at night: stations that whistle past and jump, something that counts, a voice nobody understands, lightning,
/// and a receiver that turns everything up until it breaks.
pub fn texture_radio(bars: u32, bpm: f64) -> Sound {
    let r = Ring::bars(bars, bpm);
    let mut rng = Rng::new(501);
    let steps = bars as usize * 16;
    // What each sixteenth holds: the code, the mouth and the breath of the voice, where the dial stands.
    let mut row = |f: &mut dyn FnMut(&mut Rng) -> f64| -> Vec<f64> { (0..steps).map(|_| f(&mut rng)).collect() };
    let code = row(&mut |g| if g.unit() < 0.55 { 1.0 } else { 0.0 });
    let (open, front) = (row(&mut |g| 300.0 + 500.0 * g.unit()), row(&mut |g| 900.0 + 1200.0 * g.unit()));
    let talk = row(&mut |g| if g.unit() < 0.65 { 1.0 } else { 0.0 });
    let mut place = 0.0;
    let dial = row(&mut |g| {
        if g.unit() < 0.08 {
            place = g.white();
        }
        place
    });
    let bursts = rain(
        r,
        &mut rng,
        (r.0 * 2.2) as usize,
        |t| 0.5 + 0.5 * r.sway(t, 2, 0.1),
        |rng| {
            let (long, level) = (0.01 + 0.12 * rng.unit().powi(2), 0.4 + 1.2 * rng.unit().powi(2));
            let mut own = Rng::new((rng.unit() * 1e9) as u64);
            let mut held = 1.0;
            Sound::new(long, |t| {
                if own.unit() < 0.004 {
                    held = own.unit();
                }
                own.white() * level * held * (1.0 - t / long)
            })
        },
    );
    let flash = again(&bursts);
    let mut o = [Osc::default(); 5];
    let mut mouth = [Svf::default(); 2];
    let mut noise = r.noise(21);
    let mut soft = [0.0; 5];
    let one = r.round(
        |t| {
            let at = (t / r.0).fract() * steps as f64;
            let k = at as usize % steps;
            let mut to = |i: usize, x: f64, speed: f64| {
                soft[i] += (x - soft[i]) * speed;
                soft[i]
            };
            let keyed = to(0, code[k] * if at.fract() < 0.7 { 1.0 } else { 0.0 }, 0.02);
            let (f1, f2, talks) = (to(1, open[k], 0.0008), to(2, front[k], 0.0008), to(3, talk[k], 0.002));
            let tuned = to(4, dial[k], 0.0012);
            // Three stations fade in and out, each at its own place on the dial.
            let near = |phase: f64, turns: u32, spot: f64| {
                (0.6 + 0.7 * r.sway(t, turns, phase)).clamp(0.0, 1.0) * (1.0 - 0.7 * (tuned - spot).abs()).max(0.0)
            };
            let hum = 1.0 + 0.35 * o[4].sine(r.fit(100.0), 0.0);
            let whistle = o[0].sine(900.0 * 2f64.powf(0.8 * tuned + 0.12 * r.sway(t, 5, 0.1)), 0.0) * hum;
            let beep = o[1].sine(r.fit(1010.0), 0.05 * hum) * keyed;
            let x = o[2].saw(93.0 * (1.0 + 0.14 * r.sway(t, 7, 0.4) + 0.06 * r.sway(t, 17, 0.0)));
            let voice = (mouth[0].run(x, f1, 6.0)[1] + 0.8 * mouth[1].run(x, f2, 9.0)[1]) * talks;
            // A station beside the right one turns the voice inside out.
            let voice = voice * (1.0 - 0.7 * tuned.abs() + 0.9 * tuned.abs() * o[3].sine(r.fit(640.0), 0.0));
            let fade = 0.55 + 0.3 * r.sway(t, 4, 0.2) + 0.15 * r.sway(t, 13, 0.7);
            let sum =
                0.2 * whistle * near(0.1, 2, 0.4) + 0.14 * beep * near(0.45, 3, -0.3) + 1.7 * voice * near(0.8, 2, 0.0);
            // A carrier is never clean: the static rides on it.
            let static_ = noise();
            [sum * fade * (1.0 + 0.8 * static_) + (0.12 + 0.2 * fade) * static_ + 1.1 * flash(t)[0]; 2]
        },
        |s| {
            // The receiver: narrow, turned up until it breaks, and it ducks the static whenever something comes through.
            s.high_pass(340.0)
                .high_pass(340.0)
                .low_pass(2700.0)
                .eq(1300.0, 1.2, 5.0)
                .squash(Squash { threshold: -34.0, ratio: 12.0, attack: 0.002, release: 0.35 })
                .peak_to(0.0)
                .drive(Shape::Tube, 20.0)
                .crush(7.0, 9_000.0)
                .high_pass(300.0)
                .low_pass(2900.0)
                .low_pass(3200.0)
                .space(&ROOM, -18.0)
        },
    );
    r.bed(&one)
}

/// The same for a tone that goes round for as long as the key is down. `head` comes before the first round.
fn held<'a>(s: &'a mut Score, name: &str, head: Sound, ring: &Sound, root: f32, adsr: [f32; 4]) -> Part<'a> {
    let from = head.seconds() / (head.seconds() + ring.seconds());
    keys(s, name, Sound([head.0, ring.0.clone()].concat()), root, adsr)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::LOOP), 1.0)
        .set(inst(sampler::LOOP_START), from as f32)
        .set(inst(sampler::LOOP_FADE), 0.02)
}

/// Someone who sings: a voice, its pitch, how often in a round it drifts and shakes, where these begin, how deep it shakes.
struct Singer(Osc, f64, [u32; 2], [f64; 3], f64);

/// E3, B3, E4 and B4, open fifths: a row of four singers for each, with vibrato and breath, and in every row a machine that has
/// neither. All mouths open together from U to A in two seconds and close again. Nothing overdrives them: that would close
/// the mouths.
fn voices() -> Sound {
    let (r, f) = (Ring::new(9.0), hz(52.0));
    // Formants of A and U: Hz, level, Q.
    const A: [[f64; 3]; 5] =
        [[740.0, 1.0, 8.0], [1160.0, 0.75, 10.0], [2600.0, 0.24, 13.0], [3300.0, 0.14, 14.0], [170.0, 0.35, 1.0]];
    const U: [[f64; 3]; 5] =
        [[310.0, 1.6, 7.0], [620.0, 0.35, 9.0], [2300.0, 0.02, 13.0], [3000.0, 0.01, 14.0], [170.0, 0.6, 1.0]];
    // Pitch, level, place, and how large the people are.
    const ROWS: [(f64, f64, f64, f64); 4] =
        [(0.0, 1.0, -0.35, 0.92), (7.0, 0.9, 0.55, 0.97), (12.0, 0.8, -0.8, 1.05), (19.0, 0.45, 0.9, 1.12)];
    const EACH: usize = 4;
    let mut rng = Rng::new(29);
    let mut singers: Vec<Singer> = (0..4 * EACH)
        .map(|i| {
            let hz = r.fit(f * up(ROWS[i / EACH].0 + 0.14 * rng.white()));
            let turns = [1 + (rng.unit() * 3.0) as u32, ((4.4 + 1.5 * rng.unit()) * r.0) as u32];
            Singer(Osc::at(rng.unit()), hz, turns, [rng.unit(), rng.unit(), rng.unit()], 0.008 + 0.009 * rng.unit())
        })
        .collect();
    let mut machines = [Osc::at(0.1), Osc::at(0.35), Osc::at(0.6), Osc::at(0.85)];
    let mut mouths = [[Svf::default(); 5]; 4];
    let mut air = [Biquad::pass(2600.0, true); 4];
    let mut breath: Vec<_> = (0..4).map(|k| r.noise(40 + k)).collect();
    r.round(
        |t| {
            let mut y = [0.0; 2];
            for (row, (pitch, level, place, size)) in ROWS.iter().enumerate() {
                let noise = breath[row]();
                let mut x = 0.16 * noise;
                for Singer(o, hz, turns, phase, deep) in &mut singers[row * EACH..(row + 1) * EACH] {
                    // Nobody sings vibrato all the time.
                    let shake = *deep * (0.6 + 0.4 * r.sway(t, 2, phase[2])) * r.sway(t, turns[1], phase[1]);
                    x += o.saw(*hz * (1.0 + 0.004 * r.sway(t, turns[0], phase[0]) + shake)) / 3.0;
                }
                x += 0.3 * machines[row].pulse(r.fit(f * up(*pitch)), 0.18 + 0.1 * r.sway(t, 4, 0.2 * place));
                // Two times in a round.
                let open = rise(0.5 - 0.5 * r.sway(t, 2, 0.25 + 0.03 * place), 1.0);
                let sung: f64 = (0..5)
                    .map(|k| {
                        let [hz, loud, q] = [0, 1, 2].map(|i| U[k][i] + (A[k][i] - U[k][i]) * open);
                        mouths[row][k].run(x, hz * size, q)[1] * loud
                    })
                    .sum();
                let sung = level * (sung * (0.6 + 0.4 * open) + 0.045 * (0.3 + 0.7 * open) * air[row].run(noise));
                let side = sides(*place);
                y = [y[0] + sung * side[0], y[1] + sung * side[1]];
            }
            y
        },
        |s| {
            // An early sampler has kept them.
            s.peak_to(0.0)
                .crush(10.0, 18_000.0)
                .low_pass(5400.0)
                .high_pass(120.0)
                .eq(230.0, 0.8, 2.0)
                .space(&CAVE, -4.0)
        },
    )
}

/// A choir of machines without words, whose mouths open and close every four seconds or so, from the beginning of the note. A
/// note is the foot of open fifths over two octaves, so one is enough; E3 is as it was made, B2 to B3 is good, lower ones
/// sound like giants. Move `sampler::CUTOFF` from 500 (behind a door) to 8000 Hz.
pub fn choir<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    let ring = voices();
    let head = ring.clone().cut(ring.seconds() - 0.25, 0.25);
    held(s, name, head, &ring, 52.0, [0.5, 1.0, 1.0, 2.2])
        .fx(Chorus, &[("rate", 0.35), ("depth", 0.4), ("delay", 0.017), ("mix", 0.3)])
        .fx(Filter, &[("type", 2.0), ("cutoff", 150.0), ("resonance", 0.0)])
        .mix(-9.0, 0.0, 0.0, 0.0)
        .cave(2.0)
}

/// E3: a minor chord of saws over three octaves, a pulse at its foot, a filter that barks, a blow. Then an old sampler that
/// cannot keep up, a plate, and a desk that is turned up too far.
fn rave() -> Sound {
    let (r, f) = (Ring::new(60.0), hz(52.0));
    let mut rng = Rng::new(91);
    const NOTES: [(f64, f64); 7] =
        [(-12.0, 1.0), (0.0, 1.0), (3.0, 0.8), (7.0, 0.9), (12.0, 1.0), (15.0, 0.9), (19.0, 0.6)];
    let mut saws: Vec<Swarm> = NOTES.iter().map(|n| Swarm::new(r, &mut rng, f * up(n.0), 4, 21.0)).collect();
    let mut runs = [Osc::at(0.0), Osc::at(0.3)];
    let mut filter = [Steep::default(); 2];
    let mut blow = [Biquad::band(1900.0, 0.8); 2];
    Sound::stereo(0.34, |t| {
        // It falls into its pitch. That is half of the blow.
        let bend = up(12.0 * fall(t, 0.03));
        let mut x = [0.0; 2];
        for (s, n) in saws.iter_mut().zip(NOTES) {
            let y = s.next(t, bend);
            x = [x[0] + y[0] * n.1, x[1] + y[1] * n.1];
        }
        let open = 1300.0 + 8000.0 * fall(t, 0.3);
        let level = (0.6 + 0.9 * fall(t, 0.06)) * rise(t, 0.0006) * (1.0 - rise(t - 0.15, 0.15));
        [0, 1].map(|c| {
            let width = 0.5 + 0.42 * (TAU * (6.1 * t + 0.4 * c as f64)).sin();
            let foot = runs[c].pulse(f / 2.0 * bend * [0.992, 1.008][c], width);
            let hit = 7.0 * blow[c].run(rng.white()) * fall(t, 0.025);
            (filter[c].low(x[c] + 1.4 * foot, open, 1.3) + hit) * level
        })
    })
    .peak_to(0.0)
    .drive(Shape::Clip, 10.0)
    .crush(10.0, 15_000.0)
    .low_pass(6500.0)
    .high_pass(100.0)
    .eq(300.0, 0.7, 5.0)
    .eq(3000.0, 0.8, -5.0)
    .space(&PLATE, -3.0)
    .squash(Squash { threshold: -20.0, ratio: 6.0, attack: 0.006, release: 0.09 })
    .peak_to(0.0)
    .drive(Shape::Tanh, 9.0)
    .cut(0.0, 0.75)
    .fade_out(0.3)
    .peak_to(-1.0)
}

/// The big minor chord of 1991. A note is the foot of its chord, E3 is as it was made, C3 to C4 is good; a new chord cuts
/// the last one off. Rhythms with gaps, off the beat. Move `sampler::CUTOFF` from 800 to 18000 Hz to let it come nearer.
pub fn stab_rave<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    keys(s, name, rave(), 52.0, [0.001, 0.3, 1.0, 0.12])
        .set(inst(sampler::POLY), 0.0)
        .mix(-8.0, 0.0, 0.0, 0.0)
        .room(-12.0)
        .cave(-13.0)
}

/// E3: saws that a running pulse cuts to pieces, over three octaves, in an ensemble that hurries, overdriven, on a plate. Its
/// weight is between 100 and 600 Hz.
fn hoover() -> Sound {
    let (r, f) = (Ring::new(4.0), hz(52.0));
    // Pitch, level, place, and how often in a round the gate opens and closes.
    const PARTS: [(f64, f64, f64, u32); 7] = [
        (0.25, 0.8, 0.0, 14),
        (0.498, 1.0, -0.7, 22),
        (0.502, 1.0, 0.7, 23),
        (1.0, 0.8, 0.0, 25),
        (0.992, 0.65, 0.9, 26),
        (1.008, 0.65, -0.9, 24),
        (2.0, 0.3, 0.2, 27),
    ];
    let mut o: Vec<[Osc; 2]> = (0..PARTS.len()).map(|k| [Osc::at(0.37 * k as f64 % 1.0); 2]).collect();
    r.round(
        |t| {
            let shake = 1.0 + 0.004 * r.sway(t, 21, 0.0);
            PARTS.iter().zip(&mut o).fold([0.0; 2], |y, ((by, level, place, turns), [saw, gate])| {
                let hz = r.fit(f * by) * shake;
                let width = 0.55 + 0.4 * r.sway(t, *turns, 0.31 * by + 0.2 * place);
                let x = saw.saw(hz) * (0.5 + 0.5 * gate.pulse(hz, width)) * level;
                let side = sides(*place);
                [y[0] + x * side[0], y[1] + x * side[1]]
            })
        },
        |s| {
            ensemble(s.clone(), r, (0.75, 3.2), (6.0, 0.5))
                .add(&s, 0.0, -5.0)
                .high_pass(75.0)
                .low_pass(3600.0)
                .peak_to(0.0)
                .drive(Shape::Tube, 17.0)
                .low_pass(3400.0)
                .high_pass(95.0)
                .eq(270.0, 0.6, 5.0)
                .eq(2500.0, 0.8, -5.0)
                .space(&PLATE, -8.0)
        },
    )
}

/// The way to the note: the last piece of the ring, which dives by half an octave and comes up again.
fn scoop(ring: &Sound) -> Sound {
    let n = ring.0.len() as f64;
    let dive = |t: f64| 2.0 * (1.0 - rise(t, 0.05)) - 7.0 * rise(t, 0.07) * (1.0 - rise(t - 0.07, 0.19));
    let steps: Vec<f64> = (0..frames(0.3)).map(|i| up(dive(i as f64 / SR))).collect();
    let mut at = n - steps.iter().sum::<f64>();
    let around: Vec<Frame> = ring.0.iter().chain(&ring.0[..8]).copied().collect();
    let read = |d: &f64| {
        let y = between(&around, at).map(|v| v as f32);
        at += d;
        y
    };
    Sound(steps.iter().map(read).collect())
}

/// The hoover, the only lead: E2 to E4, one note at a time, longer than two sixteenths, with slides (`~` glides in, `^12`
/// climbs an octave). Eight bars of it are plenty. Move `sampler::CUTOFF` from 500 to 9000 Hz.
pub fn lead_hoover<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    let ring = hoover();
    held(s, name, scoop(&ring), &ring, 52.0, [0.004, 0.5, 0.85, 0.22])
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::CUTOFF), 6000.0)
        .fx(Distortion, &[("drive", 14.0), ("tone", 4200.0), ("output", -9.0)])
        .fx(Chorus, &[("rate", 0.9), ("depth", 0.6), ("delay", 0.009), ("mix", 0.45)])
        .fx(Delay, &[("div", 7.0), ("feedback", 0.4), ("tone", 1700.0), ("mix", 0.22)])
        .fx(Filter, &[("type", 2.0), ("cutoff", 105.0), ("resonance", 0.0)])
        .mix(-8.0, 0.0, 0.0, 0.0)
        .plate(-7.0)
        .cave(-8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::db;

    #[test]
    fn rings_come_round() {
        let second = |f: &[Frame]| f.iter().flatten().fold(0.0f32, |a, x| a.max(x.abs()));
        for (name, s) in
            [("beast", beast(Ring::new(6.0), 82.4)), ("dark", dark()), ("cold", cold()), ("pulse", pulse())]
        {
            let n = s.0.len();
            let step = |i: usize| (s.0[(i + 1) % n][0] - s.0[i % n][0]).abs();
            let near = (n - 2000..n - 1).map(step).fold(0.0, f32::max);
            assert!(step(n - 1) <= near * 1.3, "{name}: a step of {} where {near} is usual", step(n - 1));
            assert!((db(second(&s.0) as f64) + 1.0).abs() < 0.01, "{name}");
        }
    }
    #[test]
    fn beds_follow_each_other() {
        let r = Ring::new(2.0);
        let mut o = Osc::default();
        let one = r.round(|_| [o.sine(r.fit(220.0), 0.0); 2], |s| s);
        let two = r.bed(&one).add(&r.bed(&one), r.0, 0.0);
        // From where the first is fully there to where the second begins to go, it is one tone.
        for i in frames(0.6)..frames(3.9) {
            assert!((two.0[i][0] - one.0[i % one.0.len()][0]).abs() < 1e-4, "{i}");
        }
    }
}
