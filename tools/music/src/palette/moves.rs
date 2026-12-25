//! Moves: what carries one section into the next. Lengths are beats at a tempo and exact to the frame: a riser of 16
//! beats that begins four bars before the drop ends where the drop begins. They grow in several ways at once, in level,
//! filter, width, dirt, space and rhythm, and give up their lows at the very end, so that the drop has them for itself.
use super::List;
use crate::dsp::{self, Frame, Osc, Rng, SR, Shape, Sound, Squash, Svf, amp, frames, glide, hz, rise};
use crate::sound;
use crate::space::{CAVE, ROOM, Room, fold};
use std::f64::consts::TAU;

/// Seconds of so many beats.
pub fn seconds(beats: f64, bpm: f64) -> f64 {
    beats * 60.0 / bpm
}

/// From `a` to `b` while `x` goes from 0 to 1.
fn mix(a: f64, b: f64, x: f64) -> f64 {
    a + (b - a) * x.clamp(0.0, 1.0)
}

/// Exactly `beats` long, with its peak at -1 dB. The last 4 ms fade, so that nothing clicks.
fn exact(mut s: Sound, beats: f64, bpm: f64) -> Sound {
    s.0.resize(frames(seconds(beats, bpm)), [0.0; 2]);
    s.fade_out(0.004).peak_to(-1.0)
}

/// Level on the way: `by` gives the dB for the place from 0 to 1.
fn ride(s: Sound, by: impl Fn(f64) -> f64) -> Sound {
    let all = s.seconds();
    s.map(|t, x| {
        let g = amp(by(t / all));
        x.map(|v| v * g)
    })
}

/// Overdrive that changes on the way.
fn burn(s: Sound, shape: Shape, by: impl Fn(f64) -> f64) -> Sound {
    ride(s.peak_to(0.0), by).drive(shape, 0.0)
}

/// A filter that moves on the way, 24 dB per octave.
fn shade(s: Sound, high: bool, hz: impl Fn(f64) -> f64) -> Sound {
    let all = s.seconds();
    let pick = if high { 2 } else { 0 };
    let mut f = [[Svf::default(); 2]; 2];
    s.map(|t, x| {
        let at = hz(t / all);
        [0, 1].map(|c| {
            let v = f[c][0].run(x[c], at, 0.541)[pick];
            f[c][1].run(v, at, 1.307)[pick]
        })
    })
}

/// The sound between two frames, and silence outside of it.
fn read(f: &[Frame], at: f64, c: usize) -> f64 {
    let k = at.floor();
    let y = [-1, 0, 1, 2].map(|i| f.get((k as isize + i) as usize).map_or(0.0, |x| x[c] as f64));
    let u = at - k;
    let a = 0.5 * (y[2] - y[0]);
    let b = y[0] - 2.5 * y[1] + 2.0 * y[2] - 0.5 * y[3];
    let d = 0.5 * (y[3] - y[0]) + 1.5 * (y[1] - y[2]);
    ((d * u + b) * u + a) * u + y[1]
}

/// Both sides wander by up to `ms`, as on old tape. It takes the stiffness out of a hall.
fn drift(s: Sound, ms: f64) -> Sound {
    let mut lfo = [Osc::at(0.0), Osc::at(0.4)];
    let one = |i: usize, c: usize, o: &mut Osc| {
        let late = ms * SR / 1000.0 * (1.0 + o.sine(0.43 + 0.2 * c as f64, 0.0));
        read(&s.0, i as f64 - late, c) as f32
    };
    Sound((0..s.0.len()).map(|i| [one(i, 0, &mut lfo[0]), one(i, 1, &mut lfo[1])]).collect())
}

/// How many pulses a riser has per beat: quarters for half of the way, then eighths, and sixteenths in the last fourth.
fn pace(x: f64) -> f64 {
    if x < 0.5 - 1e-9 {
        1.0
    } else if x < 0.75 - 1e-9 {
        2.0
    } else {
        4.0
    }
}

/// Pushes `s` down at every pulse and lets it come back, by so many dB, as a kick would. Behind the overdrive, or nobody
/// would hear it.
fn breathe(s: Sound, beats: f64, pace: impl Fn(f64) -> f64, by: impl Fn(f64) -> f64) -> Sound {
    let all = s.seconds();
    let mut g = 0.0;
    s.map(|t, x| {
        let way = t / all;
        let place = (way * beats * pace(way)).fract();
        g += (amp(-by(way) * (1.0 - rise(place, 0.75))) - g) * 0.005;
        x.map(|v| v * g)
    })
}

// What moves are made of ---------------------------------------------------------------------------------------------

/// Sheet metal that was struck: all the tones of a plate from `hz` up to `top`, the lowest gone after `seconds`. Lids,
/// pans, doors, cymbals.
pub fn sheet(hz: f64, top: f64, seconds: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut out = vec![[0.0f64; 2]; frames(seconds)];
    for (m, n) in (1..60).flat_map(|m| (1..60).map(move |n| (m as f64, n as f64))) {
        let ratio = (m * m + 1.9 * n * n) / 2.9;
        let f = hz * ratio * (1.0 + 0.03 * rng.white());
        let force = (0.9 * m).sin() * (0.7 * n).sin() / ratio.powf(0.22);
        if f > top {
            continue;
        }
        let shrink = 10f64.powf(-3.0 * (1.0 + f / 2600.0) / (seconds * SR));
        let turn = (TAU * f / SR).sin_cos();
        for c in 0..2 {
            let (mut y, mut z) = (TAU * rng.unit()).sin_cos();
            for o in &mut out {
                o[c] += y * force;
                (y, z) = ((y * turn.1 + z * turn.0) * shrink, (z * turn.1 - y * turn.0) * shrink);
            }
        }
    }
    Sound(out.into_iter().map(|x| x.map(|v| v as f32)).collect()).peak_to(0.0)
}

/// Noise on both sides that is gone after `seconds`.
fn burst(seconds: f64, seed: u64) -> Sound {
    let mut rng = [Rng::new(seed), Rng::new(seed + 500)];
    Sound::stereo(seconds, |t| [0, 1].map(|c| rng[c].white() * dsp::fall(t, seconds)))
}

