//! From a rendered song to a loop with one loudness: what rings on after the last bar moves to the first, then gain
//! and a limiter. Everything here treats the song as a circle, so that the seam is like any other place.
use crate::dsp::{Biquad, chain, db};
pub use crate::dsp::{Frame, RATE};
use std::collections::VecDeque;
use std::ops::Range;

/// Adds everything after `music` frames to the beginning.
pub fn wrap(mut f: Vec<Frame>, music: usize) -> Vec<Frame> {
    let tail = f.split_off(music.min(f.len()));
    for (i, t) in tail.iter().enumerate() {
        let n = f.len().max(1);
        let x = &mut f[i % n];
        *x = [x[0] + t[0], x[1] + t[1]];
    }
    f
}

/// Cuts everything after `music` frames. The last moment fades, in case something still rings.
pub fn end(mut f: Vec<Frame>, music: usize) -> Vec<Frame> {
    const FADE: usize = RATE as usize / 5;
    f.resize(music, [0.0; 2]);
    let from = music.saturating_sub(FADE);
    for (i, x) in f[from..].iter_mut().enumerate() {
        let g = (0.5 + 0.5 * (std::f64::consts::PI * (i + 1) as f64 / FADE as f64).cos()) as f32;
        *x = [x[0] * g, x[1] * g];
    }
    f
}

/// The two filters of ITU-R BS.1770-4, for 48 kHz.
fn weighting() -> [Biquad; 2] {
    [
        Biquad::new([1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585]),
        Biquad::new([1.0, -2.0, 1.0], [-1.99004745483398, 0.99007225036621]),
    ]
}

/// Mean square of the weighted signal in steps of 100 ms.
fn weighted(f: &[Frame]) -> Vec<f64> {
    let step = RATE as usize / 10;
    let mut out = vec![0.0; f.len() / step];
    for c in 0..2 {
        let mut w = weighting();
        // The end of the loop comes before its beginning.
        for x in &f[f.len() - f.len().min(RATE as usize)..] {
            chain(&mut w, x[c] as f64);
        }
        for (i, x) in f.iter().enumerate() {
            let y = chain(&mut w, x[c] as f64);
            if let Some(o) = out.get_mut(i / step) {
                *o += y * y / step as f64;
            }
        }
    }
    out
}

fn lufs(power: f64) -> f64 {
    -0.691 + 10.0 * power.max(1e-12).log10()
}

/// Integrated loudness of a loop in LUFS, with both gates of the standard.
pub fn loudness(f: &[Frame]) -> f64 {
    let p = weighted(f);
    if p.len() < 4 {
        return -120.0;
    }
    let blocks: Vec<f64> = (0..p.len()).map(|i| (0..4).map(|k| p[(i + k) % p.len()]).sum::<f64>() / 4.0).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let loud: Vec<f64> = blocks.into_iter().filter(|b| lufs(*b) > -70.0).collect();
    let gate = lufs(mean(&loud)) - 10.0;
    let loud: Vec<f64> = loud.into_iter().filter(|b| lufs(*b) > gate).collect();
    lufs(mean(&loud))
}

/// Loudness of a stretch, without gates: how a section compares with the others.
pub fn level(f: &[Frame]) -> f64 {
    let p = weighted(f);
    lufs(p.iter().sum::<f64>() / p.len().max(1) as f64)
}

/// Three points between each pair of samples, by a filter of 16 samples.
struct Between([[f32; 16]; 3]);

impl Between {
    fn new() -> Self {
        let mut t = [[0.0; 16]; 3];
        for (k, row) in t.iter_mut().enumerate() {
            let at = (k + 1) as f64 / 4.0;
            let mut sum = 0.0;
            for (i, v) in row.iter_mut().enumerate() {
                let x = i as f64 - 7.0 - at;
                let pi = std::f64::consts::PI;
                let sinc = (pi * x).sin() / (pi * x);
                let window = (pi * x / 16.0).cos().powi(2);
                *v = (sinc * window) as f32;
                sum += *v;
            }
            row.iter_mut().for_each(|v| *v /= sum);
        }
        Self(t)
    }
    /// The highest value from sample `i` up to the next one, over both channels.
    fn peak(&self, f: &[Frame], i: usize) -> f32 {
        let n = f.len();
        let mut m = f[i][0].abs().max(f[i][1].abs());
        for row in &self.0 {
            let mut y = [0.0f32; 2];
            for (k, c) in row.iter().enumerate() {
                let x = f[(i + n + k - 7) % n];
                y = [y[0] + x[0] * c, y[1] + x[1] * c];
            }
            m = m.max(y[0].abs()).max(y[1].abs());
        }
        m
    }
}

/// Highest level between the samples, in dBTP.
pub fn true_peak(f: &[Frame]) -> f64 {
    let t = Between::new();
    db((0..f.len()).map(|i| t.peak(f, i)).fold(0.0, f32::max) as f64)
}

/// How far the limiter looks ahead and back, in frames: 3 ms.
const REACH: usize = 144;
const RELEASE: f64 = 0.09;

/// What the limiter did.
pub struct Limited {
    pub worst_db: f64,
    /// Shares of the time with more than 1 dB and more than 3 dB.
    pub over_1: f64,
    pub over_3: f64,
}

