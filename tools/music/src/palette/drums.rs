//! Everything of a drum machine but the kick: claps, snares, hats, cymbals, toms and small things, and kits of them.
//! Every sound is made of layers with a time of their own (stick, body, air, room) that go through one overdrive.
use super::List;
use crate::desk::Bus;
use crate::dsp::{Biquad, Osc, Rng, SR, Shape, Sound, Svf, amp, chain, fall, frames, glide, hz, rise};
use crate::notation::{Part, Score, inst, lanes::*};
use crate::space::{ROOM, Room, echo, fold};
use Shape::*;
use pf_model::sampler;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Mutex;

pub const LIST: List = &[
    ("clap_big", clap_big),
    ("clap_tight", clap_tight),
    ("snare_electro", snare_electro),
    ("snare_tight", snare_tight),
    ("snare_hard", snare_hard),
    ("hat_crisp", || hat_crisp(0)),
    ("hat_dark", || hat_dark(1)),
    ("hat_noisy", || hat_noisy(1)),
    ("hat_open", || hat_open(0)),
    ("ride", ride),
    ("crash", crash),
    ("shaker", || shaker(1)),
    ("shaker_back", || shaker(2)),
    ("rim", rim),
    ("clave", clave),
    ("tom_low", || tom(41.0)),
    ("tom_high", || tom(48.0)),
    ("cowbell", cowbell),
    ("wood", || wood(79.0)),
    ("conga", || conga(56.0)),
    ("tick", tick),
];

// Layers ------------------------------------------------------------------------------------------------------------

/// A closet: it glues the layers together and is gone before anybody hears a room.
const CLOSET: Room =
    Room { gap: 0.001, bloom: 0.002, decay: [0.12, 0.16, 0.14, 0.1], low: 240.0, high: 13_000.0, early: (10, 0.017) };
/// A stairwell, for claps: no single echoes, or they would ring like a pipe, and darker the longer it sounds.
const STAIRS: Room =
    Room { gap: 0.008, bloom: 0.012, decay: [0.45, 0.8, 0.62, 0.26], low: 260.0, high: 8500.0, early: (0, 0.0) };
/// The tiled hall of the eighties, made to be shut by a gate.
const TILES: Room =
    Room { gap: 0.001, bloom: 0.004, decay: [1.6, 2.0, 1.5, 0.7], low: 150.0, high: 6000.0, early: (22, 0.03) };

/// Lays sounds over each other, each with its beginning in seconds and its peak in dB. The peak of the sum is 0 dB.
fn layers<const N: usize>(parts: [(Sound, f64, f64); N]) -> Sound {
    parts.into_iter().fold(Sound::default(), |sum, (s, at, by)| sum.add(&s.peak_to(0.0), at, by)).peak_to(0.0)
}

/// The end of every sound: `seconds` long, silent at both ends, the peak at -1 dB.
fn done(s: Sound, seconds: f64) -> Sound {
    s.cut(0.0, seconds).fade_in(0.0002).fade_out(seconds * 0.35).peak_to(-1.0)
}

/// Overdrive for a layer: it gets `by` dB denser and keeps its peak.
fn fat(s: Sound, shape: Shape, by: f64) -> Sound {
    s.peak_to(0.0).drive(shape, by).peak_to(0.0)
}

/// Multiplies with a course in time.
fn course(s: Sound, mut level: impl FnMut(f64) -> f64) -> Sound {
    s.map(|t, x| {
        let g = level(t);
        x.map(|v| v * g)
    })
}

/// Lets the sound through for `hold` seconds and shuts within `close`.
fn gate(s: Sound, hold: f64, close: f64) -> Sound {
    course(s, |t| 1.0 - rise(t - hold, close))
}

/// Noise, on each side its own, in the course that `level` gives.
fn hiss(seconds: f64, seed: u64, mut level: impl FnMut(f64) -> f64) -> Sound {
    let (mut l, mut r) = (Rng::new(seed), Rng::new(seed + 7919));
    Sound::stereo(seconds, |t| {
        let g = level(t);
        [l.white() * g, r.white() * g]
    })
}

/// Noise that comes in bursts, some hundred a second (`rate`), as wires and gravel do.
fn rattle(seconds: f64, rate: f64, seed: u64, level: impl FnMut(f64) -> f64) -> Sound {
    let mut slow = [Biquad::pass(rate, false); 2];
    let (mut l, mut r) = (Rng::new(seed + 31), Rng::new(seed + 37));
    let g = (SR / rate).sqrt();
    hiss(seconds, seed, level)
        .map(|_, x| [x[0] * (slow[0].run(l.white()) * g).abs(), x[1] * (slow[1].run(r.white()) * g).abs()])
}

/// The blow of a stick or a hand that stays on the skin for `contact` seconds: the shorter, the brighter.
fn blow(contact: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    Sound::new(contact, |t| (PI * t / contact).sin() * (1.0 + 0.7 * rng.white()))
}

/// One tone of something that can be struck: Hz, level, and seconds until -60 dB.
type Tone = (f64, f64, f64);

/// What a thing with these tones answers to `hit`. Each side hears some of them louder than the other side does.
fn ring(hit: &Sound, seconds: f64, tones: &[Tone], seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut sum = vec![[0.0f64; 2]; frames(seconds)];
    for (hz, level, decay) in tones.iter().filter(|t| t.0 < 20_000.0) {
        let shrink = fall(1.0 / SR, *decay);
        let (sin, cos) = (TAU * hz / SR).sin_cos();
        let (sin, cos) = (sin * shrink, cos * shrink);
        let place = 0.35 * rng.white();
        for (side, g) in [1.0 + place, 1.0 - place].into_iter().enumerate() {
            let (mut x, mut y, g) = (0.0, 0.0, g * level);
            let mut hit = hit.0.iter();
            for f in &mut sum {
                let h = hit.next().map_or(0.0, |h| h[side] as f64);
                (x, y) = (x * cos - y * sin + h, x * sin + y * cos);
                f[side] += y * g;
            }
        }
    }
    Sound(sum.into_iter().map(|f| f.map(|v| v as f32)).collect())
}

