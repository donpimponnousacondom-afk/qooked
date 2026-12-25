//! Rooms. Each is a second or more of noise that dies away as the echoes of a real one do, folded with the sound.
use crate::dsp::{Biquad, Frame, Rng, SR, Sound, amp, chain, fall, frames, rise};
use std::f64::consts::TAU;

/// One room, by its echoes.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// Seconds before the first echo.
    pub gap: f64,
    /// Seconds until the echoes are at their densest.
    pub bloom: f64,
    /// Seconds until -60 dB, at 125, 500, 2000 and 8000 Hz.
    pub decay: [f64; 4],
    /// What the room lets through at all, in Hz.
    pub low: f64,
    pub high: f64,
    /// Single early echoes: how many, and within how many seconds.
    pub early: (u32, f64),
}

/// A small, hard room for drums. It gives them a body and no tail.
pub const ROOM: Room =
    Room { gap: 0.002, bloom: 0.004, decay: [0.45, 0.55, 0.5, 0.32], low: 220.0, high: 11_000.0, early: (14, 0.028) };
/// A plate: dense at once, bright, for stabs, chords, claps and voices.
pub const PLATE: Room =
    Room { gap: 0.012, bloom: 0.010, decay: [1.3, 1.9, 1.7, 0.9], low: 240.0, high: 9_000.0, early: (0, 0.0) };
/// A large dark hall of steel and concrete, for clangs, blows, pads and everything that is far away.
pub const CAVE: Room =
    Room { gap: 0.028, bloom: 0.060, decay: [3.6, 4.2, 2.6, 1.1], low: 160.0, high: 4_800.0, early: (9, 0.11) };

/// The echo of a single click, for both sides.
pub fn echo(r: &Room, seed: u64) -> Sound {
    const BANDS: [f64; 4] = [125.0, 500.0, 2000.0, 8000.0];
    let len = r.decay.iter().fold(0.0, |a, b| b.max(a)) + r.gap;
    let mut out = Sound::silence(len);
    for side in 0..2u64 {
        let mut rng = Rng::new(seed * 977 + side + 1);
        // Split into four bands at the means between their middles, each with its own decay.
        let edge = |b: usize| (BANDS[b] * BANDS[b + 1]).sqrt();
        let mut split: Vec<Vec<Biquad>> = (0..4)
            .map(|b| {
                let mut f = vec![];
                if b > 0 {
                    f.extend([Biquad::pass(edge(b - 1), true); 2]);
                }
                if b < 3 {
                    f.extend([Biquad::pass(edge(b), false); 2]);
                }
                f
            })
            .collect();
        let mut frame = vec![Biquad::pass(r.low, true), Biquad::pass(r.high, false)];
        let early: Vec<(usize, f64)> = (0..r.early.0)
            .map(|i| {
                let t = r.gap + r.early.1 * rng.unit().powf(0.7);
                (frames(t), (if rng.unit() < 0.5 { -1.0 } else { 1.0 }) * (9.0 - i as f64 * 0.35))
            })
            .collect();
        for (i, x) in out.0.iter_mut().enumerate() {
            let t = i as f64 / SR - r.gap;
            let noise = rng.white();
            let mut y: f64 = split
                .iter_mut()
                .zip(r.decay)
                .map(|(f, d)| chain(f, if t < 0.0 { 0.0 } else { noise }) * fall(t, d))
                .sum();
            y *= rise(t.max(0.0), r.bloom);
            y += early.iter().filter(|e| e.0 == i).map(|e| e.1).sum::<f64>();
            x[side as usize] = chain(&mut frame, y) as f32;
        }
    }
    // As loud as the sound that goes in, for a sound without any special pitch.
    let power: f64 = out.0.iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>() / 2.0;
    let g = (1.0 / power.max(1e-12).sqrt()) as f32;
    out.0.iter_mut().flatten().for_each(|x| *x *= g);
    out
}

/// Fast Fourier transform in place. The length is a power of two, and `turns` are from `turns(length)`.
pub fn fft(z: &mut [[f64; 2]], turns: &[[f64; 2]], back: bool) {
    let n = z.len();
    let shift = usize::BITS - n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> shift;
        if i < j {
            z.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let step = n / (2 * half);
        for block in z.chunks_exact_mut(2 * half) {
            let (a, b) = block.split_at_mut(half);
            for (k, (a, b)) in a.iter_mut().zip(b).enumerate() {
                let [c, s] = turns[k * step];
                let s = if back { -s } else { s };
                let t = [b[0] * c - b[1] * s, b[0] * s + b[1] * c];
                *b = [a[0] - t[0], a[1] - t[1]];
                *a = [a[0] + t[0], a[1] + t[1]];
            }
        }
        half *= 2;
    }
    if back {
        z.iter_mut().flatten().for_each(|v| *v /= n as f64);
    }
}