/// Something breaks: single cracks of a few milliseconds that come when they want, `from` of them a second in the beginning
/// and `to` at the end. Gravel, flames, sparks, and the roughness of a blow.
fn crumble(seconds: f64, from: f64, to: f64, seed: u64) -> Sound {
    let mut rng = [Rng::new(seed), Rng::new(seed + 500)];
    let mut force = [0.0; 2];
    Sound::stereo(seconds, |t| {
        [0, 1].map(|c| {
            if rng[c].unit() < glide(t, from, to, seconds) / SR {
                force[c] += rng[c].unit().powi(3);
            }
            force[c] *= 0.994;
            rng[c].white() * force[c]
        })
    })
}

/// Strikes `body` with `by`: what comes out has the tones of the one and the course of the other.
fn strike(by: &Sound, body: &Sound) -> Sound {
    Sound(fold(&by.0, &body.0)).peak_to(0.0)
}

/// A cloud of echoes in which every tone stays and loses its edge: saws turn into strings.
fn cloud(s: &Sound, seconds: f64, seed: u64) -> Sound {
    let mut y = strike(s, &burst(seconds, seed));
    y.0.truncate(s.0.len());
    y
}

/// A steel wall under load: noise that comes in shoves and shakes a sheet of metal for `seconds`.
fn roar(seconds: f64, hz: f64, seed: u64) -> Sound {
    let mut rng = [Rng::new(seed), Rng::new(seed + 500)];
    let mut shove = Svf::default();
    let push = Sound::stereo(seconds + 0.5, |_| {
        let n = [rng[0].white(), rng[1].white()];
        let g = (1.0 + 45.0 * shove.run(n[0], 5.0, 0.7)[0]).clamp(0.15, 3.0);
        n.map(|v| v * g)
    });
    strike(&push, &sheet(hz, 9000.0, 0.7, seed)).cut(0.5, seconds).peak_to(0.0)
}

/// Strings, bees, a mob: saws that start on `from` and end around `to`, each at its own pace, with its own vibrato, up to
/// `apart` semitones off at the end. `bend` above 1 does most of the way late.
fn crowd(from: f64, to: f64, apart: f64, bend: f64, seconds: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut all: Vec<_> = (0..30)
        .map(|_| (rng.white(), rng.white(), 4.6 + 2.0 * rng.unit(), Osc::at(rng.unit()), Osc::at(rng.unit())))
        .collect();
    Sound::stereo(seconds, |t| {
        let x = t / seconds;
        all.iter_mut().fold([0.0; 2], |y, (off, side, rate, shake, saw)| {
            let way = x.powf(bend * (1.0 + 0.45 * *side));
            let n = from + 0.06 * *off + (to - from + apart * *off) * way + 0.3 * x * shake.sine(*rate, 0.0);
            let v = saw.saw(hz(n)) * 0.2;
            [y[0] + v * (1.0 - *side), y[1] + v * (1.0 + *side)]
        })
    })
}

/// Steel that is bent: tones that climb from `from` to `to` Hz, tremble, tear, and come and go as they like.
fn squeal(from: f64, to: f64, seconds: f64, seed: u64) -> Sound {
    let mut rng = Rng::new(seed);
    let mut tones: Vec<_> = (0..9)
        .map(|i| (rng.white(), Osc::at(rng.unit()), Svf::default(), Svf::default(), Rng::new(seed * 100 + i)))
        .collect();
    Sound::stereo(seconds, |t| {
        tones.iter_mut().fold([0.0; 2], |y, (side, tone, shake, stick, rng)| {
            let n = rng.white();
            let f = glide(t, from, to, seconds) * (1.0 + 0.5 * *side) * (1.0 + 4.0 * shake.run(n, 11.0, 0.7)[0]);
            let v = tone.sine(f, 0.25 * n) * (60.0 * stick.run(n, 5.0, 0.7)[0]).max(0.0);
            [y[0] + v * (1.0 - *side), y[1] + v * (1.0 + *side)]
        })
    })
    .peak_to(0.0)
}

/// Three horns of an air-raid siren that howl on `note` at full speed. `speed` gives the speed of a rotor, 0 to 1, for the
/// place on the way and for how sluggish it is.
fn horns(note: f64, seconds: f64, speed: impl Fn(f64, f64) -> f64) -> Sound {
    // How sluggish, cents, side, dB.
    const HORNS: [(f64, f64, f64, f64); 3] = [(0.0, 0.0, -0.2, 0.0), (0.1, -60.0, 0.8, -4.0), (0.22, 40.0, -0.9, -6.0)];
    HORNS.iter().enumerate().fold(Sound::silence(seconds), |s, (i, (late, cents, side, level))| {
        let mut rotor = [Osc::default(); 3];
        let mut rng = Rng::new(60 + i as u64);
        let mut shake = Svf::default();
        let horn = Sound::new(seconds, |t| {
            // A heavy motor never runs quite evenly.
            let v = speed(t / seconds, *late) * (1.0 + 1.2 * shake.run(rng.white(), 3.0, 0.7)[0]);
            let f = hz(note + cents / 100.0) * v;
            let tone = rotor[0].pulse(f, 0.4) + 0.9 * rotor[1].pulse(f * 0.8, 0.4);
            // The horn turns, it looks here and away again, and the faster it is the more the air is torn.
            let turn = 1.0 + mix(0.2, 0.5, v) * rotor[2].sine(2.0 + 17.0 * v * v, 0.0);
            (tone + 0.8 * v * rng.white() * (1.0 + tone)) * v * turn
        });
        let horn = horn.high_pass(140.0).low_pass(1500.0).peak_to(0.0).drive(Shape::Tube, 22.0).low_pass(2000.0);
        s.add(&horn.pan(*side), 0.0, *level)
    })
}

/// Horns where they belong: far away, over the roofs of a dead town.
fn outside(horns: Sound) -> Sound {
    const TOWN: Room =
        Room { gap: 0.05, bloom: 0.12, decay: [4.0, 5.0, 2.4, 0.6], low: 120.0, high: 2600.0, early: (6, 0.2) };
    let all = horns.seconds();
    let wet = drift(horns.clone().only_space(&TOWN), 1.5).peak_to(0.0).drive(Shape::Tanh, 6.0).cut(0.0, all);
    wet.add(&horns.peak_to(0.0), 0.0, -8.0).eq(1300.0, 0.7, -3.0).lows(240.0, 3.0)
}

