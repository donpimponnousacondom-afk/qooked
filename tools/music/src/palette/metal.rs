//! Metal: the kitchen and the factory. Percussion that nobody else has. Struck metal is computed as what it is: many tones
//! that do not fit together, in pairs that beat, each dying away in its own time, all set off by one blow. When it swings
//! far it stiffens, and it knocks against what it lies on: that is where the dirt of real metal comes from. Then follow a
//! weight below the blow, a room of concrete, and an overdriven stage that takes all of it at once.
use super::List;
use crate::desk::Bus;
use crate::dsp::{Osc, Rng, SR, Shape, Sound, Squash, Svf, amp, db, fall, frames, glide, hz, rise};
use crate::notation::{Part, Score, inst, lane, lanes};
use crate::space::{CAVE, Room};
use pf_model::{drum, sampler};
use std::f64::consts::TAU;

/// The workshop: bare concrete, close and hard, with single echoes that one can hear. Every short sound stands in it.
const SHOP: Room =
    Room { gap: 0.005, bloom: 0.006, decay: [0.8, 1.0, 0.9, 0.5], low: 110.0, high: 8_500.0, early: (24, 0.075) };

/// The hall behind it: dark and wide. Its tail outlasts every blow, and that is what one hears as size.
const HALL: Room =
    Room { gap: 0.018, bloom: 0.030, decay: [1.5, 2.0, 1.7, 0.8], low: 130.0, high: 5_600.0, early: (18, 0.10) };

// What metal is made of ---------------------------------------------------------------------------------------------

/// The form of a thing decides how its tones lie to each other.
#[derive(Clone, Copy, PartialEq)]
enum Form {
    /// A round plate with a free edge: pans and lids.
    Plate,
    /// A thick bar, which swings in two directions and twists: anvils, girders, blades, wooden boards.
    Bar,
    /// A pipe. It bends like a bar, and its wall rings like a bell.
    Tube,
    /// A large thin sheet: so many tones that they are nearly noise.
    Sheet,
}

impl Form {
    /// The tones as multiples of the lowest.
    fn tones(self) -> Vec<f64> {
        // A bar with two free ends. The thicker it is, the closer its high tones move together.
        let bar = |k: u32, thick: f64| {
            let x = if k == 1 { 3.0112 } else { 2.0 * k as f64 + 1.0 };
            (x / 3.0112).powi(2) / (1.0 + (k as f64 * thick).powi(2)).sqrt()
        };
        let mut v: Vec<f64> = match self {
            // By the lines that stay at rest: `m` through the middle, `n` around it.
            Form::Plate => (0..8u32)
                .flat_map(|n| (0..18u32).map(move |m| (m as f64, 2.0 * n as f64)))
                .filter(|(m, n)| m + n >= 2.0)
                .map(|(m, n)| (m + n).powi(2) * (0.53 + 0.43 * (n / (m + n)).powf(0.47)) / 2.12)
                .collect(),
            Form::Bar => (1..18u32)
                .flat_map(|k| [bar(k, 0.14), 1.63 * bar(k, 0.2), 2.27 * k as f64 * (1.0 + 0.01 * k as f64)])
                .collect(),
            Form::Tube => {
                let wall = [7.3f64, 20.6, 39.5].into_iter();
                let wall = wall.flat_map(|w| (0..9u32).map(move |k| w * (1.0 + (0.33 * k as f64).powi(2)).sqrt()));
                (1..10).map(|k| bar(k, 0.22)).chain(wall).collect()
            }
            Form::Sheet => (0..400u32).map(|k| (1.0 + 0.25 * k as f64).powf(1.36)).collect(),
        };
        v.sort_by(f64::total_cmp);
        let first = v[0];
        v.iter().map(|x| x / first).collect()
    }
}

/// A thing that can be struck.
#[derive(Clone, Copy)]
struct Thing {
    form: Form,
    /// Its lowest tone, and how many there are.
    hz: f64,
    tones: usize,
    /// Until the lowest tone is 60 dB down.
    seconds: f64,
    /// How much faster the high tones die: 0 not at all, 1 in half the time per octave.
    damp: f64,
    /// Level of the high tones, in dB per octave.
    tilt: f64,
    /// How far the two halves of each tone lie apart, in Hz. They beat.
    split: f64,
    width: f64,
    seed: u64,
    /// It stiffens while it swings far: the pitch sags as the blow dies, and the tones shake each other awake. 0.002 is
    /// a heavy pan, 0.05 a thin sheet.
    stiff: f64,
    /// It knocks against what it lies on, whenever it swings further than `gap` of its highest swing. 0.3 rattles hard.
    knock: f64,
    gap: f64,
}

/// Cast iron, thick and dull. The others are this with a few changes.
const IRON: Thing = Thing {
    form: Form::Plate,
    hz: 110.0,
    tones: 44,
    seconds: 1.4,
    damp: 0.6,
    tilt: -0.6,
    split: 1.5,
    width: 0.6,
    seed: 1,
    stiff: 0.002,
    knock: 0.0,
    gap: 0.3,
};
/// A block of wood.
const WOOD: Thing = Thing { form: Form::Bar, tones: 16, seconds: 0.2, damp: 0.45, tilt: -1.6, split: 0.0, ..IRON };