/// Half a circle in `n / 2` steps, for `fft`.
pub fn turns(n: usize) -> Vec<[f64; 2]> {
    (0..n / 2).map(|i| (-TAU * i as f64 / n as f64).sin_cos()).map(|(s, c)| [c, s]).collect()
}

/// Folds `f` with `echo`, side by side. The result is longer by the echo.
pub fn fold(f: &[Frame], echo: &[Frame]) -> Vec<Frame> {
    let n = (echo.len() * 3).next_power_of_two().max(4096);
    let take = n - echo.len() + 1;
    let turns = turns(n);
    // Left is the real part and right the imaginary one: two sides for the price of one.
    let spectrum = |f: &[Frame]| {
        let mut z: Vec<[f64; 2]> = f.iter().map(|x| [x[0] as f64, x[1] as f64]).collect();
        z.resize(n, [0.0; 2]);
        fft(&mut z, &turns, false);
        z
    };
    let sides = |z: &[[f64; 2]], k: usize| {
        let (a, b) = (z[k], z[(n - k) % n]);
        ([(a[0] + b[0]) / 2.0, (a[1] - b[1]) / 2.0], [(a[1] + b[1]) / 2.0, (b[0] - a[0]) / 2.0])
    };
    let times = |a: [f64; 2], b: [f64; 2]| [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
    let e = spectrum(echo);
    let mut out = vec![[0.0f32; 2]; f.len() + echo.len()];
    for (i, piece) in f.chunks(take).enumerate() {
        let x = spectrum(piece);
        let mut y: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                let ((xl, xr), (el, er)) = (sides(&x, k), sides(&e, k));
                let (l, r) = (times(xl, el), times(xr, er));
                [l[0] - r[1], l[1] + r[0]]
            })
            .collect();
        fft(&mut y, &turns, true);
        for (o, y) in out[i * take..].iter_mut().zip(&y) {
            *o = [o[0] + y[0] as f32, o[1] + y[1] as f32];
        }
    }
    out
}

/// What a room answers to `f`, without `f` itself. A sound from one side is heard on the other as well, a little.
pub fn answer(f: &[Frame], r: &Room, seed: u64) -> Vec<Frame> {
    let crossed: Vec<Frame> = f.iter().map(|x| [0.8 * x[0] + 0.35 * x[1], 0.8 * x[1] + 0.35 * x[0]]).collect();
    fold(&crossed, &echo(r, seed).0)
}

impl Sound {
    /// Puts the sound into a room, whose answer is `level` dB louder than the sound itself. The tail stays.
    pub fn space(self, r: &Room, level: f64) -> Self {
        let wet = Sound(answer(&self.0, r, 5));
        self.add(&wet, 0.0, level)
    }
    /// Only the room. For echoes of a blow, for swells played backwards.
    pub fn only_space(self, r: &Room) -> Self {
        Sound(answer(&self.0, r, 5))
    }
    /// Echoes in time: `seconds` apart, each `drop` dB below the one before, to the other side each time.
    pub fn echoes(self, seconds: f64, count: u32, drop: f64) -> Self {
        let dry = self.clone();
        (1..=count).fold(self, |s, i| {
            let side = if i % 2 == 1 { 0.7 } else { -0.7 };
            s.add(&dry.clone().low_pass(7000.0 * amp(-1.5 * i as f64)).pan(side), seconds * i as f64, -drop * i as f64)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_is_what_the_long_way_gives() {
        let mut r = Rng::new(3);
        let mut noise = |n: usize| -> Vec<Frame> { (0..n).map(|_| [r.white() as f32, r.white() as f32]).collect() };
        let (f, e) = (noise(9000), noise(700));
        let y = fold(&f, &e);
        assert_eq!(y.len(), 9700);
        for i in [0usize, 1, 699, 700, 3397, 3398, 5000, 8999, 9600] {
            for c in 0..2 {
                let want: f64 =
                    (0..700).filter_map(|k| f.get(i.checked_sub(k)?).map(|x| x[c] as f64 * e[k][c] as f64)).sum();
                assert!((y[i][c] as f64 - want).abs() < 1e-3, "{i} {c}: {} {want}", y[i][c]);
            }
        }
    }

    #[test]
    fn rooms_die_away_in_their_time() {
        for (r, seconds) in [(ROOM, 0.55), (PLATE, 1.9), (CAVE, 4.2)] {
            let e = echo(&r, 5).low_pass(900.0);
            let level = |at: f64| {
                let a = frames(at);
                10.0 * (e.0[a..a + frames(0.05)].iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>()).log10()
            };
            let (a, b) = (seconds * 0.2, seconds * 0.6);
            let slope = (level(b) - level(a)) / (b - a);
            assert!((slope * seconds + 60.0).abs() < 8.0, "{seconds}: {}", slope * seconds);
        }
    }
}