/// A sheet of metal, computed point by point: stiff, and tighter where it is bent, so that a hard blow ends in chaos
/// and the deep tones feed the high ones, as in a cymbal. `size` are its points (30 by 33 is a hat, 42 by 47 a crash),
/// `contact` and `force` are the stick, `loss` is what dies in a second: of all tones, and more of high ones. `place`
/// is the sheet with its two microphones, `stroke` one of many blows that never hit quite the same spot.
fn sheet(
    seconds: f64,
    size: (usize, usize),
    (contact, force): (f64, f64),
    loss: (f64, f64),
    (place, stroke): (u64, u64),
) -> Sound {
    // Songs and kits ask for the same strokes again and again, and each takes a while.
    static DONE: Mutex<BTreeMap<String, Sound>> = Mutex::new(BTreeMap::new());
    let key = format!("{:?}", (seconds, size, contact, force, loss, place, stroke));
    if let Some(s) = DONE.lock().ok().and_then(|d| d.get(&key).cloned()) {
        return s;
    }
    const STIFF: f32 = 0.23 * 0.23;
    const TIGHT: f32 = 0.05;
    let (w, h) = (size.0 + 2, size.1 + 2);
    let mut rng = Rng::new(place);
    let mut spot = |a: f64, b: f64| {
        let mut f = |n: usize| 1 + ((n - 2) as f64 * (a + (b - a) * rng.unit())) as usize;
        f(w) + f(h) * w
    };
    let mut hit = [spot(0.12, 0.3), spot(0.12, 0.3)];
    let ears = [(); 2].map(|_| [(); 4].map(|_| spot(0.08, 0.92)));
    // How hard, and how far from the usual spots. Stroke 0 is exactly as asked.
    let mut hand = Rng::new(stroke);
    let by = if stroke == 0 { [0.5, 0.0, 0.0] } else { [(); 3].map(|_| hand.unit()) };
    let force = force * (0.9 + 0.2 * by[0]);
    hit[0] += (3.0 * by[1]) as usize;
    hit[1] += w * (3.0 * by[2]) as usize;
    let (mut u, mut old, mut next) = (vec![0.0f32; w * h], vec![0.0f32; w * h], vec![0.0f32; w * h]);
    let (mut lap, mut lap_old) = (u.clone(), u.clone());
    let (all, high) = ((2.0 * loss.0 / SR) as f32, (2.0 * loss.1 / SR) as f32);
    let pull = |d: f32| TIGHT * d * d * d / (d * d + 1.0);
    // The four neighbours of a row and the row itself.
    fn around(v: &[f32], y: usize, w: usize) -> [&[f32]; 5] {
        let (r, n) = (y * w, w - 2);
        [&v[r + 1..][..n], &v[r..][..n], &v[r + 2..][..n], &v[r + 1 - w..][..n], &v[r + 1 + w..][..n]]
    }
    let steps = frames(contact).max(1);
    let mut out = Vec::with_capacity(frames(seconds));
    for i in 0..frames(seconds) {
        for y in 1..h - 1 {
            let [c, l, r, a, b] = around(&u, y, w);
            for (k, o) in lap[y * w + 1..][..w - 2].iter_mut().enumerate() {
                *o = l[k] + r[k] + a[k] + b[k] - 4.0 * c[k];
            }
        }
        for y in 1..h - 1 {
            let ([c, l, r, a, b], [lc, ll, lr, la, lb]) = (around(&u, y, w), around(&lap, y, w));
            let (before, lap_before) = (&old[y * w + 1..][..w - 2], &lap_old[y * w + 1..][..w - 2]);
            for (k, o) in next[y * w + 1..][..w - 2].iter_mut().enumerate() {
                let bend = ll[k] + lr[k] + la[k] + lb[k] - 4.0 * lc[k];
                let pulls = pull(l[k] - c[k]) + pull(r[k] - c[k]) + pull(a[k] - c[k]) + pull(b[k] - c[k]);
                *o = 2.0 * c[k] - before[k] - STIFF * bend + pulls - all * (c[k] - before[k])
                    + high * (lc[k] - lap_before[k]);
            }
        }
        if i < steps {
            let f = (force * (PI * (i as f64 + 0.5) / steps as f64).sin().powi(2) / steps as f64) as f32;
            hit.iter().for_each(|k| next[*k] += f);
        }
        std::mem::swap(&mut lap, &mut lap_old);
        std::mem::swap(&mut old, &mut u);
        std::mem::swap(&mut u, &mut next);
        out.push(ears.map(|e| e.iter().map(|k| u[*k] - old[*k]).sum()));
    }
    let out = Sound(out);
    if let Ok(mut d) = DONE.lock() {
        d.insert(key, out.clone());
    }
    out
}