impl Thing {
    /// What the thing answers to a force, frame by frame.
    fn ring(&self, force: &[f64], seconds: f64) -> Sound {
        // Only the lowest tones swing far enough to knock. They shake all the others awake, and never the other way round.
        const DEEP: usize = 16;
        // Per half tone: turn and shrink per frame, how hard the blow hits it, how much it moves where it knocks, both sides.
        struct Mode {
            turn: [f64; 2],
            hit: f64,
            point: f64,
            to: [f64; 2],
        }
        let mut r = Rng::new(self.seed);
        let mut modes = vec![];
        for (i, ratio) in self.form.tones().into_iter().take(self.tones).enumerate() {
            let own = 1.0 + 0.025 * r.white();
            let f = self.hz * ratio * if i == 0 { 1.0 } else { own };
            let level = amp(self.tilt * ratio.log2() - if i == 0 { 0.0 } else { 10.0 * r.unit() });
            let last = self.seconds * ratio.powf(-self.damp) * (0.65 + 0.7 * r.unit());
            let apart = self.split * (0.4 + r.unit()) * ratio.powf(0.3) / 2.0;
            for (side, share) in [(-1.0, 1.0), (1.0, 0.45 + 0.4 * r.unit())] {
                let hz = f + side * apart;
                let (side, point) = (side * self.width * r.unit(), r.white() * ratio.powf(-0.25));
                if hz < 16_000.0 {
                    let (s, c) = (TAU * hz / SR).sin_cos();
                    let shrink = 10f64.powf(-3.0 / (last * SR));
                    let to = [1.0 - side.max(0.0), 1.0 + side.min(0.0)];
                    modes.push(Mode { turn: [c * shrink, s * shrink], hit: level * share, point, to });
                }
            }
        }
        // `far` is the highest swing at the point where it knocks. The first run finds it.
        let mut run = |far: f64| {
            let mut z = vec![[0.0f64; 2]; modes.len()];
            let mut top = 0.0f64;
            let mut out = Vec::with_capacity(frames(seconds));
            for i in 0..frames(seconds) {
                let x = force.get(i).copied().unwrap_or(0.0);
                let deep = z.iter().zip(&modes).take(DEEP);
                let [speed, swing] = deep.fold([0.0; 2], |s, (z, m)| [s[0] + z[0] * m.point, s[1] + z[1] * m.point]);
                top = top.max(swing.abs());
                let mut back = [0.0; 2];
                if far > 0.0 {
                    // Something that knocks comes back slower than it went.
                    let (u, slow) = ((swing / far).clamp(-1.5, 1.5), if speed > 0.0 { 1.0 } else { 0.45 });
                    let knock = self.knock * slow * (u - self.gap).max(0.0);
                    back[0] = far * (self.stiff * u.powi(3) + knock);
                    back[1] = back[0] + far * knock * 1.2 * r.white();
                }
                let mut y = [0.0f64; 2];
                for (k, (z, m)) in z.iter_mut().zip(&modes).enumerate() {
                    let a = z[0] + x * m.hit - back[usize::from(k >= DEEP)] * m.point;
                    *z = [a * m.turn[0] - z[1] * m.turn[1], a * m.turn[1] + z[1] * m.turn[0]];
                    y = [y[0] + z[1] * m.to[0], y[1] + z[1] * m.to[1]];
                }
                out.push(y.map(|v| v as f32));
            }
            (out, top)
        };
        let far = run(0.0).1;
        Sound(run(far).0).peak_to(0.0)
    }
}

/// The force of a blow. `touch` is how long both sides touch: 0.0001 s is steel on steel, 0.002 s a wooden ladle. `grit` is the
/// scratching that goes with it, for `seconds`.
fn blow(touch: f64, grit: f64, seconds: f64, seed: u64) -> Vec<f64> {
    let n = frames(touch).max(2);
    let mut r = Rng::new(seed);
    let scale = grit / (0.0241 * seconds * SR).sqrt();
    (0..n + frames(seconds))
        .map(|i| {
            let push = if i < n { (1.0 - (TAU * (i as f64 + 0.5) / n as f64).cos()) / n as f64 } else { 0.0 };
            push + r.white() * scale * fall(i as f64 / SR, seconds)
        })
        .collect()
}

/// Many blows, each with its place in time and its force.
fn blows(hits: &[(f64, f64)], one: impl Fn(u64) -> Vec<f64>) -> Vec<f64> {
    let mut out = vec![];
    for (k, (at, force)) in hits.iter().enumerate() {
        let (at, x) = (frames(*at), one(k as u64 + 1));
        out.resize(out.len().max(at + x.len()), 0.0);
        out[at..].iter_mut().zip(&x).for_each(|(o, x)| *o += x * force);
    }
    out
}

/// Something loose lies on it and goes on rattling after the blow, for `seconds`. Its noise feeds the tones, so that none of them is
/// pure and none dies evenly.
fn loose(mut force: Vec<f64>, grit: f64, seconds: f64, seed: u64) -> Vec<f64> {
    let (mut r, mut hand) = (Rng::new(seed), Restless::new(seed + 1));
    let scale = grit / (0.0241 * seconds * SR).sqrt();
    force.resize(force.len().max(frames(seconds * 1.2)), 0.0);
    for (i, x) in force.iter_mut().enumerate() {
        *x += r.white() * scale * (0.4 + 1.3 * hand.at(24.0)).max(0.0) * fall(i as f64 / SR, seconds);
    }
    force
}

/// The weight below a blow: a tone that drops from `a` to `b` Hz.
fn thud(a: f64, b: f64, drop: f64, seconds: f64) -> Sound {
    let mut o = Osc::default();
    Sound::new(seconds, |t| o.sine(glide(t, a, b, drop), 0.0) * fall(t, seconds) * rise(t, 0.0012))
}

/// Noise with two different sides. `f` gives its level and the middle and the sharpness of its band at every time.
fn air(seconds: f64, seed: u64, mut f: impl FnMut(f64) -> [f64; 3]) -> Sound {
    let mut r = [Rng::new(seed), Rng::new(seed + 77)];
    let mut band = [Svf::default(); 2];
    Sound::stereo(seconds, |t| {
        let [level, hz, q] = f(t);
        [0, 1].map(|c| band[c].run(r[c].white(), hz, q)[1] * level)
    })
    .peak_to(0.0)
}

/// Two surfaces crash into each other: every frequency at once, for `seconds`. The first moment of every hard blow.
fn crunch(seconds: f64, hz: f64, seed: u64) -> Sound {
    let mut r = Rng::new(seed);
    // Not even noise, but noise in shreds.
    let (mut shred, mut left) = (1.0, 0usize);
    air(seconds * 1.4, seed, |t| {
        if left == 0 {
            (shred, left) = (0.25 + 0.75 * r.unit(), frames(0.0004 + 0.0022 * r.unit()));
        }
        left -= 1;
        [fall(t, seconds) * if t < 0.002 { 1.0 } else { shred }, hz, 0.45]
    })
    .drive(Shape::Clip, 9.0)
}

/// Steel bites steel: a short and dense clatter of tones from `hz` up, dead after `seconds`. The edge of a blow.
fn clank(seconds: f64, hz: f64, seed: u64) -> Sound {
    let edge = Thing {
        form: Form::Sheet,
        hz,
        tones: 90,
        seconds,
        damp: 0.1,
        tilt: 0.0,
        split: 40.0,
        width: 0.8,
        seed,
        ..IRON
    };
    let hits = [(0.0, 1.0), (0.0017, 0.6), (0.0052, 0.35)];
    edge.ring(&blows(&hits, |i| blow(0.00005, 1.0, 0.003, seed + i)), seconds * 1.6).drive(Shape::Tanh, 9.0)
}

/// The edge of a hard blow by itself, torn and cut flat. It goes on top when everything else is done, so that nothing softens it.
fn crack(hz: f64, seed: u64) -> Sound {
    let s = crunch(0.012, hz, seed).add(&crunch(0.035, hz * 0.55, seed + 1), 0.0, -2.0);
    s.add(&clank(0.05, hz * 0.3, seed + 2), 0.0, 0.0).peak_to(0.0).drive(Shape::Clip, 9.0)
}

/// A restless hand between -1 and 1, about `rate` moves a second.
struct Restless(Rng, Svf);

impl Restless {
    fn new(seed: u64) -> Self {
        Self(Rng::new(seed), Svf::default())
    }
    fn at(&mut self, rate: f64) -> f64 {
        let x = self.0.white() * (SR / rate).sqrt() * 0.8;
        self.1.run(x, rate, 0.7)[0].clamp(-1.0, 1.0)
    }
}