// Up ----------------------------------------------------------------------------------------------------------------

/// Something bangs on a steel door, faster and faster. A rough motor and a wall of steel come nearer through a tunnel, metal
/// bends, and at the end a mob screams. The way into any drop, in any key.
pub fn riser(beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let steel = roar(all * 1.8, 61.0, 1);
    let mob = cloud(&crowd(45.0, 69.0, 3.5, 2.4, all, 6), 0.4, 5);
    let bent = squeal(170.0, 1000.0, all, 2);
    let mut rng = Rng::new(9);
    let mut motor = [0.0, 0.33].map(Osc::at);
    let mut uneven = Svf::default();
    let mut f = [[Svf::default(); 4]; 2];
    let (mut at, mut i) = (0.0, 0);
    let dry = Sound::stereo(all, |t| {
        let x = t / all;
        let late = ((x - 0.75) * 4.0).max(0.0);
        at += 0.4 * 4.5f64.powf(x.powf(1.7)) * (1.0 + 0.5 * late * late);
        let n = rng.white();
        let turn = 43.0 * 2f64.powf(0.5 * x * x + 0.4 * late * late) * (1.0 + 9.0 * uneven.run(n, 12.0, 0.7)[0]);
        let m = (motor[0].saw(turn) + motor[1].saw(turn * 1.013)) * (0.6 + 0.9 * n);
        i += 1;
        [0, 1].map(|c| {
            let bed = f[c][0].run(m, glide(x, 300.0, 1200.0, 1.0), 1.0)[0];
            let wall = f[c][1].run(read(&steel.0, at, c), glide(x, 1800.0, 4800.0, 1.0), 0.7)[0];
            let bent = f[c][2].run(bent.0[i - 1][c] as f64, 2000.0, 0.7)[0];
            let scream = f[c][3].run(mob.0[i - 1][c] as f64, 2300.0, 0.8)[0];
            0.8 * bed + wall * mix(1.0, 2.2, x) + bent * mix(0.2, 0.8, x) + 1.8 * scream * rise(x - 0.45, 0.55)
        })
    });
    let hot = burn(dry, Shape::Clip, |x| 8.0 + 8.0 * x + 5.0 * x.powi(6)).low_pass(6500.0).eq(3000.0, 0.7, -3.0);
    let mut deep = Osc::default();
    let deep = Sound::new(all, |t| deep.sine(38.0 * 2f64.powf(0.9 * (t / all).powi(2)), 0.0)).drive(Shape::Tube, 9.0);
    // The last beat is held.
    let hot = breathe(hot.width(1.15).peak_to(0.0).add(&deep, 0.0, -5.0), beats, pace, |x| {
        mix(6.0, 15.0, x) * (1.0 - rise((x - 1.0) * beats + 1.0, 0.2))
    });
    let bang = door();
    let mut near = hot.peak_to(-1.0);
    let mut at = 0.0;
    // Any faster than eighths and it would be a machine.
    while at < beats - 1.0 - 1e-6 {
        let x = at / beats;
        let hit = bang.clone().speed(mix(0.7, 1.05, x) * (1.0 + 0.09 * rng.white()));
        let hit = hit.low_pass(glide(x, 1100.0, 9000.0, 1.0) * (0.6 + 0.8 * rng.unit())).pan(0.6 * rng.white());
        near = near.add(&hit, seconds(at, bpm), mix(-9.0, -2.0, x) - 5.0 * rng.unit());
        at += 1.0 / pace(x).min(2.0);
    }
    near.0.truncate(frames(all));
    let far = ride(near.clone(), |x| mix(-3.0, 0.0, x)).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 7.0);
    let s = near.peak_to(0.0).add(&drift(far, 1.5), 0.0, 1.0).cut(0.0, all);
    let s = burn(s, Shape::Tanh, |x| mix(-5.0, 4.0, x) + 3.0 * x.powi(6));
    exact(shade(s, true, |x| glide(x.powi(12), 30.0, 80.0, 1.0)), beats, bpm)
}

/// Qooked's chainsaws, a gang of three in a tunnel: they blip the throttle in turns, then twice and four times as fast, and
/// for the last two beats somebody pulls it all the way. For the drops that hurt.
pub fn rev(beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let s = sound::saw("rev");
    let rate = s.rate as f64;
    // Between these it runs evenly. The seam of the loop is laid over.
    let (from, to, seam) = (0.5 * rate, 1.75 * rate, 0.08 * rate);
    // Where it begins, its size, its side, how fast it gets up, when it is its turn. The big one in the middle has the
    // exhaust.
    const GANG: [(f64, f64, f64, f64, f64); 3] =
        [(0.0, 1.0, -0.8, 0.0012, 0.0), (0.45, 1.06, 0.8, 0.0009, 0.5), (0.2, 0.5, 0.0, 0.0008, 0.0)];
    let mut gang = GANG
        .map(|(at, size, side, power, turn)| (from + at * (to - from), size, side, power, turn, 0.3, Svf::default()));
    let mut rng = Rng::new(61);
    let dry = Sound::stereo(all, |t| {
        let x = t / all;
        let last = (x - 1.0) * beats / 2.0 + 1.0;
        gang.iter_mut().fold([0.0; 2], |y, (at, size, side, power, turn, rpm, uneven)| {
            let throttle = (-2.8 * (x * beats * pace(x) + *turn).fract()).exp();
            let want = if last > 0.0 {
                mix(0.35, 1.25, last)
            } else {
                mix(0.3, 0.75, x.powf(1.5)) * (1.0 + mix(1.0, 0.6, x) * throttle)
            };
            // Metal has weight: it gets up faster than it comes down.
            *rpm += (want - *rpm) * if want > *rpm { *power } else { 0.4 * *power };
            *at += rate / SR * *rpm * *size * (1.0 + 13.0 * uneven.run(rng.white(), 13.0, 0.7)[0]);
            if *at >= to {
                *at -= to - from;
            }
            let m = ((*at - to + seam) / seam).max(0.0);
            let v = read(&s.frames, *at, 0) * (1.0 - m) + read(&s.frames, *at - to + from, 0) * m;
            // The faster it runs, the louder it is.
            let v = v / size.sqrt() * (*rpm / mix(0.5, 0.8, x)).min(1.6);
            [y[0] + v * (1.0 - side.max(0.0)), y[1] + v * (1.0 + side.min(0.0))]
        })
    });
    let steel = strike(&dry, &sheet(120.0, 3000.0, 0.35, 62));
    let dry = dry.peak_to(0.0).drive(Shape::Clip, 7.0).add(&ride(steel, |x| mix(-14.0, 0.0, x)), 0.0, -4.0);
    let dry = shade(dry, false, |x| glide(x, 900.0, 4200.0, 1.0));
    let hot = burn(dry, Shape::Tube, |x| 5.0 + 6.0 * x + 3.0 * x.powi(6)).low_pass(5000.0);
    let hot = hot.eq(2500.0, 0.6, -5.0).eq(240.0, 0.7, 4.0).peak_to(0.0).space(&ROOM, -6.0).cut(0.0, all);
    let far = ride(hot.clone(), |x| mix(-3.0, 0.0, x)).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 5.0);
    let s = hot.peak_to(0.0).add(&drift(far, 1.5), 0.0, 0.0).cut(0.0, all);
    let s = burn(s, Shape::Tanh, |x| mix(0.0, 5.0, x) + 2.0 * x.powi(6));
    exact(shade(s, true, |x| glide(x.powi(12), 32.0, 80.0, 1.0)), beats, bpm)
}