/// A drum, computed point by point as the sheet is: a round skin, tighter the harder it is struck, and wires below it
/// that are thrown off and fall back. The first sound is the skin and the second one the wires, whose rattle comes out
/// of the tone and is not laid over it. A `contact` of one millisecond is a stick, three are a hand.
fn drum(seconds: f64, hz: f64, (contact, force): (f64, f64), loss: (f64, f64), seed: u64) -> (Sound, Sound) {
    const N: usize = 44;
    const MIDDLE: f64 = 21.5;
    const RADIUS: f64 = 20.0;
    const HARD: f32 = 0.5;
    let mut rng = Rng::new(seed);
    let inside: Vec<f32> = (0..N * N)
        .map(|i| if ((i % N) as f64 - MIDDLE).hypot((i / N) as f64 - MIDDLE) < RADIUS { 1.0 } else { 0.0 })
        .collect();
    let mut spot = |r: f64, flat: f64| {
        let (a, d) = (TAU * rng.unit(), r * rng.unit().sqrt());
        (MIDDLE + d * a.cos()).round() as usize + (MIDDLE + d * flat * a.sin()).round() as usize * N
    };
    let hit = [spot(5.0, 1.0), spot(5.0, 1.0)];
    let ears = [(); 2].map(|_| [(); 5].map(|_| spot(17.0, 1.0)));
    let at: Vec<usize> = (0..90).map(|_| spot(18.0, 0.3)).collect();
    // Place, speed, pull, distance at rest, and how loud each side hears it.
    let mut wires: Vec<[f32; 6]> = (0..90)
        .map(|_| {
            let f = TAU * (140.0 + 420.0 * rng.unit()) / SR;
            [0.0, 0.0, (f * f) as f32, 0.02 + 0.05 * rng.unit() as f32, rng.white() as f32, rng.white() as f32]
        })
        .collect();
    let tight = (TAU * RADIUS * hz / SR / 2.405).powi(2);
    let (all, high) = ((2.0 * loss.0 / SR) as f32, (2.0 * loss.1 / SR) as f32);
    let (mut u, mut old, mut next) = (vec![0.0f32; N * N], vec![0.0f32; N * N], vec![0.0f32; N * N]);
    let (mut lap, mut lap_old) = (u.clone(), u.clone());
    let steps = frames(contact).max(1);
    let (mut skin, mut rattle) = (vec![], vec![]);
    let mut bent = 0.0f32;
    for i in 0..frames(seconds) {
        let pull = tight as f32 * (1.0 + 0.5 * bent);
        let mut now = 0.0f32;
        for k in N..N * N - N {
            lap[k] = (u[k - 1] + u[k + 1] + u[k - N] + u[k + N] - 4.0 * u[k]) * inside[k];
        }
        for k in N..N * N - N {
            let v = u[k] - old[k];
            next[k] = (u[k] + v + pull * lap[k] - all * v + high * (lap[k] - lap_old[k])) * inside[k];
            now -= u[k] * lap[k];
        }
        bent += ((now / 40.0).min(2.0) - bent) * 0.01;
        if i < steps {
            let f = (force * (PI * (i as f64 + 0.5) / steps as f64).sin().powi(2) / steps as f64) as f32;
            hit.iter().for_each(|k| next[*k] -= f);
        }
        let mut sum = [0.0f32; 2];
        for (w, k) in wires.iter_mut().zip(&at) {
            let deep = w[0] - next[*k];
            let f = if deep > 0.0 { (HARD * deep + 0.25 * (w[1] - next[*k] + u[*k])).max(0.0) } else { 0.0 };
            w[1] = (w[1] + w[2] * (w[3] - w[0]) - f) * 0.999;
            w[0] += w[1];
            next[*k] += 0.03 * f;
            sum = [sum[0] + f * w[4], sum[1] + f * w[5]];
        }
        std::mem::swap(&mut lap, &mut lap_old);
        std::mem::swap(&mut old, &mut u);
        std::mem::swap(&mut u, &mut next);
        skin.push(ears.map(|e| e.iter().map(|k| u[*k] - old[*k]).sum()));
        rattle.push(sum);
    }
    (Sound(skin), Sound(rattle))
}

/// Noise that three hundred tones of bronze answer to, none in tune with another, in six bits: gravel of metal.
fn gravel(seconds: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(7);
    let tones: Vec<Tone> = (0..300)
        .map(|i| {
            let hz = 1500.0 + 15_000.0 * (i as f64 + rng.unit()) / 300.0;
            let level = -5.0 * (hz / 8200.0).log2().powi(2) - 14.0 * rng.unit();
            (hz, amp(level), 0.35 * (8200.0 / hz).sqrt().min(1.7) * (0.4 + 1.1 * rng.unit()))
        })
        .collect();
    let all = ring(&hiss(seconds + 0.2, seed, |_| 1.0), seconds + 0.2, &tones, 7);
    all.cut(0.2, seconds).peak_to(0.0).crush(6.0, 32_000.0)
}

/// The skin of an electronic drum: three tones that fall into their pitch within a few milliseconds, from `bend`
/// octaves above it.
fn skin(seconds: f64, hz: f64, bend: f64, decay: f64) -> Sound {
    let mut o = [Osc::default(); 3];
    Sound::new(seconds, |t| {
        let f = hz * 2f64.powf(bend * (-t / 0.007).exp());
        let tone = |o: &mut Osc, ratio: f64, long: f64| o.sine(f * ratio, 0.0) * fall(t, decay * long);
        let [a, b, c] = &mut o;
        tone(a, 1.0, 1.0) + 0.45 * tone(b, 1.71, 0.6) + 0.22 * tone(c, 2.63, 0.35)
    })
}

/// The wires below the skin: they rattle at the pitch of the drum first and ring on for `decay` seconds.
fn wires(seconds: f64, hz: f64, decay: f64, seed: u64) -> Sound {
    let mut shake = Osc::default();
    let level = |t: f64| {
        let shake = 1.0 + 0.9 * shake.sine(hz, 0.0) * fall(t, 0.09);
        rise(t, 0.0008) * (0.65 * fall(t, decay * 0.45) + 0.35 * fall(t, decay)) * shake
    };
    // Wires are metal too: half of the noise is a sheet that is held.
    let metal = sheet(seconds, (22, 25), (0.0002, 110.0), (0.8 * 6.9 / decay, 2.0), (5, seed)).high_pass(1500.0);
    layers([(rattle(seconds, 700.0, seed, level), 0.0, 0.0), (metal, 0.0, -2.0)])
}

/// People who clap. Each clap is a crack of a few milliseconds in the hollow of two palms, and everybody has other
/// palms, another place and no sense of time. `beats` says how many hands meet when (seconds, dB).
fn hands(beats: &[(usize, f64, f64)], loose: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut sum = Sound::silence(0.12);
    for (people, at, by) in beats {
        for _ in 0..*people {
            let palm = 820.0 * 2f64.powf(rng.unit() * 1.2);
            let crack = hiss(0.03, (rng.unit() * 1e9) as u64, |t| fall(t, 0.0045) + 0.06 * fall(t, 0.03)).width(0.4);
            let mut f = [[Biquad::band(palm, 1.7), Biquad::band(palm * 2.3, 1.4), Biquad::pass(3800.0, true)]; 2];
            let one = crack.map(|_, x| {
                let ear = |f: &mut [Biquad; 3], x: f64| f[0].run(x) + 0.8 * f[1].run(x) + 0.45 * f[2].run(x);
                [ear(&mut f[0], x[0]), ear(&mut f[1], x[1])]
            });
            let place = 0.85 * rng.white();
            sum = sum.add(&one.peak_to(0.0).pan(place), at + loose * rng.unit(), by - 5.0 * rng.unit());
        }
    }
    sum
}