/// Seconds of a sixteenth.
fn step(bpm: f64) -> f64 {
    15.0 / bpm
}

/// Plays the sound earlier or later than it is: `ahead` gives seconds for every time.
pub(super) fn warp(s: Sound, mut ahead: impl FnMut(f64) -> f64) -> Sound {
    let x = &s.0;
    let at = |k: usize, c: usize| x.get(k).map_or(0.0, |x| x[c] as f64);
    let one = |i: usize| {
        let place = (i as f64 + ahead(i as f64 / SR) * SR).max(1.0);
        let (k, t) = (place as usize, place.fract());
        [0, 1].map(|c| {
            let [a, b, d, e] = [at(k - 1, c), at(k, c), at(k + 1, c), at(k + 2, c)];
            (b + 0.5 * t * (d - a + t * (2.0 * a - 5.0 * b + 4.0 * d - e + t * (3.0 * (b - d) + e - a)))) as f32
        })
    };
    Sound((0..x.len()).map(one).collect())
}

/// Rust: the sound trembles in time by up to `depth` seconds, at random, about `rate` times a second. Fast and small it turns clean tones
/// rough, the higher the more. Slow and large it makes a sheet sway.
fn tremble(s: Sound, depth: f64, rate: f64, seed: u64) -> Sound {
    let mut hand = Restless::new(seed);
    warp(s, |_| depth * (hand.at(rate) - 1.0))
}

/// What every blow goes through until its parts are one thing: rust, an overdriven stage, a compressor that lets the edge pass and
/// lifts the body, the workshop, `room` dB louder than the blow, and a second stage that takes the room as well.
fn weld(s: Sound, rust: f64, hot: f64, room: f64) -> Sound {
    tremble(s.peak_to(0.0), rust * 1e-5, 240.0, 7)
        .drive(Shape::Clip, hot)
        .peak_to(0.0)
        .squash(Squash { threshold: -18.0, ratio: 3.0, attack: 0.005, release: 0.09 })
        .peak_to(0.0)
        .space(&SHOP, room)
        .high_pass(32.0)
        .peak_to(0.0)
        .drive(Shape::Tube, hot * 0.8)
}

/// A blow is loudest and brightest where it lands, and overdriven stages take that away. This gives it back: an edge of 50 ms from `at`
/// on, a body that is 60 dB down after `seconds`, and a tone that closes to `dark` Hz on the way.
fn shut(s: Sound, at: f64, seconds: f64, dark: f64) -> Sound {
    let mut low = [Svf::default(); 2];
    s.peak_to(0.0).map(|t, x| {
        let t = (t - at).max(0.0);
        let level = 0.58 * fall(t, 0.09) + 0.42 * fall(t, seconds);
        let hz = glide(t, 14_000.0, dark, seconds * 0.35);
        [0, 1].map(|c| low[c].run(x[c], hz, 0.6)[0] * level)
    })
}

/// The hall answers a blow, and it is overdriven as well: a dark wall that rises behind it, `level` dB louder than the blow.
fn hall(s: Sound, level: f64) -> Sound {
    let s = s.peak_to(0.0);
    let wall = s.clone().only_space(&HALL).eq(330.0, 0.8, -4.0).peak_to(0.0).drive(Shape::Tube, 9.0);
    s.add(&wall, 0.0, level)
}

/// The end of every chain: no rumble, the highest peaks pressed by up to 6 dB, a soft end, one level.
fn done(s: Sound, seconds: f64) -> Sound {
    s.high_pass(28.0).peak_to(0.0).drive(Shape::Tanh, 6.0).cut(0.0, seconds).fade_out(seconds * 0.4).peak_to(-1.0)
}

/// Pressure is never steady. Level and brightness of a noise flutter, slow and fast, while it closes from `from` to `to` Hz. This
/// comes after the overdriven stages, which would press it flat again.
fn flutter(s: Sound, from: f64, to: f64, seconds: f64, seed: u64) -> Sound {
    let mut hand = [0, 1, 2, 3].map(|k| Restless::new(seed + k));
    let mut low = [Svf::default(); 2];
    s.map(|t, x| {
        let push = (0.8 + 0.9 * hand[0].at(10.0) + 0.9 * hand[1].at(33.0)).max(0.06);
        let hz = glide(t, from, to, seconds) * 2f64.powf(0.9 * hand[2].at(12.0) + 0.5 * hand[3].at(60.0));
        [0, 1].map(|c| low[c].run(x[c], hz, 1.3)[0] * push)
    })
}

/// Iron that screams: sines that bend each other, at places that do not fit together. Dense and bright at once, then it closes to
/// the tone `f`. `bite` 0.5 is iron, 1.0 is scrap. This is the dirt between the tones of a ring.
fn clang(f: f64, bite: f64, seconds: f64, seed: u64) -> Sound {
    let mut o = [Osc::default(); 5];
    let (mut r, mut hand) = (Rng::new(seed), Restless::new(seed + 1));
    Sound::stereo(seconds, |t| {
        let open = bite * (0.75 * fall(t, seconds * 0.5) + 0.25 * fall(t, seconds * 1.5));
        let shake = 1.0 + 0.006 * hand.at(70.0);
        let high = o[0].sine(f * 5.43 * shake, 0.03 * r.white());
        let a = o[1].sine(f * 1.47 * shake, 0.6 * open * high);
        let b = o[2].sine(f * 2.76 * shake, 0.4 * open * high);
        let level = fall(t, seconds) * rise(t, 0.0005);
        [o[3].sine(f, open * (a + 0.5 * b)) * level, o[4].sine(f * 1.004, open * (a - 0.5 * b)) * level]
    })
}

/// Exactly `seconds` long, and what rings on after that lies over the beginning: plays in circles.
fn looped(s: Sound, seconds: f64) -> Sound {
    let n = frames(seconds);
    let mut s = s.high_pass(28.0);
    let tail = Sound(s.0.get(n..).map_or(vec![], |t| t[..t.len().min(n)].to_vec()));
    s.0.resize(n, [0.0; 2]);
    s.add(&tail, 0.0, 0.0).fade_in(0.001).fade_out(0.001).peak_to(-1.0)
}

/// The same sound at the far end of the hall, for answers, breaks and depth. Works with every short sound here.
pub fn far(s: Sound) -> Sound {
    let near = s.clone().low_pass(3600.0).peak_to(0.0);
    // The walls close by answer first, then the hall.
    let hall = s.low_pass(5200.0).space(&SHOP, 2.0).only_space(&CAVE).peak_to(0.0).drive(Shape::Tube, 9.0);
    done(near.gain(1.0).add(&hall.eq(1200.0, 0.7, 2.0).low_pass(4600.0).peak_to(0.0), 0.0, -6.0), 3.4)
}

/// Only the first `seconds` of a sound, for patterns in which it plays often.
pub fn short(s: Sound, seconds: f64) -> Sound {
    s.cut(0.0, seconds).fade_out(seconds * 0.6).peak_to(-1.0)
}