/// A mob that climbs an octave from `note`, each at its own pace, over a low growl. Its mouths open from "oo" to "ah", it
/// gets hotter, wider and further apart, gasps for air, and in the last bar it tears and goes too far. Good notes are 36 to
/// 48, the root of the key.
pub fn climb(note: f64, beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let raw = crowd(note, note + 13.0, 2.2, 2.2, all, 7);
    let mob = cloud(&raw, 0.35, 8);
    let raw = raw.peak_to(-14.0);
    let mut low = [Osc::at(0.1), Osc::at(0.6)];
    let mut noise = [4, 5].map(Rng::new);
    let mut f = [[Svf::default(); 8]; 2];
    let mut i = 0;
    let dry = Sound::stereo(all, |t| {
        let x = t / all;
        let under = note - 12.0 + 12.0 * x.powf(2.4);
        let growl = low[0].saw(hz(under - 0.06)) + low[1].saw(hz(under + 0.07 + 0.3 * x * x));
        let open = glide(x, 300.0, 3000.0, 1.0);
        i += 1;
        [0, 1].map(|c| {
            let v = 2.0 * (mob.0[i - 1][c] + raw.0[i - 1][c]) as f64 * (1.0 + 0.5 * x * noise[c].white());
            let oo = f[c][0].run(v, glide(x, 300.0, 760.0, 1.0), 5.0)[1];
            let ah = f[c][1].run(v, glide(x, 640.0, 1250.0, 1.0), 6.0)[1];
            let teeth = f[c][2].run(v, glide(x, 2200.0, 2900.0, 1.0), 5.0)[1];
            let v = f[c][3].run(0.35 * v + 1.9 * oo + 1.5 * ah + 0.9 * x * teeth, open, 0.8)[0];
            f[c][4].run(v, open * 1.5, 0.7)[0] + 0.4 * f[c][5].run(growl, 0.4 * open, 1.0)[0]
        })
    });
    let hot = burn(dry, Shape::Tube, |x| 8.0 + 6.0 * x + 8.0 * x.powi(5)).low_pass(6000.0).peak_to(0.0);
    // They need air, and the more the higher they get.
    let mut i = 0;
    let hot = hot.map(|t, x| {
        let way = (t / all).powi(2);
        i += 1;
        [0, 1].map(|c| {
            let n = noise[c].white() * (0.3 + (mob.0[i - 1][c] as f64).abs() * 2.0) * way;
            x[c] + 0.7 * f[c][6].run(n, 1300.0, 2.0)[1] + 0.3 * f[c][7].run(n, 3600.0, 0.7)[2]
        })
    });
    let hot = breathe(hot.width(1.2), beats, pace, |x| mix(3.0, 8.0, x) * (1.0 - rise((x - 1.0) * beats + 1.0, 0.2)));
    let far = ride(hot.clone(), |x| mix(-7.0, 0.0, x)).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 5.0);
    let s = hot.peak_to(0.0).add(&drift(far, 1.5), 0.0, 0.0).cut(0.0, all);
    let s = burn(s, Shape::Tanh, |x| mix(-5.0, 3.0, x) + 3.0 * x.powi(6));
    exact(shade(s, true, |x| glide(x.powi(12), 32.0, 80.0, 1.0)), beats, bpm)
}

/// An air-raid siren far away that howls itself up to `note`, and two more behind it that wake up later. Good notes are
/// 53 to 60.
pub fn siren(note: f64, beats: f64, bpm: f64) -> Sound {
    let up = |x: f64| (1.0 - (-2.6 * x).exp()) / (1.0 - (-2.6f64).exp());
    let s = outside(horns(note, seconds(beats, bpm), |x, late| up(((x - late) / (1.0 - late)).max(0.0))));
    exact(ride(s, |x| mix(-10.0, -2.0, x) + 2.0 * x.powi(6)), beats, bpm)
}