// Claps and snares --------------------------------------------------------------------------------------------------

/// A crowd in a cellar: many hands that almost meet, the weight of the palms, and concrete that swallows the top
/// first. For the two and the four of a drop. Play it in stereo.
pub fn clap_big() -> Sound {
    let crowd = hands(&[(2, 0.0, -3.0), (2, 0.0095, -4.0), (3, 0.0185, -2.5), (7, 0.029, 0.0)], 0.0014, 11);
    let tail = rattle(0.5, 500.0, 12, |t| rise(t, 0.002) * (0.7 * fall(t, 0.13) + 0.3 * fall(t, 0.34)));
    let mut f = [Svf::default(); 2];
    let tail = tail.high_pass(700.0).map(|t, x| {
        let hz = glide(t, 9000.0, 1300.0, 0.25);
        [f[0].run(x[0], hz, 0.9)[0], f[1].run(x[1], hz, 0.9)[0]]
    });
    let dry = layers([
        (fat(crowd, Tanh, 5.0), 0.0, 0.0),
        (fat(tail, Tanh, 7.0), 0.03, -9.0),
        (skin(0.12, 238.0, 0.6, 0.08), 0.029, -5.0),
    ]);
    let dry = fat(dry, Tube, 6.0).eq(1900.0, 0.8, 3.0);
    done(fat(dry.space(&STAIRS, -5.0).high_pass(170.0), Clip, 3.0), 0.8)
}

/// A few pairs of hands, close and dry. For quick patterns, or on top of a snare.
pub fn clap_tight() -> Sound {
    let crowd = hands(&[(1, 0.0, -4.0), (2, 0.0068, -5.0), (2, 0.0155, -3.0), (4, 0.0255, 0.0)], 0.0016, 29);
    let tail = rattle(0.2, 600.0, 24, |t| rise(t, 0.002) * fall(t, 0.12));
    let dry = layers([
        (fat(crowd, Tanh, 6.0), 0.0, 0.0),
        (fat(tail.high_pass(1000.0).low_pass(9000.0), Tanh, 8.0), 0.026, -10.0),
        (skin(0.1, 345.0, 0.5, 0.06), 0.025, -4.0),
    ]);
    let dry = fat(dry, Tube, 9.0).eq(1150.0, 0.8, 3.0).highs(8500.0, 3.0);
    done(fat(dry.space(&CLOSET, -7.0).high_pass(200.0).width(1.2), Clip, 3.0), 0.24)
}

/// The big snare of electro: a thump at 200 Hz, wires, twelve bits, and a hall of tiles that does not die away but
/// ends.
pub fn snare_electro() -> Sound {
    let (hide, wires) = drum(0.4, 194.0, (0.0007, 70.0), (22.0, 14.0), 31);
    let dry = layers([
        (fat(skin(0.3, 194.0, 1.0, 0.13), Tube, 7.0), 0.0, -3.0),
        (hide, 0.0, -6.0),
        (fat(wires.high_pass(1200.0).low_pass(12_000.0), Clip, 9.0), 0.0, -2.0),
        (hiss(0.04, 32, |t| fall(t, 0.012)).band_pass(4300.0, 0.7), 0.0, 0.0),
    ]);
    let dry = fat(dry, Tanh, 4.0).crush(12.0, 32_000.0);
    // The gate shuts the hall itself, so that its end is as dense as its beginning.
    let hall = Sound(fold(&dry.0, &gate(echo(&TILES, 33), 0.13, 0.09).0));
    let s = layers([(dry, 0.0, 0.0), (fat(hall.high_pass(170.0).eq(6000.0, 0.8, -3.0), Tanh, 6.0), 0.0, -7.0)]);
    done(fat(s.high_pass(130.0), Clip, 4.0), 0.4)
}

/// Short and hard, for techno: all in the first tenth of a second.
pub fn snare_tight() -> Sound {
    let dry = layers([
        (fat(skin(0.2, 198.0, 1.0, 0.12), Tube, 8.0), 0.0, -2.0),
        (ring(&blow(0.001, 55), 0.15, &[(331.0, 1.0, 0.07), (587.0, 0.7, 0.05), (1240.0, 0.5, 0.035)], 55), 0.0, -8.0),
        (fat(wires(0.25, 198.0, 0.16, 51).high_pass(1800.0).low_pass(13_000.0), Clip, 10.0), 0.0, -1.0),
        (
            ring(&blow(0.0002, 53), 0.02, &[(3650.0, 1.0, 0.007), (4900.0, 0.9, 0.006), (6800.0, 0.6, 0.005)], 54),
            0.0,
            -2.0,
        ),
        (hiss(0.03, 52, |t| fall(t, 0.01)).high_pass(3000.0), 0.0, 0.0),
    ]);
    done(fat(fat(dry, Tube, 5.0).space(&CLOSET, -7.0).high_pass(140.0), Clip, 4.0), 0.25)
}

/// The snare of hardcore: driven into the wall, with hands in it and a burning noise.
pub fn snare_hard() -> Sound {
    let (hide, wires) = drum(0.5, 196.0, (0.0005, 110.0), (14.0, 9.0), 61);
    let dry = layers([
        (fat(skin(0.35, 194.0, 1.3, 0.14), Tube, 10.0), 0.0, -2.0),
        (fat(hide, Tube, 9.0), 0.0, -5.0),
        (fat(wires.high_pass(1000.0), Clip, 14.0), 0.0, -1.0),
        (fat(hands(&[(3, 0.0, -3.0), (4, 0.007, 0.0)], 0.002, 62), Clip, 6.0), 0.0, -1.0),
        (hiss(0.03, 63, |t| fall(t, 0.012)).high_pass(2000.0), 0.0, 1.0),
    ]);
    // Lifted before the overdrive and lowered after it: the middle burns, the low end stays whole.
    let burnt = fat(dry.eq(2000.0, 0.8, 8.0), Tube, 17.0).eq(2300.0, 0.8, -3.0).low_pass(12_500.0);
    done(gate(fat(burnt.space(&ROOM, -10.0).high_pass(140.0), Clip, 6.0), 0.18, 0.13), 0.36)
}