// The kitchen -------------------------------------------------------------------------------------------------------

/// A heavy cast-iron pan, struck with a ladle. `note` is the pitch one hears, best from 33 to 55: melodies can be played on it.
pub fn pan(note: f64) -> Sound {
    let f = hz(note);
    let iron = Thing {
        hz: f,
        tones: 60,
        seconds: 0.75,
        damp: 0.35,
        tilt: -0.3,
        split: 5.0,
        stiff: 0.004,
        knock: 0.3,
        gap: 0.14,
        seed: 3,
        ..IRON
    };
    let s = iron.ring(&blow(0.0004, 1.2, 0.012, 1), 1.0).add(&clang(f, 0.6, 0.55, 5), 0.0, -2.0);
    let s = s.add(&thud(f * 3.4, f, 0.035, 0.34), 0.0, 1.0).add(&clank(0.10, 500.0, 4), 0.0, 0.0);
    let s = weld(s.add(&crunch(0.035, 1800.0, 2), 0.0, -1.0), 9.0, 15.0, -4.0);
    done(hall(shut(s, 0.0, 1.1, 14_000.0).eq(3100.0, 0.8, -3.0).low_pass(7500.0), -5.0), 1.7)
}

/// A cleaver goes into the board: a crack that is cut flat, a block of wood, steel that shudders in it, and the whole workshop
/// behind. This is the snare.
pub fn cleaver() -> Sound {
    let block = Thing { hz: 186.0, seconds: 0.30, tilt: -0.7, seed: 21, ..WOOD };
    let blade = Thing {
        hz: 270.0,
        tones: 80,
        seconds: 0.32,
        damp: 0.12,
        tilt: -0.2,
        split: 16.0,
        width: 0.9,
        seed: 24,
        stiff: 0.02,
        knock: 0.35,
        gap: 0.08,
        ..IRON
    };
    let mut tail = Restless::new(27);
    let burst = air(0.6, 25, |t| [fall(t, 0.45) * (1.0 + 0.6 * tail.at(70.0)), 1300.0 + 2100.0 * fall(t, 0.25), 0.4]);
    let s = block.ring(&blow(0.0006, 1.2, 0.015, 22), 0.6).add(&thud(400.0, 172.0, 0.018, 0.30), 0.0, 2.0);
    let s = s.add(&crunch(0.10, 2400.0, 28), 0.0, 2.0).add(&clank(0.12, 640.0, 29), 0.0, 0.0);
    // Splinters.
    let s = s.add(&crunch(0.018, 4200.0, 30), 0.0, 1.0).add(&crunch(0.012, 3600.0, 32), 0.011, -3.0);
    let s = s.add(&burst, 0.0, 0.0).add(&blade.ring(&blow(0.0002, 1.0, 0.01, 26), 0.5), 0.0, -3.0);
    let s = shut(weld(s, 6.0, 13.0, -3.0), 0.0, 0.75, 14_000.0).eq(400.0, 0.9, -5.0).eq(2300.0, 0.8, 2.0);
    done(hall(s.low_pass(10_500.0), -4.0), 1.1)
}

/// A drawer full of knives, forks and spoons is slammed: a hard hollow box, and a hundred pieces of steel that crash about in it.
/// In place of a clap.
pub fn cutlery() -> Sound {
    let mut r = Rng::new(51);
    // Everything is thrown to the front, then back, then settles.
    let waves = [(0.0, 1.0, 34), (0.068, 0.6, 26), (0.15, 0.35, 18), (0.26, 0.16, 12)];
    let mut hits: Vec<(f64, f64)> = vec![];
    for (at, force, n) in waves {
        hits.extend((0..n).map(|_| (at + 0.075 * r.unit().powf(1.6), force * (0.15 + 0.85 * r.unit().powi(3)))));
    }
    let mut s = Sound::silence(0.8);
    for k in 0..9usize {
        let own: Vec<(f64, f64)> = hits.iter().skip(k).step_by(9).copied().collect();
        let piece = Thing {
            form: Form::Bar,
            hz: 230.0 * 1.31f64.powi(k as i32) * (1.0 + 0.04 * r.white()),
            tones: 40,
            seconds: 0.16 + 0.16 * r.unit(),
            damp: 0.12,
            tilt: -0.2,
            split: 18.0,
            width: 0.4,
            seed: 52 + k as u64,
            knock: 0.35,
            gap: 0.08,
            ..IRON
        };
        let one = piece.ring(&blows(&own, |i| blow(0.0002, 1.6, 0.007, i + 9 * k as u64)), 0.7);
        s = s.add(&one.pan(1.4 * r.unit() - 0.7), 0.0, -0.8 * k as f64);
    }
    let drawer = Thing { hz: 142.0, seconds: 0.30, tilt: -0.5, seed: 68, ..WOOD };
    let knocks = [(0.0, 1.0), (0.068, 0.45), (0.15, 0.2)];
    let slam = drawer.ring(&blows(&knocks, |i| blow(0.0007, 1.6, 0.02, i)), 0.7).add(
        &thud(280.0, 112.0, 0.025, 0.28),
        0.0,
        1.0,
    );
    let s = s.peak_to(0.0).add(&slam, 0.0, 1.0).add(&crunch(0.12, 1700.0, 69), 0.0, 1.0);
    done(weld(s, 7.0, 14.0, 0.0).eq(3500.0, 0.8, -3.0).low_pass(9500.0), 0.75)
}

/// The door of a big oven falls shut: a deep blow, a frame of steel, the latch, and the grids that rattle inside. For the one of a
/// bar.
pub fn oven_door() -> Sound {
    let door = Thing {
        form: Form::Sheet,
        hz: 54.0,
        tones: 110,
        seconds: 0.9,
        damp: 0.35,
        tilt: -1.0,
        split: 3.0,
        seed: 61,
        stiff: 0.02,
        knock: 0.35,
        gap: 0.12,
        ..IRON
    };
    let grid = Thing {
        form: Form::Bar,
        hz: 260.0,
        tones: 50,
        seconds: 0.4,
        damp: 0.15,
        tilt: -0.4,
        split: 10.0,
        width: 0.9,
        seed: 62,
        knock: 0.35,
        gap: 0.1,
        ..IRON
    };
    let mut r = Rng::new(63);
    let rattle: Vec<(f64, f64)> = (0..13)
        .map(|i| (0.004 + 0.026 * i as f64 + 0.018 * r.unit(), fall(i as f64, 24.0) * (0.3 + 0.7 * r.unit())))
        .collect();
    let s = door.ring(&blow(0.0015, 1.4, 0.03, 64), 1.2).add(&thud(170.0, 42.0, 0.055, 0.6), 0.0, 3.0);
    let s = s.add(&crunch(0.08, 1500.0, 65), 0.0, 0.0).add(&clank(0.14, 360.0, 66), 0.0, 1.0).add(
        &clank(0.08, 700.0, 67),
        0.041,
        -4.0,
    );
    let s = s.add(&grid.ring(&blows(&rattle, |i| blow(0.0002, 1.0, 0.010, i)), 0.8), 0.0, -3.0);
    done(weld(s, 5.0, 14.0, -5.0).eq(3000.0, 0.8, -2.0).low_pass(8500.0).space(&CAVE, -14.0), 1.8)
}