/// `sound` on eighths, then sixteenths with their accents in threes, and then the sticks bounce, as a drummer lets them, until
/// it is a roar. A big drum an octave below gives the accents their weight, and the weak strokes are brushed. It gets
/// higher, brighter, wider, dirtier and further into the hall. For snares, claps, toms: anything short and without a ring.
pub fn snare_roll(sound: Sound, beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let sound = sound.peak_to(0.0);
    let drum = sound.clone().speed(0.5).low_pass(420.0).peak_to(0.0);
    let mut rng = Rng::new(9);
    let mut out = Sound::silence(all);
    let (mut at, mut n) = (0.0, 0u32);
    while at < beats - 1e-6 {
        let x: f64 = at / beats;
        let (step, every, sticks) = if x < 0.5 {
            (0.5, 2, 1)
        } else if x < 0.875 {
            (0.25, 3, 1)
        } else {
            (0.125, 4, 3)
        };
        let strong = n % every == 0;
        let tune = 2f64.powf((mix(-3.0, 3.0, x) + 0.5 * rng.white()) / 12.0);
        let hit = sound.clone().speed(tune);
        let hit = if strong { hit } else { strike(&hit, &burst(0.05, 900 + n as u64)) };
        let hit = hit
            .cut(0.0, mix(0.5, 0.2, x))
            .eq(500.0 * 5f64.powf(rng.unit()), 1.2, 6.0 * rng.white())
            .low_pass(glide(x, 2600.0, 11_000.0, 1.0) * if strong { 1.0 } else { 0.5 })
            .high_pass(glide(x, 60.0, 180.0, 1.0))
            .fade_out(mix(0.25, 0.1, x))
            .pan(if n % 2 == 0 { -0.6 } else { 0.6 } * x);
        for b in 0..sticks {
            let late = seconds(step, bpm) / 3.0 * b as f64 * (0.75 + 0.5 * rng.unit());
            let force = if strong { 0.0 } else { mix(-7.0, -4.0, x) } - 2.0 * rng.unit() - 3.5 * b as f64;
            out = out.add(&hit, seconds(at, bpm) + late, force);
        }
        if strong {
            out = out.add(&drum.clone().speed(tune), seconds(at, bpm), -2.0);
        }
        (at, n) = (at + step, n + 1);
    }
    let bus = out.cut(0.0, all).space(&ROOM, -1.0).cut(0.0, all);
    let bus = burn(bus, Shape::Clip, |x| mix(4.0, 12.0, x)).peak_to(0.0);
    let hall = ride(bus.clone(), |x| mix(-4.0, 0.0, x)).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 6.0);
    let s = bus.add(&drift(hall, 1.5), 0.0, 0.0).cut(0.0, all);
    exact(burn(s, Shape::Tanh, |x| mix(-10.0, 5.0, x)), beats, bpm)
}

/// Any sound backwards out of a hall, so that its strike comes exactly on the beat: a crash, a door, a voice. It opens and
/// comes at you.
pub fn swell(sound: Sound, beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let hall = Room {
        gap: 0.0,
        bloom: 0.01,
        decay: [all * 1.1, all * 1.3, all, all * 0.6],
        low: 70.0,
        high: 9000.0,
        early: (0, 0.0),
    };
    let sound = sound.peak_to(0.0);
    // What is soft at its front would be a gap before the beat.
    let first = sound.0.iter().position(|x| x[0].abs().max(x[1].abs()) > 0.5).unwrap_or(0);
    let sound = Sound(sound.0[first..].to_vec());
    let wet = drift(sound.clone().only_space(&hall), 0.8).peak_to(0.0).drive(Shape::Tanh, 9.0).width(1.3);
    let mut out = wet.gain(-5.0).add(&sound, 0.0, 0.0);
    out.0.resize(frames(all), [0.0; 2]);
    let out = shade(out.reverse(), false, |x| glide(x, 500.0, 18_000.0, 0.95));
    let out = ride(out.peak_to(0.0), |x| -9.0 * (1.0 - x.powi(5))).drive(Shape::Tanh, 4.0);
    exact(out.map(|t, x| x.map(|v| v * rise(t, all * 0.4))).high_pass(45.0), beats, bpm)
}

// The hit -----------------------------------------------------------------------------------------------------------

/// The first beat of a drop: a crack, steel, fire and a slam in one piece, a drop into the sub at `note`, and thunder that
/// rolls away between dark walls. `size` 1 is a hit between two phrases, 2 the beginning of a section, 3 what the song
/// waits for. It has its own kick: leave out the kick of the song on that beat, or the two fight each other.
pub fn blast(note: f64, size: u32) -> Sound {
    let big = size.clamp(1, 3) as usize - 1;
    let all = [1.8, 4.5, 9.0][big];
    let hall = Room {
        gap: 0.03,
        bloom: 0.06,
        decay: [all, all * 0.8, all * 0.3, all * 0.1],
        low: 45.0,
        high: 4000.0,
        early: (11, 0.13),
    };
    let mut o = [Osc::default(); 2];
    let slam = Sound::new(0.5, |t| {
        let f = 52.0 + 140.0 * (-t / 0.05).exp() + 3200.0 * (-t / 0.004).exp();
        o[0].sine(f, 0.0) * dsp::fall(t, 0.45)
    });
    let slam = slam.drive(Shape::Clip, 14.0);
    let deep = [0.8, 1.9, 4.5][big];
    let sub = Sound::new(deep, |t| {
        let f = hz(note) * (1.0 + 0.9 * (-t / 0.16).exp()) * 2f64.powf(-0.3 * t / deep);
        o[1].sine(f, 0.0) * dsp::fall(t, deep * 1.2) * rise(t, 0.02) * rise(deep - t, 0.2)
    });
    let sub = sub.drive(Shape::Tube, 13.0).low_pass(320.0).peak_to(0.0);
    // Fire is a thousand cracks a second, and then a hundred, and then a few, under a filter that shuts.
    let len = [0.5, 1.1, 2.0][big];
    let fire = crumble(len, 1800.0, 40.0, 34).add(&burst(0.2, 36), 0.0, -8.0);
    let fire = shade(fire, false, |x| 160.0 + 7000.0 * (-x * len / (0.08 + 0.04 * big as f64)).exp());
    let fire = ride(burn(fire, Shape::Clip, |x| mix(20.0, 34.0, x)), |x| -20.0 * x);
    let steel = strike(&crumble(0.07, 6000.0, 100.0, 38), &sheet(130.0, 8000.0, 0.3 + 0.15 * big as f64, 39));
    let steel = steel.drive(Shape::Clip, 6.0);
    let crack = burst(0.05, 31).high_pass(900.0).add(&burst(0.003, 32), 0.0, 6.0).width(0.4);
    let crack = crack.peak_to(0.0).drive(Shape::Clip, 12.0);
    // All of it goes through one stage, and that makes one blow of it.
    let hit = slam.add(&crack, 0.0, 1.0).add(&steel, 0.0, 3.0).add(&fire, 0.0, 0.0).peak_to(0.0);
    let hit = hit.drive(Shape::Clip, 12.0).low_pass(12_000.0).eq(700.0, 0.6, 2.0);
    // It comes back from one wall after the other, each time later, deeper and darker.
    let mut rng = Rng::new(37);
    let rolls = (0..[2, 5, 8][big]).fold(hit.clone().width(1.4), |s, i| {
        let back = hit.clone().speed(0.93f64.powi(i + 1)).low_pass(2600.0 * 0.72f64.powi(i)).pan(0.9 * rng.white());
        s.add(&back, 0.12 * 1.5f64.powi(i) * (0.85 + 0.3 * rng.unit()), -2.0 - 1.4 * i as f64)
    });
    let far = drift(rolls.only_space(&hall), 1.0);
    let far = shade(far, false, |x| glide(x, 3000.0, 120.0, 0.7)).peak_to(0.0).drive(Shape::Tanh, 8.0);
    let q = Squash { threshold: -11.0, ratio: 2.5, attack: 0.03, release: 0.25 };
    let near = hit.space(&ROOM, -8.0).width(1.6).peak_to(0.0).add(&crack, 0.0, -3.0);
    let s = near.peak_to(0.0).add(&far, 0.0, [-9.0, -7.0, -5.0][big]).high_pass(60.0).add(&sub, 0.006, -2.0);
    let mut s = s.peak_to(0.0).squash(q).peak_to(0.0).drive(Shape::Tanh, 3.0);
    s.0.resize(frames(all), [0.0; 2]);
    s.fade_out(all * 0.3).peak_to(-1.0)
}

