//! Sound as stereo frames at 48 kHz, and the tools to make and to shape it. Nothing here has to run while somebody
//! listens, so every tool takes the best way and not the quick one.
use pf_model::SampleData;
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

pub type Frame = [f32; 2];
pub const RATE: u32 = 48_000;
pub const SR: f64 = RATE as f64;

/// Level to decibels.
pub fn db(x: f64) -> f64 {
    20.0 * x.max(1e-10).log10()
}
/// Decibels to level.
pub fn amp(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}
/// Frequency of a MIDI note: 69 is A4 with 440 Hz, 28 is E1 with 41.2 Hz.
pub fn hz(note: f64) -> f64 {
    440.0 * 2f64.powf((note - 69.0) / 12.0)
}
pub fn frames(seconds: f64) -> usize {
    (seconds.max(0.0) * SR).round() as usize
}

// Courses in time ---------------------------------------------------------------------------------------------------

/// From 1 down by 60 dB in `seconds`, and on.
pub fn fall(t: f64, seconds: f64) -> f64 {
    if t < 0.0 { 0.0 } else { 10f64.powf(-3.0 * t / seconds) }
}
/// From 0 to 1 in `seconds`, with round ends.
pub fn rise(t: f64, seconds: f64) -> f64 {
    let x = (t / seconds).clamp(0.0, 1.0);
    0.5 - 0.5 * (PI * x).cos()
}
/// From `a` to `b` in `seconds`, in even steps for the ear (both above 0).
pub fn glide(t: f64, a: f64, b: f64, seconds: f64) -> f64 {
    a * (b / a).powf((t / seconds).clamp(0.0, 1.0))
}

// Sources -----------------------------------------------------------------------------------------------------------