/// Gas catches fire: a pop that hits the chest, and a roar that tears and crackles until it is burnt out. For the first beat of a
/// part.
pub fn fire() -> Sound {
    let open = |t: f64| rise(t, 0.012) * (0.65 * fall(t, 0.9) + 0.35 * fall(t, 2.8));
    // The flame breathes in: it tears off and catches again, seven times a second or so.
    let mut hand = [75, 76, 77].map(Restless::new);
    let flame = air(2.2, 74, |_| [1.0, 420.0, 0.35]).drive(Shape::Clip, 10.0).map(|t, x| {
        let tear = (0.55 + 1.3 * hand[0].at(7.0) + 0.5 * hand[1].at(23.0)).max(0.03);
        x.map(|v| v * open(t) * (1.0 + (tear - 1.0) * rise(t - 0.06, 0.1)))
    });
    let flame = flutter(flame, 4200.0, 300.0, 1.3, 71).peak_to(0.0);
    let sear = air(2.2, 78, |t| {
        let lick = (1.5 * hand[2].at(12.0)).max(0.0);
        [open(t) * lick, 1300.0 + 1500.0 * fall(t, 0.8) + 700.0 * lick, 0.6]
    });
    let pop =
        thud(520.0, 40.0, 0.045, 1.0).add(&crunch(0.05, 2200.0, 79), 0.0, 0.0).add(&crunch(0.12, 700.0, 73), 0.0, 0.0);
    let s = flame.add(&pop.peak_to(0.0).drive(Shape::Clip, 10.0), 0.0, 2.0);
    let s = s.add(&sear, 0.0, -5.0).add(&crackle(1.9, 60.0, 80).drive(Shape::Clip, 6.0).fade_out(1.2), 0.03, -5.0);
    done(hall(s.low_pass(9000.0), -10.0), 2.6)
}

/// The igniter of the hob throws sparks for two beats, never quite evenly, and then the gas catches fire. It starts two beats before
/// the place where it burns.
pub fn burner(bpm: f64) -> Sound {
    let on = 8.0 * step(bpm);
    let sparks = [
        (0.0, -3.0),
        (1.13, -6.0),
        (2.0, -1.0),
        (3.31, -9.0),
        (4.08, -2.0),
        (5.1, -6.0),
        (6.06, 0.0),
        (6.61, -5.0),
        (7.14, -1.0),
    ];
    let mut s = Sound::silence(on);
    for (k, (at, level)) in sparks.into_iter().enumerate() {
        // An arc: a crack, and for a moment the mains hum in it.
        let seed = 82 + 5 * k as u64;
        let (mut hum, mut r) = (Osc::default(), Rng::new(seed));
        let arc = Sound::new(0.07, |t| (hum.saw(100.0) + 0.7 * r.white()) * fall(t, 0.07) * rise(t, 0.001));
        let one =
            arc.drive(Shape::Clip, 14.0).high_pass(500.0).peak_to(0.0).add(&crunch(0.012, 4200.0, seed + 2), 0.0, 3.0);
        let one = one.add(&clank(0.05, 700.0 + 60.0 * k as f64, seed), 0.0, -1.0).add(
            &thud(260.0, 120.0, 0.015, 0.07),
            0.0,
            -4.0,
        );
        s = s.add(&one, at * step(bpm), level);
    }
    let s = hall(weld(s, 6.0, 11.0, -3.0).low_pass(10_000.0), -6.0).peak_to(0.0);
    // The gas flows before it burns.
    let gas = air(on, 84, |_| [1.0, 900.0, 0.4]).map(|t, x| x.map(|v| v * (t / on).powi(3)));
    let gas = flutter(gas, 500.0, 2600.0, on, 85).fade_out(0.01).peak_to(0.0);
    done(s.gain(-4.0).add(&gas, 0.0, -13.0).add(&fire(), on, 0.0), on + 2.6)
}

/// Small bursts at random, about `rate` a second: fat, sparks, embers.
fn crackle(seconds: f64, rate: f64, seed: u64) -> Sound {
    let mut r = Rng::new(seed);
    let mut force = [vec![0.0f64; frames(seconds)], vec![0.0f64; frames(seconds)]];
    let mut t = 0.0;
    while t < seconds - 0.01 {
        // One pop is two or three, close together.
        let (loud, side) = (r.unit().powi(3), r.unit());
        for k in 0..2 + (r.unit() * 2.0) as usize {
            let at = frames(t + k as f64 * 0.0012 * r.unit());
            let one = blow(0.0001 + 0.0005 * r.unit(), 0.8, 0.0015, (t * 1e5) as u64 + k as u64);
            for (f, share) in force.iter_mut().zip([side, 1.0 - side]) {
                f[at.min(frames(seconds))..].iter_mut().zip(&one).for_each(|(f, x)| *f += x * loud * share);
            }
        }
        t -= (1.0 - r.unit()).ln() / rate;
    }
    let skin = |seed: u64| Thing {
        hz: 1250.0,
        tones: 24,
        seconds: 0.012,
        damp: 0.3,
        tilt: 0.8,
        split: 60.0,
        width: 0.0,
        seed,
        ..IRON
    };
    let [l, r] = [skin(5).ring(&force[0], seconds), skin(6).ring(&force[1], seconds)];
    Sound(l.0.iter().zip(&r.0).map(|(l, r)| [l[0], r[0]]).collect()).peak_to(0.0)
}

/// One stroke of a blade along the sharpening steel, `seconds` long: 0.05 is a closed hat, 0.12 a half open one, and longer than
/// that it begins to whistle. Its noise lies in the tones of the blade, so that it is steel and not air.
pub fn whet(seconds: f64) -> Sound {
    let (mut r, mut hand) = (Rng::new(61), [Restless::new(62), Restless::new(63)]);
    let force: Vec<f64> = (0..frames(seconds * 1.6))
        .map(|i| {
            let t = i as f64 / SR;
            // The steel has ridges, and nobody holds a blade still.
            let ridge = 0.45 + 0.55 * (TAU * 190.0 * t * (1.0 + 0.5 * t / seconds)).sin().max(-0.6);
            let press = (0.6 + 0.8 * hand[0].at(26.0) + 0.5 * hand[1].at(130.0)).max(0.05);
            r.white() * ridge * press * rise(t, 0.002) * fall(t, seconds * 1.3)
        })
        .collect();
    let blade = |hz: f64, seed: u64| Thing {
        form: Form::Sheet,
        hz,
        tones: 130,
        seconds: 0.05 + 0.3 * seconds,
        damp: 0.0,
        tilt: 0.3,
        split: 37.0,
        width: 0.9,
        seed,
        ..IRON
    };
    let s = blade(690.0, 64).ring(&force, seconds + 0.3).add(&blade(1130.0, 65).ring(&force, seconds + 0.3), 0.0, 0.0);
    let s =
        weld(s.add(&crack(4600.0, 66), 0.0, -3.0), 5.0, 15.0, -6.0).map(|t, x| x.map(|v| v * fall(t, seconds * 1.7)));
    done(hall(s.high_pass(600.0).low_pass(11_500.0), -13.0), seconds * 1.5 + 0.2)
}

