//! Sounds of our own: the chainsaw of the game, and a voice behind a vocoder.
use crate::dsp::{Biquad, Frame, Osc, RATE, Rng, SR, Shape, Sound, amp, chain, db, hz, rise};
use crate::space::{fft, turns};
use pf_model::SampleData;
use std::f64::consts::{PI, TAU};

pub const SAW: &str = "Qooked's chainsaw, tools/assets/make_saw_sounds.py (GPL-2.0-or-later)";
pub const VOICE: &str =
    "Words spoken by eSpeak NG (samples/make.sh), through the vocoder of tools/music (GPL-2.0-or-later)";

macro_rules! files {
    ($dir:literal: $($name:literal)*) => {
        &[$(($name, include_bytes!(concat!($dir, $name, ".wav")) as &[u8])),*]
    };
}
/// The chainsaw as an instrument: 44.1 kHz, mono, made by code. The game's own chainsaw has been a real one since, whose motor
/// hunts too much for a tune.
const SAWS: &[(&str, &[u8])] = files!("../samples/saw/":
    "back" "down" "flesh" "idle" "load" "metal" "pickup" "rev" "start" "stone" "wet" "wood");
/// Spoken words, see `samples/make.sh`.
const WORDS: &[(&str, &[u8])] = include!("../samples/words.in");

/// Real drums and cymbals, 48 kHz, public domain. Where each comes from: `samples/cc0/SOURCES.tsv`.
const TAKES: &[(&str, &[u8])] = files!("../samples/cc0/":
    "kick_a" "kick_b" "snare_a" "snare_b" "snare_c" "ghost_a" "ghost_b" "ghost_c" "hat_a" "hat_b" "hat_c" "hat_d"
    "open_a" "open_b" "crash_a" "crash_b" "china" "stack" "ride" "tom" "clap_a" "clap_b" "clap_c" "clash"
    "anvil" "brake");

/// Pans, steel, blades, doors, clocks, fire and water, 48 kHz, public domain: `samples/kitchen/SOURCES.tsv`.
const KITCHEN: &[(&str, &[u8])] = files!("../samples/kitchen/":
    "lid" "lid_b" "pan" "pot" "dull_a" "dull_b" "steel_soft" "steel_mid" "steel_hard" "press" "stomp" "chain" "links"
    "ratchet" "knife" "whet" "chop_a" "chop_b" "fork_a" "fork_b" "cutlery" "door" "tick" "bell" "alarm" "strike" "spark"
    "burner" "sear" "sizzle" "boil" "steam" "whistle");

/// A recording of the drums or of the kitchen, its peak at -1 dB, in mono or in stereo as it was made.
pub fn take(name: &str) -> Sound {
    let all = [TAKES, KITCHEN].concat();
    let both = all.iter().any(|f| f.0 == name && f.1[22] == 2);
    let (x, _) = read(name, &all);
    Sound(if both { x.as_chunks::<2>().0.to_vec() } else { x.into_iter().map(|v| [v, v]).collect() })
}

/// The samples of a 16-bit WAV from -1 to 1, and its rate.
fn read(name: &str, table: &[(&str, &[u8])]) -> (Vec<f32>, u32) {
    let Some((_, b)) = table.iter().find(|f| f.0 == name) else {
        let all: Vec<&str> = table.iter().map(|f| f.0).collect();
        panic!("no sound `{name}`, only {}", all.join(", "));
    };
    let rate = u32::from_le_bytes([b[24], b[25], b[26], b[27]]);
    let at = b.windows(4).position(|w| w == b"data").map_or(44, |i| i + 8);
    let pcm = &b[at..];
    (pcm.as_chunks::<2>().0.iter().map(|c| i16::from_le_bytes(*c) as f32 / 32768.0).collect(), rate)
}

/// A sound of the chainsaw: back, down, flesh, idle, load, metal, pickup, rev, start, stone, wet, wood.
pub fn saw(name: &str) -> SampleData {
    let (x, rate) = read(name, SAWS);
    SampleData { rate, frames: x.into_iter().map(|v| [v, v]).collect() }
}

/// The spoken words as they are.
pub fn word(name: &str) -> SampleData {
    let (x, rate) = read(name, WORDS);
    SampleData { rate, frames: x.into_iter().map(|v| [v, v]).collect() }
}