// Hats and cymbals --------------------------------------------------------------------------------------------------
// `seed` makes another stroke of the same hat: another spot, a little harder or longer. Two are never the same.

/// Between 0.88 and 1.12, for what differs from stroke to stroke. Stroke 0 is the plain one.
fn about(seed: u64) -> f64 {
    if seed == 0 { 1.0 } else { 0.88 + 0.24 * Rng::new(seed * 71 + 5).unit() }
}

/// Tight, bright bronze, for techno that runs.
pub fn hat_crisp(seed: u64) -> Sound {
    let loss = (55.0 / about(seed), 3.0);
    done(sheet(0.25, (30, 33), (0.0001, 90.0), loss, (1, seed)).high_pass(1200.0), 0.2)
}

/// Lower and rougher, with a hard stick. It leaves the top to others.
pub fn hat_dark(seed: u64) -> Sound {
    let loss = (48.0 / about(seed + 1), 4.0);
    let stick = [(4900.0, 1.0, 0.009), (6200.0, 1.0, 0.008), (7700.0, 0.7, 0.006)];
    let s = layers([
        (sheet(0.25, (34, 38), (0.0002, 130.0), loss, (2, seed)).high_pass(800.0).eq(2600.0, 1.0, -4.0), 0.0, 0.0),
        (ring(&blow(0.0002, seed), 0.03, &stick, seed), 0.0, -5.0),
    ]);
    done(fat(fat(s, Tube, 7.0).low_pass(12_000.0).high_pass(800.0).space(&CLOSET, -15.0), Clip, 2.0).width(0.6), 0.2)
}

/// Dirt in the shape of a hat, for industrial and hard things.
pub fn hat_noisy(seed: u64) -> Sound {
    let loss = (34.0 / about(seed + 2), 3.0);
    let s = sheet(0.25, (30, 33), (0.0001, 150.0), loss, (3, seed)).high_pass(1600.0).eq(3900.0, 1.0, -3.0);
    let s = fat(fat(s, Clip, 10.0).crush(8.0, 27_000.0).highs(9000.0, 3.0), Fold, 2.0);
    done(s.space(&ROOM, -17.0).high_pass(1600.0).width(0.7), 0.2)
}

/// The same pair of discs apart: it breathes out, and the top is gone before the rest.
pub fn hat_open(seed: u64) -> Sound {
    done(sheet(1.0, (30, 33), (0.0002, 90.0), (8.0, 2.2), (121, seed)).high_pass(900.0), 0.8)
}

/// A dry stick, a ping that hides in the wash, and a wash that never stands still. On every beat or every eighth it
/// lifts the last part of a song.
pub fn ride() -> Sound {
    let ping = [(2620.0, 1.0, 0.02), (3480.0, 0.9, 0.017), (4730.0, 0.8, 0.014), (6400.0, 0.5, 0.01)];
    let s = layers([
        (sheet(1.9, (40, 45), (0.0002, 24.0), (2.4, 1.0), (71, 5)).high_pass(300.0), 0.0, 0.0),
        // Almost square: its tones come in pairs that beat, each at its own pace.
        (sheet(1.9, (46, 47), (0.0001, 34.0), (2.8, 1.0), (74, 6)).high_pass(2500.0), 0.0, 0.0),
        (ring(&blow(0.0003, 75), 0.05, &ping, 75), 0.0, -5.0),
    ]);
    done(fat(s.eq(3600.0, 1.1, -4.0).highs(8500.0, 4.0), Tanh, 2.0).space(&ROOM, -19.0), 1.8)
}

/// Bronze that hangs in the air for three seconds. For the first beat of a part. Play it in stereo.
pub fn crash() -> Sound {
    done(sheet(3.0, (42, 47), (0.0002, 70.0), (1.1, 1.3), (81, 0)).high_pass(200.0), 2.95)
}

/// One stroke of a shaker: some hundred beads, each heard by itself. Odd seeds go forward, even ones back and softer.
pub fn shaker(seed: u64) -> Sound {
    let (up, down) = if seed % 2 == 1 { (0.018, 0.09) } else { (0.028, 0.07) };
    let force = |t: f64| if t < up { (t / up).powi(2) } else { fall(t - up, down) };
    let mut rng = Rng::new(seed);
    let mut beads = Sound::silence(0.18);
    for _ in 0..110 {
        let t = 0.13 * rng.unit();
        let v = force(t) * rng.unit().powi(3) * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let side = rng.unit();
        let f = &mut beads.0[frames(t)];
        *f = [f[0] + (v * side) as f32, f[1] + (v * (1.0 - side)) as f32];
    }
    let tones = [
        (3150.0, 0.9, 0.006),
        (4100.0, 0.7, 0.005),
        (5300.0, 0.7, 0.004),
        (7100.0, 1.0, 0.003),
        (9200.0, 1.0, 0.003),
        (11_800.0, 0.9, 0.002),
    ];
    let s = layers([
        (ring(&beads, 0.18, &tones, 95), 0.0, 0.0),
        (rattle(0.18, 420.0, seed, force).high_pass(6500.0), 0.0, -13.0),
    ]);
    // The beads roll in waves.
    let wave = |t: f64| 1.0 + 0.45 * (TAU * 95.0 * t + seed as f64).sin();
    done(fat(course(s, wave), Tanh, 7.0).space(&CLOSET, -13.0).high_pass(1900.0).width(0.7), 0.17)
}

// Wood, skin and small things ---------------------------------------------------------------------------------------

/// The stick on the edge of a snare drum.
pub fn rim() -> Sound {
    let tones =
        [(478.0, 0.8, 0.055), (1120.0, 0.7, 0.045), (1710.0, 1.0, 0.04), (2630.0, 0.7, 0.03), (4180.0, 0.6, 0.02)];
    let s = layers([
        (ring(&blow(0.0003, 101), 0.15, &tones, 101), 0.0, 0.0),
        (hiss(0.02, 102, |t| fall(t, 0.004)).band_pass(3000.0, 0.7), 0.0, -4.0),
        (skin(0.06, 210.0, 0.5, 0.04), 0.0, -8.0),
    ]);
    done(fat(fat(s, Tube, 12.0).space(&CLOSET, -9.0).space(&ROOM, -17.0).high_pass(220.0), Clip, 2.0), 0.25)
}