/// A big pot boils, a loop of two bars: it churns deep down, and the steam makes the lid hammer in a rhythm.
pub fn boil(bpm: f64) -> Sound {
    let one = step(bpm);
    let long = 32.0 * one;
    let mut hand = [Restless::new(121), Restless::new(122), Restless::new(123)];
    let mut r = Rng::new(124);
    // The water: turbulence that beats against the wall of the pot.
    let churn: Vec<f64> = (0..frames(long))
        .map(|i| {
            let beat = (i as f64 / SR / one).rem_euclid(4.0);
            r.white() * (0.35 + 0.9 * hand[0].at(9.0) + 0.7 * hand[1].at(33.0)).max(0.0) * (0.4 + 0.6 * rise(beat, 2.2))
        })
        .collect();
    let pot = Thing { hz: 66.0, tones: 26, seconds: 0.25, damp: 0.5, tilt: -2.4, width: 0.9, seed: 125, ..IRON };
    let water = air(long, 126, |_| [(0.3 + 1.1 * hand[2].at(26.0)).max(0.0), 380.0, 0.6]);
    let pattern = [
        (2, 0.8),
        (3, 0.4),
        (6, 1.0),
        (7, 0.3),
        (9, 0.5),
        (10, 0.9),
        (13, 0.45),
        (14, 1.0),
        (15, 0.7),
        // The second bar.
        (18, 0.9),
        (21, 0.55),
        (22, 1.0),
        (25, 0.4),
        (26, 0.8),
        (27, 0.6),
        (29, 0.8),
        (30, 1.0),
        (31, 0.4),
    ];
    let mut s = pot.ring(&churn, long).add(&water, 0.0, -9.0);
    // It never lands on the same place twice.
    for side in 0..3usize {
        let mut hits = vec![];
        for (at, force) in pattern.iter().skip(side).step_by(3) {
            let t = *at as f64 * one;
            hits.push((t, *force));
            hits.push((t + 0.017 + 0.008 * r.unit(), force * (0.25 + 0.4 * r.unit())));
            hits.push((t + 0.036 + 0.012 * r.unit(), force * 0.35 * r.unit()));
        }
        let lid = Thing {
            hz: [196.0, 233.0, 174.0][side],
            tones: 60,
            seconds: 0.24,
            damp: 0.2,
            tilt: -0.5,
            split: 9.0,
            width: 0.7,
            seed: 127 + side as u64,
            knock: 0.35,
            gap: 0.1,
            ..IRON
        };
        let one = lid.ring(&blows(&hits, |i| blow(0.0003, 1.2, 0.010, i + 11 * side as u64)), long + 0.2);
        s = s.add(&one, 0.0, -1.0);
    }
    looped(weld(s, 6.0, 13.0, -4.0).eq(3200.0, 0.8, -2.0).low_pass(8500.0), long)
}

/// The bell of the timer, struck once: rusty and dark, with a striker that rattles on it. Best from 55 to 72.
pub fn bell(note: f64) -> Sound {
    let brass = Thing {
        hz: hz(note),
        tones: 50,
        seconds: 1.7,
        damp: 0.35,
        tilt: -0.9,
        split: 6.0,
        width: 0.9,
        seed: 141,
        stiff: 0.004,
        knock: 0.35,
        gap: 0.15,
        ..IRON
    };
    let case = Thing { hz: 158.0, seconds: 0.16, seed: 142, ..WOOD };
    let s = brass.ring(&blow(0.0002, 1.2, 0.007, 144), 2.2);
    let s = s.add(&case.ring(&blow(0.0008, 1.0, 0.008, 154), 2.2), 0.0, -1.0);
    let s = s.add(&clank(0.09, 700.0, 149), 0.0, 0.0).add(&crunch(0.03, 1500.0, 147), 0.0, -2.0);
    let s = weld(tremble(s, 0.0004, 5.0, 148), 9.0, 15.0, -3.0).eq(3400.0, 0.7, -5.0).low_pass(7000.0);
    done(s.space(&CAVE, -8.0), 2.6)
}

// The factory -------------------------------------------------------------------------------------------------------

/// An anvil under a sledgehammer: iron on iron, short and dirty, with the block it stands on and the hall around it. `note` from 33
/// to 52.
pub fn anvil(note: f64) -> Sound {
    let f = hz(note);
    let steel = Thing {
        form: Form::Bar,
        hz: f,
        tones: 90,
        seconds: 0.5,
        damp: 0.2,
        tilt: -0.8,
        split: 13.0,
        width: 0.7,
        seed: 173,
        stiff: 0.008,
        knock: 0.35,
        gap: 0.08,
    };
    let block = Thing { hz: 78.0, seconds: 0.35, tilt: -0.6, seed: 162, ..WOOD };
    // The hammer jumps once, and the anvil shakes on its block.
    let hit = blows(&[(0.0, 1.0), (0.094, 0.25)], |i| blow(0.0002, 1.8, 0.015, 163 + i));
    let s = steel.ring(&loose(hit, 3.0, 0.45, 160), 0.9).add(&block.ring(&blow(0.0010, 1.4, 0.02, 164), 0.6), 0.0, 3.0);
    let s = s.add(&clang(f * 1.5, 0.9, 0.35, 167), 0.0, -3.0).add(&thud(330.0, 62.0, 0.04, 0.5), 0.0, 6.0);
    let s = s.add(&clank(0.18, 300.0, 165), 0.0, 1.0).add(&crunch(0.12, 1300.0, 166), 0.0, 3.0);
    let s = s.add(&crunch(0.02, 3800.0, 169), 0.0, 2.0);
    let s = shut(weld(s, 13.0, 18.0, -4.0), 0.0, 0.95, 1100.0).eq(380.0, 0.9, -3.0);
    let s = s.add(&thud(190.0, 58.0, 0.05, 0.6).drive(Shape::Tube, 9.0), 0.0, -2.0);
    done(hall(s.low_pass(9000.0), -5.0), 1.7)
}