/// Noise that is the same in every run.
#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    /// From 0 to 1.
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// White noise from -1 to 1.
    pub fn white(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// An oscillator. Every call moves it on by one frame at the given frequency.
#[derive(Clone, Copy, Default)]
pub struct Osc {
    /// Place in the wave, 0 to 1.
    pub phase: f64,
}

/// Rounds the step of a saw or square, so that it does not alias (PolyBLEP).
fn blep(t: f64, d: f64) -> f64 {
    if t < d {
        let x = t / d;
        x + x - x * x - 1.0
    } else if t > 1.0 - d {
        let x = (t - 1.0) / d;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

impl Osc {
    pub fn at(phase: f64) -> Self {
        Self { phase: phase.rem_euclid(1.0) }
    }
    fn step(&mut self, hz: f64) -> (f64, f64) {
        let (t, d) = (self.phase, (hz / SR).clamp(0.0, 0.5));
        self.phase = (t + d).fract();
        (t, d)
    }
    /// `shift` moves the phase, in turns: another oscillator there gives FM.
    pub fn sine(&mut self, hz: f64, shift: f64) -> f64 {
        let (t, _) = self.step(hz);
        (TAU * (t + shift)).sin()
    }
    pub fn saw(&mut self, hz: f64) -> f64 {
        let (t, d) = self.step(hz);
        2.0 * t - 1.0 - blep(t, d)
    }
    /// `width` is the share of the time that it is up, 0.5 for a square.
    pub fn pulse(&mut self, hz: f64, width: f64) -> f64 {
        let (t, d) = self.step(hz);
        let u = (t + 1.0 - width).fract();
        (if t < width { 1.0 } else { -1.0 }) + blep(t, d) - blep(u, d)
    }
}

// Filters -----------------------------------------------------------------------------------------------------------

/// One second-order filter section.
#[derive(Clone, Copy)]
pub struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    pub fn new(b: [f64; 3], a: [f64; 2]) -> Self {
        Self { b, a, z: [0.0; 2] }
    }
    /// Butterworth low-pass or high-pass at `hz`, 12 dB per octave.
    pub fn pass(hz: f64, high: bool) -> Self {
        Self::pass_q(hz, FRAC_1_SQRT_2, high)
    }
    /// The same with a peak at `hz` if `q` is above 0.7.
    pub fn pass_q(hz: f64, q: f64, high: bool) -> Self {
        let w = (PI * (hz / SR).min(0.499)).tan();
        let k = 1.0 / q;
        let n = 1.0 / (1.0 + k * w + w * w);
        let b0 = if high { n } else { w * w * n };
        let b1 = if high { -2.0 * b0 } else { 2.0 * b0 };
        Self::new([b0, b1, b0], [2.0 * (w * w - 1.0) * n, (1.0 - k * w + w * w) * n])
    }
    /// Band-pass whose peak is 1.
    pub fn band(hz: f64, q: f64) -> Self {
        let w = TAU * hz / SR;
        let a = w.sin() / (2.0 * q);
        let n = 1.0 / (1.0 + a);
        Self::new([a * n, 0.0, -a * n], [-2.0 * w.cos() * n, (1.0 - a) * n])
    }
    /// A hill or a valley of `gain` dB around `hz`.
    pub fn peak(hz: f64, q: f64, gain: f64) -> Self {
        let g = amp(gain / 2.0);
        let w = TAU * hz / SR;
        let a = w.sin() / (2.0 * q);
        let n = 1.0 / (1.0 + a / g);
        let c = -2.0 * w.cos() * n;
        Self::new([(1.0 + a * g) * n, c, (1.0 - a * g) * n], [c, (1.0 - a / g) * n])
    }
    /// Everything above (`high`) or below `hz` by `gain` dB.
    pub fn shelf(hz: f64, gain: f64, high: bool) -> Self {
        let g = amp(gain / 2.0);
        let w = TAU * hz / SR;
        let s = if high { 1.0 } else { -1.0 };
        let c = w.cos();
        let r = 2.0 * g.sqrt() * w.sin() * FRAC_1_SQRT_2;
        let n = 1.0 / ((g + 1.0) - s * (g - 1.0) * c + r);
        Self::new(
            [
                g * ((g + 1.0) + s * (g - 1.0) * c + r) * n,
                -s * 2.0 * g * ((g - 1.0) + s * (g + 1.0) * c) * n,
                g * ((g + 1.0) + s * (g - 1.0) * c - r) * n,
            ],
            [s * 2.0 * ((g - 1.0) - s * (g + 1.0) * c) * n, ((g + 1.0) - s * (g - 1.0) * c - r) * n],
        )
    }
    pub fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// One filter after the other.
pub fn chain(f: &mut [Biquad], x: f64) -> f64 {
    f.iter_mut().fold(x, |x, b| b.run(x))
}

/// A filter whose frequency may change with every frame.
#[derive(Clone, Copy, Default)]
pub struct Svf([f64; 2]);

impl Svf {
    /// Low-pass, band-pass (peak 1) and high-pass. `q` 0.7 is flat, 10 whistles.
    pub fn run(&mut self, x: f64, hz: f64, q: f64) -> [f64; 3] {
        let g = (PI * (hz / SR).clamp(1e-5, 0.49)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.0[1];
        let band = a1 * self.0[0] + g * a1 * v3;
        let low = self.0[1] + g * a1 * self.0[0] + g * g * a1 * v3;
        self.0 = [2.0 * band - self.0[0], 2.0 * low - self.0[1]];
        [low, k * band, x - k * band - low]
    }
}

// Distortion --------------------------------------------------------------------------------------------------------

/// What an overdriven stage does to a wave. All keep the result between -1 and 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Round: tape, a warm bus.
    Tanh,
    /// Round on one side and sharper on the other: a valve, adds even harmonics.
    Tube,
    /// Cut flat: hard kicks, the loudest and dirtiest.
    Clip,
    /// Folds back what is too much: metal, screams.
    Fold,
}

impl Shape {
    pub fn at(self, x: f64) -> f64 {
        match self {
            Shape::Tanh => x.tanh(),
            Shape::Tube => {
                const BIAS: f64 = 0.35;
                ((x + BIAS).tanh() - BIAS.tanh()) / (1.0 + BIAS.tanh())
            }
            Shape::Clip => x.clamp(-1.0, 1.0),
            Shape::Fold => (x * PI / 2.0).sin(),
        }
    }
}

/// The distortion runs at eight times the rate, so that its harmonics do not fold back.
const UP: usize = 8;
const TAPS: usize = 48;

/// The low-pass for both ways, `UP * TAPS` long.
fn half_band() -> Vec<f32> {
    let n = UP * TAPS;
    (0..n)
        .map(|i| {
            // Never 0: the middle lies between two values.
            let w = PI * (i as f64 - (n - 1) as f64 / 2.0) * 0.93 / UP as f64;
            let u = TAU * (i as f64 + 0.5) / n as f64;
            let window = 0.35875 - 0.48829 * u.cos() + 0.14128 * (2.0 * u).cos() - 0.01168 * (3.0 * u).cos();
            (w.sin() / w * window * 0.93) as f32
        })
        .collect()
}

/// Sum of products, in eight lanes so that the compiler can use the wide registers.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = [0.0f32; 8];
    for (a, b) in a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0) {
        for i in 0..8 {
            sum[i] += a[i] * b[i];
        }
    }
    sum.iter().sum()
}

/// Runs `shape` over one side. If `around` is set, the end of `x` leads into its beginning, else silence surrounds it.
fn shape_side(x: &[f32], shape: Shape, gain: f64, around: bool) -> Vec<f32> {
    const BLOCK: usize = 4096;
    let n = x.len();
    let h = half_band();
    // For each of the places between two frames: what the frames around it count, in the order of time.
    let rows: Vec<Vec<f32>> = (0..UP).map(|r| (0..TAPS).rev().map(|k| h[k * UP + r]).collect()).collect();
    let down: Vec<f32> = h.iter().map(|v| v / UP as f32).collect();
    let rest = shape.at(0.0);
    let x: Vec<f32> = (0..n + 2 * TAPS)
        .map(|i| match i.checked_sub(TAPS) {
            Some(i) if i < n => x[i],
            _ if around => x[(i + n * TAPS - TAPS) % n],
            _ => 0.0,
        })
        .collect();
    let mut up = vec![0.0f32; (BLOCK + TAPS) * UP];
    let mut out = Vec::with_capacity(n);
    for a in (0..n).step_by(BLOCK) {
        let len = BLOCK.min(n - a);
        // Silence stays silence, and a track is silent for most of a song.
        if x[a..a + len + 2 * TAPS].iter().all(|v| *v == 0.0) {
            out.resize(out.len() + len, 0.0);
            continue;
        }
        for j in 0..len + TAPS {
            // This is frame `a + j - TAPS / 2`, and the filter sees `TAPS` frames around it.
            let near = x.get(a + j + 1..a + j + 1 + TAPS).unwrap_or(&[]);
            for (u, row) in up[j * UP..].iter_mut().zip(&rows) {
                *u = (shape.at(dot(row, near) as f64 * gain) - rest) as f32;
            }
        }
        out.extend((0..len).map(|j| dot(&down, &up[j * UP..])));
    }
    out
}

pub fn shape(f: &[Frame], shape: Shape, gain: f64, around: bool) -> Vec<Frame> {
    let side = |c: usize| shape_side(&f.iter().map(|x| x[c]).collect::<Vec<f32>>(), shape, gain, around);
    if f.iter().all(|x| x[0] == x[1]) {
        return side(0).into_iter().map(|v| [v, v]).collect();
    }
    let (l, r) = std::thread::scope(|s| {
        let r = s.spawn(|| side(1));
        (side(0), r.join().unwrap_or_default())
    });
    l.into_iter().zip(r).map(|(l, r)| [l, r]).collect()
}

// Compressor --------------------------------------------------------------------------------------------------------

/// Turns down what is loud, both sides alike. Times in seconds, `threshold` in dB of the loudness over 5 ms.
#[derive(Clone, Copy, Debug)]
pub struct Squash {
    pub threshold: f64,
    pub ratio: f64,
    pub attack: f64,
    pub release: f64,
}

/// Loudness over about 5 ms in dB, frame by frame.
pub fn envelope(f: &[Frame], around: bool) -> Vec<f32> {
    let a = 1.0 - (-1.0 / (0.005 * SR)).exp();
    let mut e = 0.0f64;
    let power = |x: &Frame| (x[0] as f64).powi(2).max((x[1] as f64).powi(2)) * 2.0;
    if around {
        f[f.len() - f.len().min(RATE as usize / 10)..].iter().for_each(|x| e += (power(x) - e) * a);
    }
    f.iter()
        .map(|x| {
            e += (power(x) - e) * a;
            (10.0 * e.max(1e-12).log10()) as f32
        })
        .collect()
}

impl Squash {
    /// Gain in dB for every frame, 0 or below.
    pub fn gains(&self, loud: &[f32], around: bool) -> Vec<f32> {
        let (up, down) = (1.0 - (-1.0 / (self.release * SR)).exp(), 1.0 - (-1.0 / (self.attack * SR)).exp());
        let slope = 1.0 - 1.0 / self.ratio;
        // A knee 6 dB wide.
        let want = |l: f32| {
            let over = l as f64 - self.threshold;
            -slope
                * if over <= -3.0 {
                    0.0
                } else if over >= 3.0 {
                    over
                } else {
                    (over + 3.0).powi(2) / 12.0
                }
        };
        let mut g = 0.0f64;
        let mut step = |l: f32| {
            let w = want(l);
            g += (w - g) * if w < g { down } else { up };
            g as f32
        };
        if around {
            loud[loud.len() - loud.len().min(2 * RATE as usize)..].iter().for_each(|l| {
                step(*l);
            });
        }
        loud.iter().map(|l| step(*l)).collect()
    }
}

// Sounds ------------------------------------------------------------------------------------------------------------

/// A piece of sound. Its methods can be put in a row: `Sound::new(...).drive(...).low_pass(...)`.
#[derive(Clone, Default)]
pub struct Sound(pub Vec<Frame>);

impl Sound {
    /// Both sides from one function of the time in seconds.
    pub fn new(seconds: f64, mut f: impl FnMut(f64) -> f64) -> Self {
        Self((0..frames(seconds)).map(|i| [f(i as f64 / SR) as f32; 2]).collect())
    }
    pub fn stereo(seconds: f64, mut f: impl FnMut(f64) -> [f64; 2]) -> Self {
        Self((0..frames(seconds)).map(|i| f(i as f64 / SR).map(|v| v as f32)).collect())
    }
    pub fn silence(seconds: f64) -> Self {
        Self(vec![[0.0; 2]; frames(seconds)])
    }
    pub fn seconds(&self) -> f64 {
        self.0.len() as f64 / SR
    }
    /// For `Score::sound` and `Score::grains`.
    pub fn data(self) -> SampleData {
        SampleData { rate: RATE, frames: self.0 }
    }
    /// Changes every frame, with its time.
    pub fn map(mut self, mut f: impl FnMut(f64, [f64; 2]) -> [f64; 2]) -> Self {
        for (i, x) in self.0.iter_mut().enumerate() {
            *x = f(i as f64 / SR, x.map(|v| v as f64)).map(|v| v as f32);
        }
        self
    }
    fn filter(self, one: &[Biquad]) -> Self {
        let mut f = [one.to_vec(), one.to_vec()];
        self.map(|_, x| [chain(&mut f[0], x[0]), chain(&mut f[1], x[1])])
    }
    pub fn gain(self, by: f64) -> Self {
        let g = amp(by);
        self.map(|_, x| [x[0] * g, x[1] * g])
    }
    /// Lays `other` over this sound, `at` seconds from its beginning, `by` dB louder. Grows as needed.
    pub fn add(mut self, other: &Sound, at: f64, by: f64) -> Self {
        let (at, g) = (frames(at), amp(by) as f32);
        self.0.resize(self.0.len().max(at + other.0.len()), [0.0; 2]);
        for (x, o) in self.0[at..].iter_mut().zip(&other.0) {
            *x = [x[0] + o[0] * g, x[1] + o[1] * g];
        }
        self
    }
    /// 24 dB per octave.
    pub fn low_pass(self, hz: f64) -> Self {
        self.filter(&[Biquad::pass_q(hz, 0.541, false), Biquad::pass_q(hz, 1.307, false)])
    }
    pub fn high_pass(self, hz: f64) -> Self {
        self.filter(&[Biquad::pass_q(hz, 0.541, true), Biquad::pass_q(hz, 1.307, true)])
    }
    pub fn band_pass(self, hz: f64, q: f64) -> Self {
        self.filter(&[Biquad::band(hz, q)])
    }
    /// A hill or a valley of `by` dB.
    pub fn eq(self, hz: f64, q: f64, by: f64) -> Self {
        self.filter(&[Biquad::peak(hz, q, by)])
    }
    pub fn lows(self, hz: f64, by: f64) -> Self {
        self.filter(&[Biquad::shelf(hz, by, false)])
    }
    pub fn highs(self, hz: f64, by: f64) -> Self {
        self.filter(&[Biquad::shelf(hz, by, true)])
    }
    /// Overdrive: `by` dB into the shape. The input should have its peak near 1 (`peak_to(0.0)`).
    pub fn drive(self, by: Shape, gain: f64) -> Self {
        Self(shape(&self.0, by, amp(gain), false)).filter(&[Biquad::pass(12.0, true)])
    }
    pub fn squash(mut self, s: Squash) -> Self {
        let g = s.gains(&envelope(&self.0, false), false);
        for (x, g) in self.0.iter_mut().zip(g) {
            let g = amp(g as f64) as f32;
            *x = [x[0] * g, x[1] * g];
        }
        self
    }
    /// Fewer bits and a lower clock, as an old sampler: 12 bits at 26 kHz is one of 1987.
    pub fn crush(self, bits: f64, clock: f64) -> Self {
        let q = 2f64.powf(bits - 1.0);
        let (mut at, mut held) = (1.0, [0.0; 2]);
        self.map(|_, x| {
            at += clock / SR;
            if at >= 1.0 {
                at -= 1.0;
                held = x.map(|v| (v * q).round() / q);
            }
            held
        })
    }
    pub fn mono(self) -> Self {
        self.map(|_, x| [(x[0] + x[1]) / 2.0; 2])
    }
    /// 0 is mono, 1 leaves it, 2 is twice as wide.
    pub fn width(self, w: f64) -> Self {
        self.map(|_, x| {
            let (m, s) = ((x[0] + x[1]) / 2.0, (x[0] - x[1]) / 2.0 * w);
            [m + s, m - s]
        })
    }
    /// -1 left, 1 right, the middle at full level.
    pub fn pan(self, p: f64) -> Self {
        self.map(|_, x| [x[0] * (1.0 - p.max(0.0)), x[1] * (1.0 + p.min(0.0))])
    }
    pub fn fade_in(self, seconds: f64) -> Self {
        self.map(|t, x| x.map(|v| v * rise(t, seconds)))
    }
    pub fn fade_out(self, seconds: f64) -> Self {
        let all = self.seconds();
        self.map(|t, x| x.map(|v| v * rise(all - t, seconds)))
    }
    pub fn reverse(mut self) -> Self {
        self.0.reverse();
        self
    }
    /// The piece from `from` on, `seconds` long.
    pub fn cut(self, from: f64, seconds: f64) -> Self {
        Self(self.0.into_iter().skip(frames(from)).take(frames(seconds)).collect())
    }
    /// Plays it faster and higher (2 is an octave up) or slower and lower.
    pub fn speed(self, ratio: f64) -> Self {
        const REACH: isize = 16;
        let edge = (1.0 / ratio).min(1.0);
        let n = (self.0.len() as f64 / ratio) as usize;
        Self(
            (0..n)
                .map(|i| {
                    let at = i as f64 * ratio;
                    let k = at.floor() as isize;
                    let (mut y, mut sum) = ([0.0f64; 2], 0.0);
                    for j in k - REACH + 1..=k + REACH {
                        let x = at - j as f64;
                        let s = if x.abs() < 1e-9 { 1.0 } else { (PI * x * edge).sin() / (PI * x * edge) };
                        let c = s * (PI * x / (2.0 * REACH as f64 + 1.0)).cos().powi(2);
                        sum += c;
                        if let Some(f) = usize::try_from(j).ok().and_then(|j| self.0.get(j)) {
                            y = [y[0] + f[0] as f64 * c, y[1] + f[1] as f64 * c];
                        }
                    }
                    [(y[0] / sum) as f32, (y[1] / sum) as f32]
                })
                .collect(),
        )
    }
    pub fn peak(&self) -> f64 {
        self.0.iter().flatten().fold(0.0f32, |a, x| a.max(x.abs())) as f64
    }
    /// Brings the highest sample to `level` dB.
    pub fn peak_to(self, level: f64) -> Self {
        let p = self.peak();
        if p < 1e-9 { self } else { self.gain(level - db(p)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, level: f64, seconds: f64) -> Sound {
        let mut o = Osc::default();
        Sound::new(seconds, |_| o.sine(hz, 0.0) * level)
    }
    /// Level of one frequency, in dB.
    fn at(s: &Sound, hz: f64) -> f64 {
        let n = s.0.len() as f64;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, x) in s.0.iter().enumerate() {
            let w = 0.5 - 0.5 * (TAU * i as f64 / n).cos();
            let (sin, cos) = (TAU * hz * i as f64 / SR).sin_cos();
            re += x[0] as f64 * cos * w;
            im += x[0] as f64 * sin * w;
        }
        db((re * re + im * im).sqrt() * 4.0 / n)
    }

    #[test]
    fn filters_do_what_they_say() {
        for (s, hz, want) in [
            (tone(1000.0, 0.5, 1.0).eq(1000.0, 1.0, 6.0), 1000.0, 0.0),
            (tone(100.0, 0.5, 1.0).lows(400.0, -12.0), 100.0, -18.0),
            (tone(9000.0, 0.5, 1.0).highs(2000.0, 4.0), 9000.0, -2.0),
            (tone(100.0, 0.5, 1.0).highs(2000.0, 4.0), 100.0, -6.0),
            (tone(500.0, 0.5, 1.0).low_pass(500.0), 500.0, -9.0),
            (tone(2000.0, 0.5, 1.0).low_pass(500.0), 2000.0, -54.0),
        ] {
            assert!((at(&s, hz) - want).abs() < 0.6, "{hz} Hz: {} instead of {want}", at(&s, hz));
        }
    }

    #[test]
    fn distortion_adds_harmonics_and_nothing_else() {
        let s = tone(5000.0, 1.0, 1.0).drive(Shape::Clip, 18.0);
        assert!(at(&s, 5000.0) > 0.0 && at(&s, 15000.0) > -14.0);
        // The seventh harmonic would come back at 13 kHz, the ninth at 3 kHz.
        for hz in [13000.0, 3000.0, 7000.0, 1000.0] {
            assert!(at(&s, hz) < -60.0, "{hz} Hz: {}", at(&s, hz));
        }
        // A quiet sound passes as it is, and not later.
        let quiet = tone(300.0, 0.001, 0.5);
        let out = shape(&quiet.0, Shape::Tanh, 1.0, false);
        let off = (4800..20000).map(|i| (out[i][0] - quiet.0[i][0]).abs()).fold(0.0, f32::max);
        assert!(off < 0.000002, "{off}");
    }

    #[test]
    fn oscillators_are_in_tune() {
        let mut o = Osc::default();
        let s = Sound::new(1.0, |_| o.saw(1000.0));
        assert!((at(&s, 1000.0) - db(2.0 / PI)).abs() < 0.1 && (at(&s, 2000.0) - db(1.0 / PI)).abs() < 0.2);
        let mut o = Osc::default();
        let s = Sound::new(1.0, |_| o.pulse(1000.0, 0.5));
        assert!((at(&s, 1000.0) - db(4.0 / PI)).abs() < 0.1 && at(&s, 2000.0) < -60.0);
        assert!((at(&tone(1000.0, 1.0, 1.0).speed(1.5), 1500.0)).abs() < 0.1);
        assert!((hz(28.0) - 41.203).abs() < 0.01);
    }

    #[test]
    fn a_compressor_turns_down_by_its_ratio() {
        let s = tone(200.0, 1.0, 2.0);
        let q = Squash { threshold: -12.0, ratio: 4.0, attack: 0.01, release: 0.1 };
        let g = q.gains(&envelope(&s.0, true), true);
        assert!((g[90000] + 9.0).abs() < 0.3, "{}", g[90000]);
        assert!((g[0] - g[48000]).abs() < 0.3, "it knows what comes before the beginning");
        assert!(q.gains(&envelope(&tone(200.0, 0.1, 1.0).0, false), false).iter().all(|g| *g > -0.01));
    }

    #[test]
    fn sounds_can_be_laid_over_each_other() {
        let s = Sound::silence(1.0).add(&tone(100.0, 1.0, 0.5), 0.75, -6.0);
        assert_eq!(s.0.len(), frames(1.25));
        assert!(s.0[..frames(0.75)].iter().all(|x| x[0] == 0.0) && (s.peak() - 0.501).abs() < 0.01);
    }
}