/// A horn as big as a house, blown at the other end of the hall: a mob that scoops up to `note`, its octaves and its fifth,
/// torn open by a filter, over the sub. For the first beat of a break or of the last drop, and as the answer to a phrase.
/// Good notes are 26 to 34.
pub fn horn(note: f64, beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let raw = [0.0, 12.0, 12.0, 19.0, 24.0].iter().enumerate().fold(Sound::silence(all), |s, (i, by)| {
        s.add(&crowd(note + by - 2.5, note + by, 0.5, 0.12, all, 110 + i as u64), 0.0, -1.5 * i as f64)
    });
    let mob = cloud(&raw, 0.2, 115).add(&raw.peak_to(0.0), 0.0, -7.0);
    let mut breath = [117, 118].map(Rng::new);
    let steel = roar(all, 61.0, 116);
    let mut f = [[Svf::default(); 4]; 2];
    let mut i = 0;
    let dry = mob.map(|t, y| {
        // Lips, and then breath that runs out.
        let open = 130.0 + 3400.0 * rise(t, 0.12) * (-t / (0.28 * all)).exp();
        i += 1;
        [0, 1].map(|c| {
            let v = y[c] * (1.0 + 0.7 * breath[c].white()) + 0.35 * steel.0[i - 1][c] as f64;
            let v = 0.7 * v + 1.0 * f[c][0].run(v, 420.0, 2.0)[1] + 0.8 * f[c][1].run(v, 1050.0, 2.5)[1];
            let v = f[c][2].run(v, open, 1.2)[0];
            f[c][3].run(v, open * 1.4, 0.7)[0]
        })
    });
    let hot = burn(dry, Shape::Clip, |x| mix(20.0, 12.0, x)).low_pass(4200.0).high_pass(70.0).peak_to(0.0);
    let mut o = Osc::default();
    let sub = Sound::new(all, |t| o.sine(hz(note), 0.0) * dsp::fall(t, all * 1.6) * rise(t, 0.05));
    let hot = hot.add(&sub.drive(Shape::Tube, 6.0).low_pass(200.0).peak_to(0.0), 0.0, -4.0);
    let hot = ride(hot.fade_in(0.006), |x| -14.0 * x.powf(1.3));
    let far = hot.clone().high_pass(100.0).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 7.0);
    let s = hot.peak_to(0.0).add(&drift(far, 1.5), 0.0, 1.0).cut(0.0, all).high_pass(28.0);
    exact(s.peak_to(0.0).drive(Shape::Tanh, 3.0).fade_out(all * 0.35), beats, bpm)
}

// Down --------------------------------------------------------------------------------------------------------------

/// The way down after a drop: somebody pulled the plug of the sirens. They howl down into the cellar, one after the other,
/// and make way for the kick. It keeps off the first beat, which belongs to the drop. In any key.
pub fn fall(beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let s = outside(horns(62.0, all, |x, late| 2f64.powf(-3.0 * x.powf(1.2) * (1.0 - late))).fade_in(0.2));
    let s = breathe(s.peak_to(0.0).drive(Shape::Tube, 8.0), beats, |_| 1.0, |_| 9.0);
    exact(ride(s, |x| -8.0 * x * x).fade_out(all * 0.3), beats, bpm)
}

/// A whole chord that loses its footing: it is torn open on the first beat, holds for a moment, and then every voice of
/// `notes` slides two octaves down at its own pace, while the filter shuts and the hall swallows it.
pub fn sweep_down(notes: &[f64], beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let root = notes.iter().copied().fold(f64::MAX, f64::min);
    let raw = notes
        .iter()
        .enumerate()
        .fold(Sound::silence(all), |s, (i, n)| s.add(&crowd(*n, n - 24.0, 5.0, 2.6, all, 70 + i as u64), 0.0, 0.0));
    let mob = cloud(&raw, 0.4, 74);
    let raw = raw.peak_to(-3.0);
    let steel = roar(all, 61.0, 75);
    let mut f = [[Svf::default(); 4]; 2];
    let mut i = 0;
    let dry = mob.map(|t, y| {
        let x = t / all;
        let shut = glide(x.powf(0.7), 1700.0, 170.0, 1.0) + 3800.0 * (-t / 0.09).exp();
        i += 1;
        [0, 1].map(|c| {
            let v = y[c] + raw.0[i - 1][c] as f64 * (0.05 + 0.7 * (-t / 0.2).exp()) + 0.5 * steel.0[i - 1][c] as f64;
            let v = 0.6 * v + 1.3 * f[c][0].run(v, 500.0, 3.0)[1] + 0.9 * f[c][1].run(v, 1150.0, 3.5)[1];
            let v = f[c][2].run(v, shut, 1.3)[0];
            f[c][3].run(v, shut * 1.4, 0.7)[0]
        })
    });
    let hot = burn(dry, Shape::Clip, |x| mix(14.0, 22.0, x)).low_pass(4500.0).high_pass(75.0).peak_to(0.0);
    let mut low = [Osc::default(), Osc::at(0.5)];
    let sub = Sound::new(all, |t| {
        let under = hz(root - 12.0 - 10.0 * (t / all).powi(2));
        low[0].sine(under, 0.0) + 0.3 * low[1].saw(under * 1.006)
    });
    let hot = hot.add(&sub.low_pass(180.0).peak_to(0.0), 0.0, -5.0);
    let hot = breathe(hot, beats, |_| 1.0, |x| 9.0 * rise(x * beats, 0.3));
    let far = hot.clone().high_pass(110.0).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 6.0);
    let hit = strike(&burst(0.02, 16), &sheet(150.0, 7000.0, 0.8, 17)).drive(Shape::Clip, 8.0);
    let s = hot.peak_to(0.0).add(&drift(far, 2.0), 0.0, 3.0).add(&hit, 0.0, -5.0).cut(0.0, all).high_pass(30.0);
    exact(ride(s, |x| -9.0 * x.powf(1.5)).fade_out(all * 0.15), beats, bpm)
}