/// Two hard sticks of wood, high and lonely.
pub fn clave() -> Sound {
    let tones = [(2380.0, 1.0, 0.085), (3790.0, 0.3, 0.035), (5230.0, 0.3, 0.02), (1210.0, 0.5, 0.012)];
    let s = layers([
        (ring(&blow(0.0002, 111), 0.2, &tones, 111), 0.0, 0.0),
        (hiss(0.01, 112, |t| fall(t, 0.004)).band_pass(2600.0, 0.6), 0.0, -4.0),
    ]);
    done(fat(s, Tube, 7.0).space(&CLOSET, -13.0).space(&ROOM, -14.0).high_pass(600.0), 0.3)
}

/// A drum of electronics: it starts far above `note` and dives into it. 41 is a low one, 50 a high one.
pub fn tom(note: f64) -> Sound {
    let f = hz(note);
    // A high one that dives as deep as a low one would say "pew".
    let dive = 1.1 * (100.0 / f).min(1.0).powi(2);
    let (mut a, mut b) = (Osc::default(), Osc::default());
    let body = Sound::new(0.6, |t| {
        let hz = f * (1.0 + dive * (-t / 0.016).exp() + 0.27 * dive * (-t / 0.09).exp());
        let ripple = 0.25 * b.sine(hz * 1.5, 0.0) * fall(t, 0.2);
        a.sine(hz, ripple * 0.5) * fall(t, 0.5 * (90.0 / f).min(1.0).sqrt()) + ripple
    });
    let stick = [(1450.0, 1.0, 0.014), (2300.0, 0.9, 0.011), (3400.0, 0.8, 0.008)];
    let s = layers([
        (fat(body, Tube, 9.0), 0.0, 0.0),
        (fat(drum(0.3, f * 1.02, (0.0006, 60.0), (22.0, 7.0), 124).0.high_pass(f * 1.3), Tube, 5.0), 0.0, -5.0),
        (rattle(0.1, 700.0, 121, |t| fall(t, 0.03)).band_pass(2200.0, 0.6), 0.0, -7.0),
        (ring(&blow(0.0004, 122), 0.03, &stick, 123), 0.0, -3.0),
    ]);
    done(fat(s, Tanh, 7.0).low_pass(10_500.0).space(&ROOM, -14.0).high_pass(50.0), 0.5)
}

/// Two pulses that do not agree, for electro.
pub fn cowbell() -> Sound {
    let (mut a, mut b) = (Osc::default(), Osc::at(0.3));
    let body = Sound::new(0.4, |t| {
        (a.pulse(556.0, 0.5) + 0.9 * b.pulse(838.0, 0.5)) * (0.75 * fall(t, 0.05) + 0.25 * fall(t, 0.28))
    });
    let mut f = [Biquad::band(700.0, 0.9), Biquad::pass(420.0, true), Biquad::pass(4200.0, false)];
    let body = body.map(|_, x| [chain(&mut f, x[0]); 2]);
    let s = layers([
        (fat(body, Tube, 8.0), 0.0, 0.0),
        (
            ring(&blow(0.0002, 131), 0.03, &[(3100.0, 1.0, 0.01), (4300.0, 1.0, 0.009), (5900.0, 0.6, 0.006)], 131),
            0.0,
            -3.0,
        ),
    ]);
    done(fat(s, Tube, 5.0).space(&CLOSET, -13.0).space(&ROOM, -14.0).high_pass(400.0), 0.34)
}

/// A hollow block. `note` is its pitch, 79 is high and 72 low.
pub fn wood(note: f64) -> Sound {
    let f = hz(note);
    let tones = [(1.0, 1.0, 0.055), (1.47, 0.8, 0.04), (2.53, 0.9, 0.035), (3.17, 0.6, 0.022), (4.6, 0.7, 0.012)];
    let s = layers([
        (ring(&blow(0.0003, 141), 0.2, &tones.map(|(r, l, d)| (f * r, l, d)), 141), 0.0, 0.0),
        (rattle(0.02, 1500.0, 142, |t| fall(t, 0.006)).band_pass(3300.0, 0.7), 0.0, 2.0),
    ]);
    done(fat(s, Tube, 12.0).space(&CLOSET, -9.0).space(&ROOM, -15.0).high_pass(f * 0.55), 0.2)
}

/// A hand on a skin, made of one tone that bends another. `note` 56 is a high conga, 51 a low one.
pub fn conga(note: f64) -> Sound {
    let f = hz(note);
    let (mut a, mut b) = (Osc::default(), Osc::default());
    let body = Sound::new(0.45, |t| {
        let hz = f * (1.0 + 0.16 * (-t / 0.011).exp());
        a.sine(hz, b.sine(hz * 1.47, 0.0) * (0.4 * fall(t, 0.045) + 0.04 * fall(t, 0.2))) * fall(t, 0.22)
    });
    let hide = drum(0.3, f, (0.0011, 80.0), (30.0, 9.0), 154).0;
    let s = layers([
        (fat(body, Tube, 5.0), 0.0, -2.0),
        (fat(hide.high_pass(f * 1.4), Tube, 5.0), 0.0, -3.0),
        (fat(rattle(0.06, 900.0, 151, |t| fall(t, 0.022)).high_pass(1200.0).low_pass(5000.0), Tanh, 5.0), 0.0, -1.0),
        (ring(&blow(0.0003, 152), 0.02, &[(1750.0, 1.0, 0.012), (2600.0, 1.0, 0.009)], 153), 0.0, -3.0),
    ]);
    done(fat(s, Tube, 6.0).space(&CLOSET, -11.0).space(&ROOM, -15.0).high_pass(130.0), 0.34)
}

/// Almost nothing: a grain of metal and its echo in a tin, for the gaps between the hats.
pub fn tick() -> Sound {
    let tones =
        [(3170.0, 0.8, 0.014), (4420.0, 0.7, 0.02), (5610.0, 1.0, 0.017), (7350.0, 0.8, 0.012), (9130.0, 0.9, 0.012)];
    let s = layers([
        (ring(&blow(0.0002, 161), 0.06, &tones, 161), 0.0, 0.0),
        (course(gravel(0.05, 162).high_pass(4000.0), |t| fall(t, 0.02)), 0.0, -8.0),
    ]);
    done(fat(s.crush(7.0, 22_000.0), Tube, 9.0).space(&CLOSET, -7.0).high_pass(2000.0).width(1.3), 0.12)
}