/// Everything there is, for listening.
pub fn all() -> impl Iterator<Item = (String, SampleData)> {
    let saws = SAWS.iter().map(|(n, _)| (format!("saw_{n}"), saw(n)));
    let words = WORDS.iter().map(|(n, _)| (format!("robot_{n}"), robot(n, &[40, 47, 52, 55, 59])));
    saws.chain(words)
}

// The vocoder ------------------------------------------------------------------------------------------------------

/// The vocoder looks at the voice once in this many frames, a thousand times a second.
const LOOK: usize = 48;
/// It sees vowels through a window of 21 ms, in steps of 23 Hz up to 12 kHz: fine enough for every formant.
const WINDOW: usize = 1024;
const WIDE: usize = 2 * WINDOW;
const STEPS: usize = 512;
/// It hears consonants in bands from 100 Hz to 9 kHz, which are quicker.
const BANDS: usize = 24;
const NARROW: f64 = 3.6;

fn middle(band: usize) -> f64 {
    100.0 * 90f64.powf(band as f64 / (BANDS - 1) as f64)
}
/// A mean over `reach` neighbours to each side, the near ones counting more.
fn smooth(x: &[f64], reach: usize) -> Vec<f64> {
    let w: Vec<f64> = (0..=reach).map(|k| 0.5 + 0.5 * (PI * k as f64 / (reach + 1) as f64).cos()).collect();
    (0..x.len())
        .map(|i| {
            let from = i.saturating_sub(reach);
            let near = x[from..(i + reach + 1).min(x.len())].iter().enumerate();
            let (sum, all) = near.fold((0.0, 0.0), |(s, a), (k, v)| {
                let w = w[(from + k).abs_diff(i)];
                (s + v * w, a + w)
            });
            sum / all
        })
        .collect()
}
/// Straight lines through points of (time, value). Two points at one time are a jump.
pub fn path(points: Vec<(f64, f64)>) -> impl Fn(f64) -> f64 {
    move |t| {
        let k = points.partition_point(|p| p.0 <= t);
        match (k.checked_sub(1), points.get(k)) {
            (Some(a), Some(b)) => points[a].1 + (b.1 - points[a].1) * (t - points[a].0) / (b.0 - points[a].0),
            (Some(a), None) => points[a].1,
            _ => points[0].1,
        }
    }
}
/// The spectrum of the window around frame `at`: left is the real part, right the imaginary one.
fn picture(f: &[Frame], at: usize, turns: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut z = vec![[0.0; 2]; WIDE];
    for (i, z) in z[WINDOW / 2..WINDOW * 3 / 2].iter_mut().enumerate() {
        let w = 0.5 - 0.5 * (TAU * (i as f64 + 0.5) / WINDOW as f64).cos();
        *z = (at + i).checked_sub(WINDOW / 2).and_then(|k| f.get(k)).map_or([0.0; 2], |x| x.map(|v| v as f64 * w));
    }
    fft(&mut z, turns, false);
    z
}

/// A spoken word as the vocoder hears it. The voice itself is gone, only its movements are left, so they can be sped up,
/// held and repeated as one likes.
pub struct Speech {
    /// Per look: how the mouth is shaped, `STEPS` levels.
    mouth: Vec<Vec<f32>>,
    /// Per look: the level of every band.
    bands: Vec<[f32; BANDS]>,
    /// Per look: how much of it is breath, as in S and K, 0 to 1.
    breath: Vec<f32>,
    /// Per look: how loud, 0 to 1.
    loud: Vec<f32>,
}