/// A steel girder crashes on concrete: it bounces from end to end, the floor breaks, and it groans until it lies. `note` from 24 to
/// 40.
pub fn girder(note: f64) -> Sound {
    let f = hz(note);
    // One end, then the other, and ever closer together, but never evenly. Each end has its own tone.
    let falls = [
        (0.0, 1.0, 1.0),
        (0.117, 0.5, 1.34),
        (0.183, 0.7, 0.89),
        (0.262, 0.3, 1.62),
        (0.291, 0.35, 1.13),
        (0.362, 0.16, 1.4),
    ];
    let mut s = Sound::silence(1.6);
    for (k, (at, force, tone)) in falls.into_iter().enumerate() {
        let k = k as u64;
        let mut r = Rng::new(190 + k);
        let steel = Thing {
            form: Form::Bar,
            hz: f * tone,
            tones: 80,
            seconds: 0.5 + 0.6 * r.unit(),
            damp: 0.25,
            tilt: -0.5,
            split: 6.0,
            width: 0.9,
            seed: 173 + k,
            stiff: 0.006,
            knock: 0.35,
            gap: 0.08,
        };
        // Stones that jump after the blow.
        let gravel = crackle(0.22, 200.0, 191 + k).drive(Shape::Clip, 6.0).map(|t, x| x.map(|v| v * fall(t, 0.3)));
        let floor = crunch(0.08 + 0.10 * r.unit(), 700.0 + 900.0 * r.unit(), 176 + k).add(&gravel, 0.004, -3.0);
        let floor = floor.add(&crunch(0.02, 3000.0 + 1500.0 * r.unit(), 200 + k), 0.0, 2.0);
        let one = steel.ring(&loose(blow(0.0003, 2.0, 0.03, 172 + k), 2.4, 0.5, 210 + k), 1.2);
        let one = one.add(&clang(f * 2.0 * tone, 0.7, 0.3, 180 + k), 0.0, -5.0).add(&floor, 0.0, 1.0);
        let one = one.add(&clank(0.16, 300.0 + 80.0 * r.unit(), 186 + k), 0.0, 0.0);
        let one = weld(one.add(&thud(f * 5.0, f * 1.1, 0.045, 0.45), 0.0, 4.0), 9.0, 16.0, -5.0);
        s = s.add(&shut(one, 0.0, 1.0 - 0.1 * k as f64, 1300.0), at, db(force));
    }
    let s = s.eq(330.0, 0.8, -4.0).add(&thud(170.0, f * 1.1, 0.06, 0.9).drive(Shape::Tube, 9.0), 0.0, -2.0);
    done(hall(s.low_pass(9000.0), -5.0), 2.2)
}

/// A pipe that whistles and rattles while something rushes through it: `x` over itself again and again, a few milliseconds later.
fn whistle(x: Sound, delays: [f64; 3], back: f64) -> Sound {
    let mut lines = delays.map(|d| (vec![[0.0f64; 2]; frames(d).max(2)], 0usize));
    x.map(|_, x| {
        let mut y = [0.0; 2];
        for (k, (line, at)) in lines.iter_mut().enumerate() {
            let old = line[*at];
            // The next frame lies before it: their mean takes the edge off every round.
            let next = line[(*at + 1) % line.len()];
            let now = [0, 1].map(|c| x[c] + back * (0.5 * old[c] + 0.5 * next[c]));
            line[*at] = now;
            *at = (*at + 1) % line.len();
            y = [y[0] + now[k % 2], y[1] + now[1 - k % 2]];
        }
        y
    })
}

/// A blast of steam out of a valve, `seconds` long: the valve bangs, the pipe whistles while the pressure falls, and nothing of it is
/// steady.
fn steam(seconds: f64) -> Sound {
    let long = seconds * 1.35;
    let mut hand = [Restless::new(91), Restless::new(92), Restless::new(93), Restless::new(98), Restless::new(99)];
    let open = |t: f64| rise(t, 0.001) * (0.6 * fall(t, seconds * 0.35) + 0.4 * fall(t, seconds * 1.2));
    let jet = air(long, 94, |t| {
        let shake = (0.55 + 0.9 * hand[0].at(11.0) + 0.9 * hand[1].at(48.0)).max(0.04);
        [open(t) * shake, (900.0 + 3300.0 * fall(t, seconds * 0.8)) * (1.0 + 0.45 * hand[2].at(7.0)), 0.6]
    });
    let pipe = whistle(jet.clone(), [0.00083, 0.00131, 0.00237], 0.88).peak_to(0.0);
    let tone =
        air(long, 97, |t| [open(t), (1150.0 + 1500.0 * fall(t, seconds)) * (1.0 + 0.06 * hand[3].at(12.0)), 14.0]);
    let boiler = air(long, 100, |t| [open(t) * (0.4 + 1.1 * hand[4].at(22.0)).max(0.0), 330.0, 0.7]);
    let valve =
        clank(0.08, 420.0, 95).add(&crunch(0.03, 1500.0, 96), 0.0, 0.0).add(&thud(260.0, 120.0, 0.02, 0.10), 0.0, 0.0);
    let s = pipe.add(&jet, 0.0, -7.0).add(&tone, 0.0, -8.0).add(&boiler, 0.0, -4.0).add(&valve.peak_to(0.0), 0.0, 1.0);
    done(weld(s, 6.0, 13.0, -1.0).eq(3400.0, 0.8, -3.0).high_pass(140.0).low_pass(10_000.0), long)
}

/// A press comes down with everything at once, springs back a little, and an eighth later it lets its steam go. For the one of
/// a bar.
pub fn press(bpm: f64) -> Sound {
    let frame = Thing {
        form: Form::Bar,
        hz: 58.0,
        tones: 80,
        seconds: 0.9,
        damp: 0.25,
        tilt: -0.6,
        split: 4.0,
        seed: 211,
        stiff: 0.01,
        knock: 0.35,
        gap: 0.1,
        ..IRON
    };
    let plate = Thing { form: Form::Sheet, hz: 112.0, tones: 110, seconds: 0.6, seed: 212, ..frame };
    let hit = blows(&[(0.0, 1.0), (0.083, 0.3)], |i| blow(0.0007, 1.8, 0.035, 213 + i));
    let s = frame.ring(&hit, 1.3).add(&plate.ring(&hit, 0.9), 0.0, 0.0).peak_to(0.0);
    let s = s.add(&crunch(0.12, 1400.0, 216), 0.0, 1.0).add(&clank(0.24, 300.0, 217), 0.0, 2.0).add(
        &thud(210.0, 36.0, 0.05, 0.85),
        0.0,
        6.0,
    );
    let s = weld(s, 6.0, 15.0, -3.0).eq(3000.0, 0.8, -2.0).low_pass(8000.0).peak_to(0.0);
    done(s.add(&steam(0.6), 2.0 * step(bpm), -7.0).space(&CAVE, -12.0), 1.9)
}