// Instruments -------------------------------------------------------------------------------------------------------

/// Strokes in the sound of `hats`, and where each kind begins: ghost, soft, hit, accent, open.
const PLACES: usize = 32;
const KINDS: [(char, usize, usize); 5] = [('g', 0, 5), ('o', 5, 6), ('x', 11, 7), ('X', 18, 6), ('O', 24, 8)];

/// A pair of hats that somebody plays, in stereo. A soft stroke is darker and not only quieter, and each kind has five
/// to eight variants. `closed` is one of the hats above, `open` mostly `hat_open`. Write its patterns with `strokes`.
/// How long the open ones ring is `inst(sampler::DECAY)`: from 0.05 seconds, as good as closed, to 1. It is at 0.5.
pub fn hats<'a>(s: &'a mut Score, name: &str, closed: fn(u64) -> Sound, open: fn(u64) -> Sound) -> Part<'a> {
    const LONG: f64 = 0.75;
    let mut all = Sound::silence(LONG * PLACES as f64);
    for (kind, first, many) in KINDS {
        for k in first..first + many {
            let one = match kind {
                'g' => closed(k as u64).low_pass(5000.0).peak_to(-15.0),
                'o' => closed(k as u64).highs(6500.0, -5.0).peak_to(-8.5),
                'x' => closed(k as u64).peak_to(-4.5),
                'X' => closed(k as u64).highs(7000.0, 1.5).peak_to(-1.0),
                _ => open(k as u64).peak_to(-4.0),
            };
            // The sampler fades in within a millisecond, which is not to cost the stroke its edge.
            all = all.add(&one.cut(0.0, LONG - 0.01).fade_out(0.02), LONG * k as f64 + 0.001, 0.0);
        }
    }
    let set = [
        (sampler::MODE, 1.0),
        (sampler::POLY, 0.0),
        (sampler::VELOCITY, 0.0),
        (sampler::ATTACK, 0.0),
        (sampler::DECAY, 0.5),
        (sampler::SUSTAIN, 0.0),
        (sampler::RELEASE, 0.03),
    ];
    set.iter().fold(s.play(name, all).bus(Bus::Drums).room(-14.0), |part, (i, v)| part.set(inst(*i), *v))
}

/// Patterns for `hats`, one character per step: `g` ghost, `o` soft, `x` hit, `X` accent, `O` open, `2` to `8` a roll
/// of hits, `.` rest and `|` between bars. A stroke rings until the next one shuts the hats, or until the bar ends.
pub fn strokes(text: &str) -> String {
    let steps: Vec<char> = text.chars().filter(|c| *c != ' ').collect();
    let (mut words, mut turn) = (vec![], 0);
    let mut i = 0;
    while let Some(c) = steps.get(i) {
        let rests = steps[i + 1..].iter().take_while(|c| **c == '.').count();
        let roll = c.to_digit(10).filter(|n| (2..=8).contains(n));
        let kind = if roll.is_some() { 'x' } else { *c };
        match KINDS.iter().find(|k| k.0 == kind) {
            Some((_, first, many)) => {
                turn += 1 + i % 3;
                words.push(format!("{}*{}:{}", first + turn % many, roll.unwrap_or(1), rests + 1));
                i += rests;
            }
            // A bar line or a rest. Anything else is a mistake that the notation reports.
            None => words.push(c.to_string()),
        }
        i += 1;
    }
    words.join(" ")
}

// Kits --------------------------------------------------------------------------------------------------------------
// For `Score::kit`. None has a kick (lane K). All sounds of a kit go through one machine, so that they belong together.
// The loudest is the snare or the clap, closed hats are about 12 dB below it. The lanes H and A have variants that take
// turns. The drum machine plays in the middle: give the kit a `.room(-10.0)`, and where the big clap, the ride, the crash
// or the open hat have to be wide, play them with `Score::play(...).bus(Drums)`.

/// The sounds with their levels in dB, all through the same `machine`. In mono, as the drum machine plays them.
fn kit(parts: Vec<(usize, Sound, f64)>, machine: impl Fn(Sound) -> Sound) -> Vec<(usize, Sound)> {
    let one = |(lane, s, by): (usize, Sound, f64)| {
        let seconds = s.seconds();
        (lane, done(machine(s.mono()), seconds).gain(by))
    };
    parts.into_iter().map(one).collect()
}

/// Four strokes of one hat for lane H, or two of the shaker for lane A.
fn turns(lane: usize, stroke: fn(u64) -> Sound, many: u64, by: f64) -> Vec<(usize, Sound, f64)> {
    (1..=many).map(|n| (lane, stroke(n), by)).collect()
}

/// Clean and warm, for techno that rolls. S tight snare, C big clap, H crisp, O open, R rim, L and T toms, Y ride, A
/// shaker, Z tick. Without K and B.
pub fn techno() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_tight(), -1.0),
        (C, clap_big(), 0.0),
        (O, hat_open(1), -7.5),
        (R, rim(), -4.0),
        (L, tom(41.0), -3.0),
        (T, tom(48.0), -4.0),
        (Y, ride(), -11.0),
        (Z, tick(), -7.0),
    ];
    all.extend(turns(H, hat_crisp, 4, -9.0));
    all.extend(turns(A, shaker, 2, -9.5));
    kit(all, |s| s.drive(Tanh, 2.0))
}

/// Everything pushed into the red, for hard techno. S hard snare, C tight clap, H noisy, O open, R rim, L and T low
/// toms, Y ride, A shaker. Without K, B and Z.
pub fn hard() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_hard(), -3.0),
        (C, clap_tight(), 0.0),
        (O, hat_open(2), -9.0),
        (R, rim(), -4.0),
        (L, tom(38.0), -4.0),
        (T, tom(45.0), -5.0),
        (Y, ride(), -12.0),
    ];
    all.extend(turns(H, hat_noisy, 4, -10.0));
    all.extend(turns(A, shaker, 2, -9.0));
    kit(all, |s| s.drive(Tube, 6.0))
}