impl Speech {
    pub fn of(name: &str) -> Self {
        let (x, rate) = read(name, WORDS);
        let mut voice = Sound(x.into_iter().map(|v| [v, v]).collect()).speed(rate as f64 / SR);
        voice.0.extend([[0.0; 2]; RATE as usize / 20]);
        let follow = |f: &mut [Biquad]| -> Vec<f64> {
            let level = |c: &[Frame]| c.iter().map(|x| chain(f, x[0] as f64).abs()).sum::<f64>() / LOOK as f64;
            voice.0.chunks(LOOK).map(level).collect()
        };
        let low = smooth(&follow(&mut [Biquad::pass(90.0, true), Biquad::pass(900.0, false)]), 6);
        let high = smooth(&follow(&mut [Biquad::pass(2500.0, true); 2]), 6);
        let breath: Vec<f64> =
            low.iter().zip(&high).map(|(l, h)| rise(db(h + 1e-5) - db(l + 1e-5) + 8.0, 10.0)).collect();
        let n = breath.len();
        let mut bands = vec![[0.0f32; BANDS]; n];
        for b in 0..BANDS {
            let c = middle(b);
            let x = smooth(&follow(&mut [Biquad::band(c, NARROW); 2]), 4);
            let late = (2.0 * NARROW / (PI * c) * 1000.0) as usize;
            bands.iter_mut().enumerate().for_each(|(i, v)| v[b] = x[(i + late).min(n - 1)] as f32);
        }
        let turns = turns(WIDE);
        let mut mouth: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                let z = picture(&voice.0, i * LOOK, &turns);
                let power: Vec<f64> = z[..STEPS].iter().map(|z| z[0] * z[0] + z[1] * z[1]).collect();
                smooth(&power, 4)
            })
            .collect();
        // A robot says everything nearly equally loud, and so its T can be understood as well as its A.
        let loud = smooth(&mouth.iter().map(|m| m.iter().sum::<f64>().sqrt()).collect::<Vec<_>>(), 12);
        let top = loud.iter().fold(1e-9, |a: f64, v| a.max(*v));
        let burst = bands.iter().flatten().fold(1e-9f32, |a, v| a.max(*v));
        let up: Vec<f64> = loud.iter().map(|l| (l / top).max(0.004).powf(-0.35).min(4.0)).collect();
        for k in 0..STEPS {
            // The high tones of a voice are weak: bring them nearer to the strong ones.
            let lift = (k as f64 * SR / WIDE as f64 / 600.0).max(1.0).powf(0.35);
            let level = smooth(&mouth.iter().map(|m| m[k]).collect::<Vec<_>>(), 7);
            level.iter().enumerate().for_each(|(i, l)| mouth[i][k] = l.sqrt() / top * up[i] * lift);
        }
        // Above 4 kHz the voice of a computer has nothing to say. What is there copies what lies an octave below.
        let edge = (4200.0 / SR * WIDE as f64) as usize;
        for m in &mut mouth {
            for k in edge..STEPS {
                m[k] = m[k].max(m[k / 2] * 0.25);
            }
        }
        for (b, up) in bands.iter_mut().zip(&up) {
            b.iter_mut().for_each(|v| *v = *v / burst * up.min(2.5) as f32);
        }
        Self {
            mouth: mouth.into_iter().map(|m| m.into_iter().map(|v| v as f32).collect()).collect(),
            bands,
            breath: breath.into_iter().map(|v| v as f32).collect(),
            loud: loud.iter().zip(&up).map(|(l, up)| (l / top * up) as f32).collect(),
        }
    }

    pub fn seconds(&self) -> f64 {
        self.loud.len() as f64 * LOOK as f64 / SR
    }
    /// How loud it is at a moment, 0 to about 1.
    pub fn loud(&self, t: f64) -> f64 {
        self.loud.get((t * SR / LOOK as f64).max(0.0) as usize).map_or(0.0, |l| *l as f64)
    }
    /// The same without the breath in it: about 1 in A, and 0 in S, in K and in pauses.
    pub fn sung(&self, t: f64) -> f64 {
        let k = (t * SR / LOOK as f64).max(0.0) as usize;
        self.breath.get(k).map_or(0.0, |b| (self.loud[k] * (1.0 - b)) as f64)
    }
    /// The same word with a softer picture of the mouth, in which no tone of the speaker is left: for whispering.
    pub fn soft(mut self) -> Self {
        for m in &mut self.mouth {
            let x: Vec<f64> = m.iter().map(|v| *v as f64).collect();
            m.iter_mut().zip(smooth(&x, 13)).for_each(|(m, v)| *m = v as f32);
        }
        self
    }
    /// Where its syllables begin, in seconds: at the quietest moment before every vowel, so that its consonants come along.
    pub fn syllables(&self) -> Vec<f64> {
        let one = LOOK as f64 / SR;
        let sung: Vec<f64> = (0..self.loud.len()).map(|i| self.sung(i as f64 * one)).collect();
        let sung = smooth(&sung, 30);
        let loudest = sung.iter().fold(0.0, |a: f64, v| a.max(*v));
        // A vowel is a hill, with a valley of 4 dB on both sides. `best` is the last hill or valley and where it was.
        let mut vowels = vec![];
        let (mut up, mut best) = (true, (0.0, 0));
        for (i, v) in sung.iter().copied().chain([0.0]).enumerate() {
            if up == (v > best.0) {
                best = (v, i);
            } else if up && v < 0.63 * best.0 && best.0 > 0.3 * loudest {
                vowels.push(best.1);
                (up, best) = (false, (v, i));
            } else if !up && v > best.0 / 0.63 && v > 0.1 * loudest {
                (up, best) = (true, (v, i));
            }
        }
        let quiet = |k: usize| db(self.loud[k] as f64);
        let begins = |(from, vowel): (usize, usize)| {
            let low = (from..vowel).min_by(|a, b| quiet(*a).total_cmp(&quiet(*b))).unwrap_or(vowel);
            (low..vowel).find(|k| quiet(*k) > quiet(low) + 4.0).unwrap_or(low) as f64 * one
        };
        let before = [0].into_iter().chain(vowels.iter().copied());
        before.zip(vowels.iter().copied()).map(begins).collect()
    }

    /// The way through the word when its vowels last `by` times as long, its consonants stay as they are and its pauses
    /// are short. Also how long that takes.
    pub fn held(&self, by: f64) -> (f64, impl Fn(f64) -> f64 + use<>) {
        let one = LOOK as f64 / SR;
        let (mut t, mut quiet) = (0.0, 0.0);
        let mut points = vec![];
        for i in 0..self.loud.len() {
            let near = |k: usize| self.mouth[k.min(self.mouth.len() - 1)].iter().step_by(4);
            let pairs = near(i.saturating_sub(9)).zip(near(i + 9));
            let (off, all) = pairs.fold((0.0, 1e-3), |s, (a, b)| (s.0 + (a - b).abs(), s.1 + a + b));
            let still = (1.0 - rise((off / all) as f64 - 0.05, 0.25)) * (1.0 - self.breath[i] as f64);
            points.push((t, i as f64 * one));
            let l = self.loud[i];
            quiet = if l < 0.03 { quiet + one } else { 0.0 };
            t += one * if quiet > 0.12 { 0.3 } else { 1.0 + (by - 1.0) * if l > 0.2 { still } else { 0.0 } };
        }
        (t, path(points))
    }

    /// `tone` speaks. `at` says for every moment which moment of the speech is heard: `|t| t` leaves it as it was spoken,
    /// and what lies behind the end is silence. `head` above 1 is a smaller head, with a brighter voice. `hiss` is the
    /// level of S, F, K and T.
    pub fn by(&self, tone: &Sound, at: impl Fn(f64) -> f64, head: f64, hiss: f64) -> Sound {
        const HOP: usize = 128;
        let n = tone.0.len();
        let looks = self.loud.len();
        let look = |frame: usize| (at(frame as f64 / SR) * SR / LOOK as f64).clamp(0.0, 1e9);
        // Breath has no place in the depth.
        let share = |hz: f64| rise((hz / 900.0).log2(), 1.6);
        // The vowels: the tone gets the shape of the mouth instead of its own.
        let turns = turns(WIDE);
        let mut out = vec![[0.0f64; 2]; n + 2 * WIDE];
        for i in (0..n + WINDOW / 2).step_by(HOP) {
            let k = look(i);
            if k as usize + 1 >= looks {
                continue;
            }
            let (m, next, part) = (&self.mouth[k as usize], &self.mouth[k as usize + 1], k.fract());
            let breath = self.breath[k as usize] as f64;
            let mut z = picture(&tone.0, i, &turns);
            let power: Vec<f64> = (0..STEPS)
                .map(|k| z[k].iter().chain(&z[(WIDE - k) % WIDE]).map(|v| v * v).sum::<f64>() / 4.0)
                .collect();
            let own = smooth(&power, 11);
            let floor = own.iter().fold(1e-12, |a: f64, v| a.max(*v)) * 1e-5;
            let gain = |k: usize| {
                let x = k as f64 / head;
                let j = x as usize;
                if j + 1 >= STEPS {
                    return 0.0;
                }
                let level = |m: &[f32]| m[j] as f64 + (m[j + 1] - m[j]) as f64 * x.fract();
                let hz = k as f64 * SR / WIDE as f64;
                // Where breath takes over, the tone steps back, or an F becomes a V.
                (level(m) * (1.0 - part) + level(next) * part) * (1.0 - breath * (0.35 + 0.35 * share(hz)))
                    / own[k].max(floor).sqrt()
            };
            for k in 0..=WIDE / 2 {
                let g = if k < STEPS { gain(k) } else { 0.0 };
                z[k] = z[k].map(|v| v * g);
                if k > 0 && k < WIDE / 2 {
                    z[WIDE - k] = z[WIDE - k].map(|v| v * g);
                }
            }
            fft(&mut z, &turns, true);
            out[i..].iter_mut().zip(&z).for_each(|(o, z)| *o = [o[0] + z[0], o[1] + z[1]]);
        }
        // The windows lie `HOP` apart and begin half of `WIDE` before their middle.
        let scale = 2.0 * HOP as f64 / WINDOW as f64;
        let mut out: Vec<[f64; 2]> = out[WIDE / 2..WIDE / 2 + n].iter().map(|x| x.map(|v| v * scale)).collect();
        let loud = |x: &[[f64; 2]]| {
            let one = |c: &[[f64; 2]]| c.iter().flatten().map(|v| v * v).sum::<f64>() / (2 * c.len()) as f64;
            x.chunks(RATE as usize / 50).map(one).fold(1e-12, f64::max).sqrt()
        };
        let vowel = loud(&out);
        // The consonants: noise in quick bands. Every head has a breath of its own.
        let mut rng = Rng::new((head * 1e6) as u64);
        let noise: Vec<[f64; 2]> = (0..n)
            .map(|_| {
                let m = rng.white();
                [m + 0.8 * rng.white(), m + 0.8 * rng.white()]
            })
            .collect();
        let mut air = vec![[0.0f64; 2]; n];
        for b in 0..BANDS {
            let c = middle(b) * head;
            let mut f = [[Biquad::band(c, NARROW); 2]; 2];
            let (weight, one) =
                (share(c) / c.sqrt(), |k: usize| self.bands.get(k).map_or(0.0, |x| (x[b] * self.breath[k]) as f64));
            let mut g = 0.0;
            for (i, (x, a)) in noise.iter().zip(&mut air).enumerate() {
                if i % 8 == 0 {
                    let k = look(i);
                    g = (one(k as usize) + (one(k as usize + 1) - one(k as usize)) * k.fract()) * weight;
                }
                for side in 0..2 {
                    a[side] += chain(&mut f[side], x[side]) * g;
                }
            }
        }
        let scale = vowel / loud(&air) * amp(hiss);
        out.iter_mut().zip(&air).for_each(|(o, a)| *o = [o[0] + a[0] * scale, o[1] + a[1] * scale]);
        // A word that begins with a vowel must not begin with a click.
        Sound(out.into_iter().map(|x| x.map(|v| v as f32)).collect()).high_pass(60.0).fade_in(0.003)
    }
}