/// A tape that stops, hall and all: `sound` runs for a quarter of the way, then gets slower, deeper and duller, and stands
/// still `beats` later. It uses up about 0.7 times as much of the sound as that. Best with a whole bar of the song.
pub fn stop(sound: Sound, beats: f64, bpm: f64) -> Sound {
    let all = seconds(beats, bpm);
    let mut rng = [Rng::new(17), Rng::new(18)];
    let hiss = Sound::stereo(sound.seconds() + 1.0, |_| [rng[0].white(), rng[1].white()]).high_pass(2500.0);
    let tape = sound.peak_to(0.0).space(&CAVE, -8.0).peak_to(0.0).drive(Shape::Tanh, 6.0).add(&hiss, 0.0, -38.0);
    let mut wow = Osc::default();
    let mut at = 0.0f64;
    let mut low = [[Svf::default(); 2]; 2];
    let out = Sound::stereo(all, |t| {
        let x = t / all;
        let speed = (1.0 - ((x - 0.25) / 0.66).max(0.0).powf(0.85)).max(0.0);
        at += speed * (1.0 + 0.04 * x * wow.sine(6.0, 0.0));
        // The slower the tape, the duller the head hears it.
        let dull = 50.0 + 13_000.0 * speed.powi(3);
        [0, 1].map(|c| {
            let v = low[c][0].run(read(&tape.0, at, c), dull, 0.7)[0];
            low[c][1].run(v, dull * 1.3, 0.7)[0] * rise(speed, 0.2)
        })
    });
    // The brake.
    let mut o = Osc::default();
    let clunk = Sound::new(0.14, |t| o.sine(58.0 + 90.0 * (-t / 0.01).exp(), 0.0) * dsp::fall(t, 0.12));
    let clunk = clunk.add(&burst(0.03, 19).band_pass(900.0, 1.0), 0.0, -4.0).space(&ROOM, -4.0);
    exact(out.peak_to(0.0).drive(Shape::Tanh, 3.0).add(&clunk, all * 0.9, -13.0), beats, bpm)
}

// Rhythm and accents ------------------------------------------------------------------------------------------------

/// A gate in a rhythm: one character per sixteenth, `x` open, `o` half, `-` stays as it was, everything else shut. Every
/// step opens a filter, and further each time until the end. Its echoes run on through the gaps in dotted eighths, from one
/// side to the other. For pads, choirs, chords, whole loops.
pub fn chop(sound: Sound, steps: &str, bpm: f64) -> Sound {
    let steps: Vec<char> = steps.chars().filter(|c| !" |".contains(*c)).collect();
    let step = seconds(0.25, bpm);
    let all = step * steps.len() as f64;
    let (mut from, mut level, mut open) = (0.0, 0.0, 0.0f64);
    let mut now = usize::MAX;
    let mut low = [[Svf::default(); 2]; 2];
    let mut s = sound.space(&CAVE, -4.0).peak_to(0.0).drive(Shape::Tube, 7.0);
    s.0.resize(frames(all), [0.0; 2]);
    let dry = s.map(|t, x| {
        let k = ((t / step + 1e-9) as usize).min(steps.len() - 1);
        if k != now {
            now = k;
            if steps[k] != '-' {
                (from, level) = (
                    t,
                    if steps[k] == 'x' {
                        1.0
                    } else if steps[k] == 'o' {
                        0.4
                    } else {
                        0.0
                    },
                );
            }
        }
        // It bites when it opens, and closes shortly before the next step.
        let last = steps.get(k + 1) != Some(&'-') && (k + 1) as f64 * step - t < 0.02;
        let bite = (-(t - from) / 0.09).exp();
        let want = if last { 0.0 } else { level * (0.45 + 0.55 * bite) };
        open += (want - open) * if want > open { 0.006 } else { 0.0025 };
        let at = glide(t / all, 420.0, 2600.0, 1.0) * (0.4 + level * (0.2 + 1.2 * bite));
        [0, 1].map(|c| {
            let v = low[c][0].run(x[c], at, 1.4)[0];
            low[c][1].run(v, at * 1.3, 0.7)[0] * open
        })
    });
    let dry = ride(dry.peak_to(0.0).drive(Shape::Tanh, 5.0).low_pass(5000.0), |x| mix(-7.0, 0.0, x)).peak_to(0.0);
    let echo = Sound::silence(0.01)
        .add(&dry.clone().pan(-0.9), step * 3.0, -2.0)
        .add(&dry.clone().pan(0.9), step * 6.0, -5.0)
        .add(&dry.clone().pan(-0.8), step * 9.0, -9.0);
    let far = dry.clone().add(&echo, 0.0, 0.0).only_space(&CAVE).peak_to(0.0).drive(Shape::Tanh, 5.0);
    let s = dry.add(&echo.low_pass(2200.0).high_pass(180.0), 0.0, 0.0).add(&drift(far, 2.0), 0.0, -5.0);
    exact(s, steps.len() as f64 / 4.0, bpm)
}

// What the moves are listened to with -------------------------------------------------------------------------------