/// Twelve bits, for electro. S snare with its gated room, C tight clap, H crisp, O open, R clave, L and T congas, Y
/// crash, B cowbell, A shaker, Z wood block. Without K.
pub fn electro() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_electro(), -1.0),
        (C, clap_tight(), 0.0),
        (O, hat_open(3), -7.0),
        (R, clave(), -9.0),
        (L, conga(51.0), -4.0),
        (T, conga(56.0), -5.0),
        (Y, crash(), -9.0),
        (B, cowbell(), -7.0),
        (Z, wood(79.0), -6.0),
    ];
    all.extend(turns(H, hat_crisp, 4, -10.0));
    all.extend(turns(A, shaker, 2, -9.5));
    kit(all, |s| s.crush(12.0, 32_000.0))
}

/// Dark, short of bits and in a room of concrete. S gated snare, C big clap, H dark, O open, R rim, L and T the lowest
/// toms, Y crash, Z tick. Without K, B and A.
pub fn industrial() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_electro(), -2.0),
        (C, clap_big(), 0.0),
        (O, hat_open(4), -10.0),
        (R, rim(), -4.0),
        (L, tom(34.0), -3.0),
        (T, tom(41.0), -4.0),
        (Y, crash(), -10.0),
        (Z, tick(), -7.0),
    ];
    all.extend(turns(H, hat_dark, 4, -12.0));
    kit(all, |s| s.drive(Tube, 8.0).crush(9.0, 24_000.0).low_pass(9500.0).space(&ROOM, -13.0))
}

/// As if from an old sampler, for what a break does not play itself. S tight snare a little higher, H dark, O open, R
/// rim, L and T congas, Y ride, A shaker, Z wood block. Without K, C and B.
pub fn breaks() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_tight().speed(1.1), -1.0),
        (O, hat_open(5), -9.0),
        (R, rim(), -5.0),
        (L, conga(51.0), -4.0),
        (T, conga(57.0), -5.0),
        (Y, ride(), -10.0),
        (Z, wood(76.0), -7.0),
    ];
    all.extend(turns(H, hat_dark, 4, -10.0));
    all.extend(turns(A, shaker, 2, -9.0));
    kit(all, |s| s.drive(Tanh, 4.0).crush(12.0, 24_000.0).space(&ROOM, -16.0))
}

/// Loud and short, for 160 and more. S hard snare, C tight clap, H noisy, O open, L and T toms, Y crash. Without K, R,
/// B, A and Z.
pub fn hardcore() -> Vec<(usize, Sound)> {
    let mut all = vec![
        (S, snare_hard(), -2.0),
        (C, clap_tight(), 0.0),
        (O, hat_open(6), -9.0),
        (L, tom(43.0), -5.0),
        (T, tom(50.0), -6.0),
        (Y, crash(), -9.0),
    ];
    all.extend(turns(H, hat_noisy, 4, -9.0));
    kit(all, |s| s.drive(Clip, 9.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{db, envelope};

    fn peak(s: &Sound) -> f64 {
        db(s.0.iter().flatten().fold(0.0f32, |a, b| a.max(b.abs())) as f64)
    }

    fn finished(name: &str, make: fn() -> Sound) {
        let s = make();
        assert!(s.0.iter().flatten().all(|x| x.is_finite()), "{name}");
        assert!((peak(&s) + 1.0).abs() < 0.01, "{name}: peak {}", peak(&s));
        for side in 0..2 {
            let offset = s.0.iter().map(|x| x[side] as f64).sum::<f64>() / s.0.len() as f64;
            assert!(db(offset.abs()) < -50.0, "{name}: offset {offset}");
        }
        let ends = [s.0[0], s.0[s.0.len() - 1]];
        assert!(ends.iter().flatten().all(|x| x.abs() < 0.001), "{name}: ends at {ends:?}");
        assert!(s.0 == make().0, "{name} differs from run to run");
    }

    #[test]
    fn sounds_are_finished() {
        std::thread::scope(|t| {
            for (name, make) in LIST {
                t.spawn(|| finished(name, *make));
            }
        });
    }

    fn fits(name: &str, kit: Vec<(usize, Sound)>) {
        let hats: Vec<_> = kit.iter().filter(|(l, _)| *l == H).collect();
        assert!(hats.len() == 4 && hats[0].1.0 != hats[1].1.0, "{name}");
        assert!(kit.iter().all(|(l, s)| *l != K && peak(s) < -0.9), "{name}");
        // Four variants more than lanes is all that the drum machine takes.
        let lanes: std::collections::BTreeSet<_> = kit.iter().map(|k| k.0).collect();
        assert!(kit.len() - lanes.len() <= 4, "{name}");
        let loud = |lane: usize| {
            let s = kit.iter().filter(|(l, _)| *l == lane).flat_map(|(_, s)| envelope(&s.0, false));
            s.fold(-90.0, f32::max)
        };
        assert!(loud(H).max(loud(A)) < loud(S).max(loud(C)) - 8.0, "{name}: hats {}, shaker {}", loud(H), loud(A));
    }

    #[test]
    fn kits_fit_together() {
        type Kit = fn() -> Vec<(usize, Sound)>;
        let all: [(&str, Kit); 6] = [
            ("techno", techno),
            ("hard", hard),
            ("electro", electro),
            ("industrial", industrial),
            ("breaks", breaks),
            ("hardcore", hardcore),
        ];
        std::thread::scope(|t| {
            for (name, kit) in all {
                t.spawn(move || fits(name, kit()));
            }
        });
    }

    #[test]
    fn strokes_take_turns() {
        let text = strokes("xxO. 3..g | X.oo gggg");
        assert_eq!(text.split_whitespace().count(), 13, "{text}");
        let places: Vec<&str> = text.split_whitespace().filter(|w| *w != "|").map(|w| &w[..w.len() - 4]).collect();
        assert!(places.windows(2).all(|w| w[0] != w[1]), "{text}");
        assert!(text.contains("*3:3 ") && text.contains("*1:2 "), "{text}");
    }
}