/// Saws for the vocoder, three per note, `cents` apart and spread over both sides. `bend` moves them all, in semitones.
pub fn reeds(seconds: f64, notes: &[f64], cents: f64, mut bend: impl FnMut(f64) -> f64) -> Sound {
    let mut saws: Vec<(f64, f64, Osc)> = (0..notes.len() * 3)
        .map(|i| {
            let side = [-1.0, 0.0, 1.0][i % 3];
            (hz(notes[i / 3] + side * cents / 100.0), side, Osc::at(0.37 * i as f64))
        })
        .collect();
    let g = 0.4 / (notes.len().max(1) as f64).sqrt();
    Sound::stereo(seconds, |t| {
        let up = 2f64.powf(bend(t) / 12.0);
        saws.iter_mut().fold([0.0; 2], |y, (f, side, o)| {
            let v = o.saw(*f * up) * g;
            [y[0] + v * (1.0 - 0.6 * *side), y[1] + v * (1.0 + 0.6 * *side)]
        })
    })
}

/// The words on a chord, as a robot of 1982 would say them. `notes` are MIDI numbers (60 is C4). The sampler plays it as
/// written here at C4. `palette::voice` has it finished, with everything around it.
pub fn robot(name: &str, notes: &[u8]) -> SampleData {
    let notes: Vec<f64> = notes.iter().map(|n| *n as f64).collect();
    let word = Speech::of(name);
    let tone = reeds(word.seconds(), &notes, 6.0, |_| 0.0);
    word.by(&tone, |t| t, 1.0, -9.0).peak_to(0.0).drive(Shape::Tube, 5.0).fade_out(0.01).peak_to(-1.0).data()
}