/// Turns down what would pass `ceiling` (in dBTP).
fn limit(f: &mut [Frame], peaks: &[f32], gain: f32, ceiling: f64) -> Limited {
    let n = f.len();
    let top = 10f64.powf(ceiling / 20.0) as f32;
    let want: Vec<f32> = peaks.iter().map(|p| (top / (p * gain).max(1e-9)).min(1.0)).collect();
    // The lowest of all wishes within reach.
    let mut low = vec![1.0f32; n];
    let mut q: VecDeque<usize> = VecDeque::new();
    for i in 0..n + 2 * REACH {
        let v = want[i % n];
        while q.back().is_some_and(|j| want[j % n] >= v) {
            q.pop_back();
        }
        q.push_back(i);
        while q.front().is_some_and(|j| j + 2 * REACH < i) {
            q.pop_front();
        }
        if i >= 2 * REACH {
            low[(i - REACH) % n] = q.front().map_or(1.0, |j| want[j % n]);
        }
    }
    // Back up slowly. Two rounds, because the end of the loop reaches into its beginning.
    let up = (1.0 - (-1.0 / (RELEASE * RATE as f64)).exp()) as f32;
    let mut g = 1.0f32;
    for i in 0..2 * n {
        g = low[i % n].min(g + (1.0 - g) * up);
        if i >= n {
            low[i - n] = g;
        }
    }
    // A mean over the reach rounds the corners and never passes a wish.
    let w = 2 * REACH + 1;
    let mut sum: f64 = (0..w).map(|k| low[(n + k - REACH) % n] as f64).sum();
    let (mut worst, mut o1, mut o3) = (1.0f64, 0usize, 0usize);
    for i in 0..n {
        let g = sum / w as f64;
        f[i] = [f[i][0] * gain * g as f32, f[i][1] * gain * g as f32];
        sum += low[(i + REACH + 1) % n] as f64 - low[(i + n - REACH) % n] as f64;
        worst = worst.min(g);
        o1 += usize::from(g < 0.891);
        o3 += usize::from(g < 0.708);
    }
    Limited { worst_db: -db(worst), over_1: o1 as f64 / n as f64, over_3: o3 as f64 / n as f64 }
}

/// Brings a loop to `target` LUFS with no peak above `ceiling` dBTP. If `loud` is given, only these frames count.
pub fn master(f: &[Frame], loud: Option<Range<usize>>, target: f64, ceiling: f64) -> (Vec<Frame>, Limited, f64) {
    let t = Between::new();
    let peaks: Vec<f32> = (0..f.len()).map(|i| t.peak(f, i)).collect();
    let loud = loud.unwrap_or(0..f.len());
    let mut gain = target - loudness(&f[loud.clone()]);
    let mut out = (vec![], Limited { worst_db: 0.0, over_1: 0.0, over_3: 0.0 });
    for _ in 0..4 {
        let mut x = f.to_vec();
        // The mean of the gains lets a peak slip through by a few hundredths of a dB.
        let l = limit(&mut x, &peaks, 10f64.powf(gain / 20.0) as f32, ceiling - 0.05);
        let miss = target - loudness(&x[loud.clone()]);
        out = (x, l);
        if miss.abs() < 0.05 {
            break;
        }
        gain += miss;
    }
    (out.0, out.1, gain)
}

/// 24-bit stereo WAV.
pub fn wav(f: &[Frame], rate: u32) -> Vec<u8> {
    let bytes = f.len() as u32 * 6;
    let mut o = Vec::with_capacity(bytes as usize + 44);
    o.extend(b"RIFF");
    o.extend((36 + bytes).to_le_bytes());
    o.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    o.extend(rate.to_le_bytes());
    o.extend((rate * 6).to_le_bytes());
    o.extend(b"\x06\0\x18\0data");
    o.extend(bytes.to_le_bytes());
    for x in f.iter().flatten() {
        let v = (x.clamp(-1.0, 1.0) as f64 * 8_388_607.0).round() as i32;
        o.extend(&v.to_le_bytes()[..3]);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(hz: f64, amp: f64, seconds: f64) -> Vec<Frame> {
        let n = (seconds * RATE as f64) as usize;
        (0..n).map(|i| [(amp * (std::f64::consts::TAU * hz * i as f64 / RATE as f64).sin()) as f32; 2]).collect()
    }

    #[test]
    fn loudness_of_the_standard() {
        // BS.1770: a full-scale sine of 997 Hz in one channel is -3.01 LUFS, so in both 0.0.
        assert!((loudness(&sine(997.0, 1.0, 5.0)) - 0.0).abs() < 0.05);
        assert!((loudness(&sine(997.0, 0.1, 5.0)) + 20.0).abs() < 0.05);
    }

    #[test]
    fn peaks_between_samples() {
        // A quarter of the rate, 45 degrees off: samples at 0.707, the wave at 1.
        let f: Vec<Frame> = (0..4800)
            .map(|i| [(std::f64::consts::FRAC_PI_4 + std::f64::consts::FRAC_PI_2 * i as f64).sin() as f32; 2])
            .collect();
        assert!(true_peak(&f).abs() < 0.1, "{}", true_peak(&f));
    }

    #[test]
    fn a_tail_goes_to_the_front() {
        assert_eq!(wrap(vec![[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]], 2), [[6.0, 8.0], [3.0, 4.0]]);
    }

    #[test]
    fn the_limiter_holds_its_ceiling_around_the_seam() {
        let mut f = sine(220.0, 0.2, 4.0);
        let n = f.len();
        for i in 0..200 {
            f[(n - 100 + i) % n] = [0.9 * if i % 40 < 20 { 1.0 } else { -1.0 }; 2];
        }
        let (x, l, _) = master(&f, None, -14.0, -1.5);
        assert!((loudness(&x) + 14.0).abs() < 0.2, "{}", loudness(&x));
        assert!(true_peak(&x) < -1.45, "{}", true_peak(&x));
        assert!(l.worst_db > 3.0 && l.over_3 < 0.05);
    }
}