/// A big motor runs, a loop of one bar: every sixteenth its shaft knocks in the bearing, heavier on the offbeats, and the air and
/// the gears howl on `note` (24 to 36). Machine and bass in one.
pub fn motor(bpm: f64, note: f64) -> Sound {
    let one = step(bpm);
    let bar = 16.0 * one;
    let f = hz(note);
    let load = |k: usize| [0.45, 0.5, 1.0, 0.65][k % 4];
    let turn = |t: f64, seconds: f64| {
        let k = t / one;
        load(k as usize) * fall(k.fract(), seconds) * rise(k.fract(), 0.05)
    };
    let mut r = Rng::new(221);
    let hits: Vec<(f64, f64)> = (0..48)
        .map(|i| {
            let whole = i % 3 == 0;
            let place = if whole { (i / 3) as f64 } else { (i as f64 + 0.35 * r.white()) / 3.0 };
            (place * one, load(i / 3) * if whole { 1.0 } else { 0.12 + 0.3 * r.unit() })
        })
        .collect();
    let house = Thing {
        form: Form::Bar,
        hz: f * 2.0,
        tones: 70,
        seconds: 0.3,
        damp: 0.2,
        tilt: -0.5,
        split: 5.0,
        width: 0.8,
        seed: 222,
        knock: 0.35,
        gap: 0.1,
        ..IRON
    };
    // The hum is air that the shaft pushes through the housing: noise, squeezed into the tones of the machine.
    let mut hand = [Restless::new(223), Restless::new(224), Restless::new(225)];
    let push: Vec<f64> = (0..frames(bar)).map(|i| r.white() * (0.3 + turn(i as f64 / SR, 2.4))).collect();
    let coil = Thing {
        form: Form::Tube,
        hz: f,
        tones: 6,
        seconds: 0.5,
        damp: 0.6,
        tilt: -1.5,
        split: 0.6,
        width: 0.2,
        seed: 226,
        ..IRON
    };
    let hum = coil.ring(&push, bar).add(&coil.ring(&push, bar).speed(0.5).cut(0.0, bar), 0.0, -6.0);
    let howl = air(bar, 227, |t| {
        [0.35 + turn(t, 2.5) * (0.8 + 0.5 * hand[0].at(6.0)), f * 24.0 * (1.0 + 0.03 * hand[1].at(2.0)), 7.0]
    });
    let belt = air(bar, 228, |t| [(0.12 + turn(t, 1.4)) * (0.6 + 0.9 * hand[2].at(70.0)).max(0.0), 1500.0, 0.6]);
    let s = house.ring(&blows(&hits, |i| blow(0.0004, 1.4, 0.010, i)), bar + 0.2).add(&hum, 0.0, 1.0);
    let s = s.add(&belt, 0.0, -5.0).add(&howl, 0.0, -13.0);
    looped(weld(s, 5.0, 15.0, -5.0).low_pass(7000.0), bar)
}

// Instruments -------------------------------------------------------------------------------------------------------

/// A drum machine whose lanes have a level and a place, in the small room and at the mouth of the hall.
fn machine<'a>(s: &'a mut Score, name: &str, sounds: &[(usize, Sound)], mix: &[(usize, f32, f32)]) -> Part<'a> {
    mix.iter()
        .fold(s.kit(name, sounds), |p, (l, level, pan)| {
            p.set(lane(*l, drum::LEVEL), *level).set(lane(*l, drum::PAN), *pan)
        })
        .room(-10.0)
        .cave(-20.0)
}

/// The kitchen as a drum machine, for `pat`. `S` is the cleaver, `A` the same far away, `C` the cutlery, `H` and `O` a blade on the
/// sharpening steel, closed and half open, `L`, `T` and `R` three heavy pans (E2, B2, E3), `B` the bell of the timer, `Y` the oven door. No
/// kick.
pub fn kitchen<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    use lanes::*;
    let sounds = [
        (S, cleaver()),
        (A, far(cleaver())),
        (C, cutlery()),
        (H, whet(0.05)),
        (O, whet(0.12)),
        (L, pan(40.0)),
        (T, pan(47.0)),
        (R, pan(52.0)),
        (B, bell(64.0)),
        (Y, oven_door()),
    ];
    let mix = [
        (A, -8.0, 0.3),
        (C, -3.0, 0.2),
        (H, -5.0, -0.25),
        (O, -7.0, 0.2),
        (T, -2.0, 0.25),
        (R, -4.0, -0.3),
        (B, -9.0, -0.35),
    ];
    machine(s, name, &sounds, &mix)
}

/// The factory as a drum machine. `S` is the anvil, `T` a bigger and `B` a smaller one, `A` the anvil far away, `L` a girder, `C` the
/// press, `H` and `O` the sharpening steel, `Y` the gas that catches fire. No kick.
pub fn factory<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    use lanes::*;
    let sounds = [
        (S, anvil(45.0)),
        (T, anvil(38.0)),
        (B, anvil(52.0)),
        (A, far(anvil(45.0))),
        (L, girder(28.0)),
        (C, press(s.p.tempo.bpm())),
        (H, whet(0.05)),
        (O, whet(0.12)),
        (Y, fire()),
    ];
    let mix = [(T, 0.0, -0.2), (B, -3.0, 0.3), (A, -6.0, 0.25), (H, -5.0, -0.25), (O, -7.0, 0.2)];
    machine(s, name, &sounds, &mix)
}

/// Any of the pitched sounds as an instrument for melodies, in stereo: `note` is the one it was made with, and what the pattern
/// says is what one hears. `melody(s, "Pans", pan(40.0), 40.0)`. Stay within a fifth of `note`.
pub fn melody<'a>(s: &'a mut Score, name: &str, sound: Sound, note: f32) -> Part<'a> {
    s.play(name, sound).set(inst(sampler::ROOT), note).set(inst(sampler::RELEASE), 0.12).bus(Bus::Drums)
}

/// The settings they were listened to with, at 136 BPM.
pub const LIST: List = &[
    ("pan", || pan(40.0)),
    ("pan_far", || far(pan(40.0))),
    ("cleaver", cleaver),
    ("cleaver_far", || far(cleaver())),
    ("cutlery", cutlery),
    ("whet", || whet(0.05)),
    ("bell", || bell(62.0)),
    ("oven_door", oven_door),
    ("fire", fire),
    ("burner", || burner(136.0)),
    ("boil", || boil(136.0)),
    ("anvil", || anvil(45.0)),
    ("anvil_far", || far(anvil(45.0))),
    ("girder", || girder(28.0)),
    ("press", || press(136.0)),
    ("motor", || motor(136.0, 28.0)),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_keeps_the_rules() {
        for (name, make) in LIST {
            let s = make();
            let n = s.0.len() as f64;
            assert!((s.peak() - amp(-1.0)).abs() < 0.001, "{name}: peak {}", s.peak());
            for c in 0..2 {
                let mean = s.0.iter().map(|x| x[c] as f64).sum::<f64>() / n;
                assert!(mean.abs() < 0.002, "{name}: offset {mean}");
            }
            let end = s.0[s.0.len() - 12..].iter().flatten().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(end < 0.05, "{name}: ends at {end}");
        }
    }
}