// The motor ---------------------------------------------------------------------------------------------------------

/// The motor of the chainsaw at any speed. `hz` is how often it turns in a second, the note it hums; it fires twice per
/// turn. The two sides are half a loop apart, which makes it wide.
pub fn motor(seconds: f64, hz: impl FnMut(f64) -> f64) -> Sound {
    motors(seconds, 1, hz)
}

/// `crowd` motors on each side that run in step: one is rough, four are nearly a tone.
pub fn motors(seconds: f64, crowd: usize, mut hz: impl FnMut(f64) -> f64) -> Sound {
    // The game's loop of full throttle: 118 turns in 1.6 seconds, after 0.3 seconds of run-up.
    const TURNS: f64 = 118.0;
    const LOOP: f64 = 1.6;
    /// Between two samples of the loop there are this many places, and every place is a mean over 32 samples.
    const PLACES: usize = 512;
    const REACH: usize = 16;
    let (x, rate) = read("rev", SAWS);
    let x = &x[(0.3 * rate as f64) as usize..];
    // It is a circle: a little of its end comes before it, and a little of its beginning behind it.
    let x: Vec<f64> = (0..x.len() + 2 * REACH + 1).map(|i| x[(i + x.len() - REACH + 1) % x.len()] as f64).collect();
    let weights: Vec<[f64; 2 * REACH]> = (0..PLACES)
        .map(|k| {
            let w: [f64; 2 * REACH] = std::array::from_fn(|j| {
                let d = k as f64 / PLACES as f64 + (REACH - 1) as f64 - j as f64;
                let sinc = if d.abs() < 1e-9 { 1.0 } else { (PI * d).sin() / (PI * d) };
                sinc * (PI * d / (2 * REACH + 1) as f64).cos().powi(2)
            });
            let sum: f64 = w.iter().sum();
            w.map(|w| w / sum)
        })
        .collect();
    // There the motor hunts, seven times around: undo that, and it holds its note.
    let place = |turn: f64| {
        let t = turn / TURNS * LOOP;
        (t + 0.0011 * (TAU * 7.0 * t / LOOP).sin()) * rate as f64
    };
    let at = |p: f64| -> f64 {
        let k = (p * PLACES as f64) as usize;
        weights[k % PLACES].iter().zip(&x[k / PLACES..]).map(|(w, x)| w * x).sum()
    };
    let mut turn = 0.0;
    Sound::stereo(seconds, |t| {
        let y = [0, 1].map(|side| {
            let ahead = |k: usize| ((2 * k + side) as f64 * TURNS / (2 * crowd) as f64).round();
            (0..crowd).map(|k| at(place((turn + ahead(k)) % TURNS))).sum::<f64>() / (crowd as f64).sqrt()
        });
        turn = (turn + hz(t) / SR) % TURNS;
        y
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recordings_are_ready_to_play() {
        for (name, b) in TAKES.iter().chain(KITCHEN) {
            let head = [b[24], b[25], b[26], b[27]];
            assert!(u32::from_le_bytes(head) == RATE && b[34] == 16, "{name}: 48 kHz and 16 bit, please");
            let x = take(name);
            let top = x.0.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
            assert!((0.8..0.95).contains(&top), "{name}: its peak is at {top}");
        }
    }

    #[test]
    fn every_sound_can_be_read() {
        for (name, _) in SAWS {
            assert!(saw(name).frames.len() > 1000, "{name}");
        }
        for (name, _) in WORDS {
            let x = robot(name, &[45, 52, 57]);
            assert!(x.frames.len() > RATE as usize / 5 && x.frames.iter().flatten().all(|v| v.is_finite()), "{name}");
        }
    }

    #[test]
    fn words_have_the_syllables_that_one_hears() {
        let heard = [
            ("acid_bath", 3),
            ("bite", 1),
            ("burn", 1),
            ("flambe", 2),
            ("do_not", 2),
            ("hot", 1),
            ("lets_cook", 2),
            ("more_heat", 2),
            ("open", 2),
            ("order_up", 3),
            ("overcooked", 3),
            ("preheat", 2),
            ("pressure_cooker", 4),
            ("qooked", 1),
            ("raw", 1),
            ("rocket_jump", 3),
            ("stay_sharp", 2),
            ("ultra", 2),
            ("ultraqooked", 3),
            ("well_done", 2),
        ];
        let found = |name: &str| Speech::of(name).syllables();
        let wrong: Vec<_> = heard.iter().filter(|(w, n)| found(w).len() != *n).map(|(w, _)| (w, found(w))).collect();
        assert!(wrong.is_empty(), "{wrong:.2?}");
    }
}