/// A hard, dark snare: a skin, wires that rattle, sheet metal, and a room that is shut behind it. Made for rolls.
pub fn snare() -> Sound {
    let mut o = [Osc::default(); 2];
    let skin = Sound::new(0.3, |t| {
        let f = 1.0 + 1.3 * (-t / 0.013).exp();
        o[0].sine(186.0 * f, 0.0) * dsp::fall(t, 0.17) + 0.4 * o[1].sine(283.0 * f, 0.0) * dsp::fall(t, 0.12)
    });
    let wires = crumble(0.3, 9000.0, 500.0, 41).high_pass(450.0).peak_to(0.0).drive(Shape::Clip, 14.0);
    let wires = wires.map(|t, x| x.map(|v| v * dsp::fall(t, 0.3)));
    let metal = strike(&burst(0.015, 44), &sheet(260.0, 7000.0, 0.2, 43));
    let s = skin.drive(Shape::Tube, 8.0).add(&wires, 0.0, -1.0).add(&metal, 0.0, -2.0).add(&burst(0.004, 42), 0.0, 0.0);
    let s = s.peak_to(0.0).drive(Shape::Clip, 10.0).low_pass(8000.0).eq(900.0, 0.7, 3.0).space(&ROOM, -3.0);
    s.peak_to(0.0).drive(Shape::Clip, 6.0).high_pass(110.0).cut(0.0, 0.36).fade_out(0.16).peak_to(-1.0)
}

/// A crash of bent bronze, for swells: a hundred tones that fight each other, and a stick that starts it.
pub fn crash() -> Sound {
    let stick = burst(0.012, 53);
    let ring = strike(&stick, &sheet(71.0, 11_000.0, 2.6, 56)).drive(Shape::Clip, 20.0).high_pass(200.0);
    let wash = strike(&crumble(1.6, 3000.0, 100.0, 51), &sheet(52.0, 12_000.0, 0.3, 52)).high_pass(300.0);
    let s = ring.peak_to(0.0).add(&wash, 0.0, -7.0).add(&stick, 0.0, -2.0).peak_to(0.0).drive(Shape::Clip, 6.0);
    s.low_pass(10_500.0).eq(1100.0, 0.6, 5.0).cut(0.0, 2.4).fade_out(1.2).peak_to(-1.0)
}

/// A steel door, for swells and to bang on: a blow in the cellar, and a frame in which it rattles until it is shut.
pub fn door() -> Sound {
    let mut o = Osc::default();
    let thump = Sound::new(0.6, |t| o.sine(54.0 + 110.0 * (-t / 0.04).exp(), 0.0) * dsp::fall(t, 0.6));
    let steel = strike(&crumble(0.12, 3000.0, 60.0, 58), &sheet(58.0, 9000.0, 1.1, 54));
    let latch = strike(&burst(0.004, 55), &sheet(520.0, 9000.0, 0.3, 57)).drive(Shape::Clip, 10.0);
    let s = [(0.0, 0.0), (0.09, -5.0), (0.17, -3.0), (0.23, -7.0), (0.275, -8.0), (0.31, -11.0)]
        .iter()
        .fold(steel.add(&thump.drive(Shape::Tube, 12.0), 0.0, 2.0), |s, (at, by)| s.add(&latch, *at, by - 2.0));
    let s = s.peak_to(0.0).drive(Shape::Clip, 14.0).low_pass(10_000.0).eq(420.0, 0.8, -2.0);
    s.space(&ROOM, -5.0).cut(0.0, 1.6).fade_out(0.9).peak_to(-1.0)
}

/// A dark chord of steel and voices on `notes`, for the gate and the tape, with its hall printed.
pub fn wall(notes: &[f64], seconds: f64) -> Sound {
    let root = notes.iter().copied().fold(f64::MAX, f64::min) - 12.0;
    let mob =
        notes.iter().chain([&root]).enumerate().fold(Sound::silence(seconds), |s, (i, n)| {
            s.add(&crowd(*n, *n, 0.4, 0.01, seconds, 80 + i as u64), 0.0, 0.0)
        });
    let s = cloud(&mob, 0.9, 88).add(&mob.peak_to(0.0), 0.0, -13.0).add(&roar(seconds, 61.0, 90), 0.0, -9.0);
    let s = s.low_pass(2200.0).eq(430.0, 1.2, 4.0).eq(1000.0, 1.5, 4.0).peak_to(0.0);
    let s = s.drive(Shape::Tube, 11.0).low_pass(3200.0).space(&CAVE, 0.0);
    drift(s, 3.0).cut(0.0, seconds).peak_to(0.0).drive(Shape::Tanh, 5.0).peak_to(-1.0)
}

const CHORD: [f64; 4] = [41.0, 48.0, 53.0, 56.0];

pub const LIST: List = &[
    ("riser", || riser(16.0, 138.0)),
    ("riser_short", || riser(4.0, 138.0)),
    ("rev", || rev(16.0, 138.0)),
    ("climb", || climb(41.0, 16.0, 138.0)),
    ("siren", || siren(56.0, 16.0, 138.0)),
    ("roll", || snare_roll(snare(), 8.0, 138.0)),
    ("swell_crash", || swell(crash(), 4.0, 138.0)),
    ("swell_door", || swell(door(), 4.0, 138.0)),
    ("swell_voice", || swell(Sound(sound::robot("lets_cook", &[29, 41, 48, 53]).frames), 4.0, 138.0)),
    ("blast_1", || blast(29.0, 1)),
    ("blast_2", || blast(29.0, 2)),
    ("blast_3", || blast(29.0, 3)),
    ("horn", || horn(29.0, 8.0, 138.0)),
    ("fall", || fall(8.0, 138.0)),
    ("sweep_down", || sweep_down(&CHORD, 8.0, 138.0)),
    ("stop", || stop(chop(wall(&CHORD, 2.5), "xxx.xx.xxxx.xx.x xx", 138.0), 4.0, 138.0)),
    ("chop", || chop(wall(&CHORD, 4.0), "x.xo.x-. x.o.xx.x x.xo.x-. x.x.xxxx", 138.0)),
    ("snare", snare),
    ("crash", crash),
    ("door", door),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_end_on_the_beat() {
        for beats in [4.0, 7.0] {
            for s in [riser(beats, 137.0), fall(beats, 137.0), snare_roll(snare(), beats, 137.0)] {
                assert_eq!(s.0.len(), frames(beats * 60.0 / 137.0));
                assert!(s.0.last().is_some_and(|x| x[0].abs() < 0.001) && (dsp::db(s.peak()) + 1.0).abs() < 0.01);
            }
        }
    }
}
