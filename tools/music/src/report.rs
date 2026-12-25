//! What can be said about a song without ears.
use crate::desk::Desk;
use crate::dsp::{Biquad, Frame, RATE, Sound, chain, db};
use crate::master::{level, loudness, true_peak};
use pf_engine::{RenderOptions, render_stems};
use pf_model::Project;
use std::fmt::Write as _;

/// Borders of the bands, in Hz.
const EDGES: [f64; 5] = [60.0, 150.0, 500.0, 2000.0, 6000.0];
pub const BANDS: &str = " <60  -150  -500   -2k   -6k   >6k";

/// Level of each band in dB, relative to the whole.
fn bands(f: &[Frame]) -> [f64; 6] {
    let mut out = [0.0f64; 6];
    for (b, o) in out.iter_mut().enumerate() {
        for c in 0..2 {
            let mut filters: Vec<Biquad> = vec![];
            if b > 0 {
                filters.extend([Biquad::pass(EDGES[b - 1], true); 2]);
            }
            if b < 5 {
                filters.extend([Biquad::pass(EDGES[b], false); 2]);
            }
            *o += f.iter().map(|x| chain(&mut filters, x[c] as f64).powi(2)).sum::<f64>();
        }
    }
    let all: f64 = f.iter().flatten().map(|x| (*x as f64).powi(2)).sum::<f64>().max(1e-12);
    out.map(|p| 10.0 * (p / all).max(1e-9).log10())
}

fn show(b: [f64; 6]) -> String {
    b.iter().map(|v| format!("{v:6.1}")).collect()
}

/// Difference against sum of the two sides: 0 is mono, 1 is as wide as two strangers.
fn width(f: &[Frame]) -> f64 {
    let (mut m, mut s) = (0.0f64, 0.0f64);
    for x in f {
        m += ((x[0] + x[1]) as f64).powi(2);
        s += ((x[0] - x[1]) as f64).powi(2);
    }
    (s / m.max(1e-12)).sqrt()
}

/// Names, first frames and lengths of the sections.
fn sections(p: &Project, frames: usize) -> Vec<(String, usize, usize, u32)> {
    let bars = p.song_bars().max(1) as usize;
    let at = |b: usize| frames * b / bars;
    let mut out = vec![];
    let mut bar = 0;
    for s in &p.song {
        let n = (s.bars * s.repeats) as usize;
        let scene = p.scenes.iter().find(|x| x.id == s.scene).map_or("?", |x| &*x.name);
        out.push((format!("{:?} {scene}", s.kind), at(bar), at(bar + n), s.bars * s.repeats));
        bar += n;
    }
    out
}

fn clock(frame: usize) -> String {
    let s = frame as f64 / RATE as f64;
    format!("{}:{:04.1}", (s / 60.0) as u32, s % 60.0)
}

/// Section by section, and at the seam.
pub fn song(p: &Project, f: &[Frame]) -> String {
    let mut o = String::new();
    let all = loudness(f);
    let _ = writeln!(o, "{:28} {:>7} {:>4} {:>6} {:>5} {BANDS}  width", "section", "start", "bars", "LUFS", "");
    for (name, a, b, bars) in sections(p, f.len()) {
        let x = &f[a..b.max(a + 1).min(f.len())];
        let l = level(x);
        let _ = writeln!(
            o,
            "{name:28} {:>7} {bars:>4} {l:6.1} {:+5.1} {}  {:.2}",
            clock(a),
            l - all,
            show(bands(x)),
            width(x)
        );
    }
    let _ = writeln!(
        o,
        "{:28} {:>7} {:>4} {all:6.1} {:>5} {}  {:.2}",
        "whole loop",
        clock(f.len()),
        p.song_bars(),
        "",
        show(bands(f)),
        width(f)
    );
    // At the seam: the step from the last sample to the first, against steps nearby.
    let n = f.len();
    let step = |i: usize| (0..2).map(|c| (f[(i + 1) % n][c] - f[i % n][c]).abs()).fold(0.0, f32::max) as f64;
    let near = (n - 480..n + 480).filter(|i| *i != n - 1).map(step).fold(0.0, f64::max);
    let jump = step(n - 1);
    let (before, after) = (level(&f[n - RATE as usize..]), level(&f[..RATE as usize]));
    let verdict = if jump <= near * 1.5 + 1e-4 { "clean" } else { "CLICK" };
    let _ = writeln!(
        o,
        "seam: {verdict} (step {jump:.4}, largest nearby {near:.4}); last second {before:.1} LUFS, first second {after:.1} LUFS"
    );
    let _ = writeln!(o, "true peak {:.2} dBTP", true_peak(f));
    o
}

/// One line per part of the mix: how loud it is as a whole and in each section, and where its energy lies.
fn lines(p: &Project, title: &str, parts: &[(String, Vec<Frame>)]) -> String {
    let mut out = format!("{title:18} {:>6} {BANDS}  width  LUFS in each section\n", "LUFS");
    for (name, f) in parts {
        let l = loudness(f);
        if l < -90.0 {
            let _ = writeln!(out, "{name:18} silent");
            continue;
        }
        let _ = write!(out, "{name:18} {l:6.1} {}  {:.2}  ", show(bands(f)), width(f));
        for (_, a, b, _) in sections(p, f.len()) {
            let v = level(&f[a..b.min(f.len())]);
            let _ = if v < -60.0 { write!(out, "    .") } else { write!(out, "{v:5.0}") };
        }
        out.push('\n');
    }
    out
}

/// One sound: seconds, peak in dB, loudness of its loudest 400 ms, bands and width.
pub fn sound(s: &Sound) -> String {
    let f = &s.0;
    let span = (RATE as usize * 2 / 5).min(f.len().max(1));
    let loud = f.chunks(span / 4 + 1).enumerate().map(|(i, _)| i * (span / 4 + 1)).filter(|i| i + span <= f.len());
    // Silence around it, so that a short sound can be measured too.
    let one = |i: usize| level(&[&f[i..i + span], &vec![[0.0; 2]; RATE as usize * 2 / 5 - span]].concat());
    let best = loud.map(one).fold(-99.0, f64::max);
    format!("{:6.2} {:6.1} {best:6.1} {}  {:.2}", s.seconds(), db(s.peak()), show(bands(f)), width(f))
}

/// The groups and rooms of the desk, as they go into the sum.
pub fn groups(p: &Project, parts: &[(String, Vec<Frame>)]) -> String {
    lines(p, "group", parts)
}

/// Every track by itself, behind its own chain and before its group.
pub fn tracks(p: &Project, d: &Desk) -> Result<String, String> {
    let names = p.tracks.iter().map(|t| t.name.clone()).chain(["(reverb)".into(), "(delay)".into()]);
    let mut parts: Vec<(String, Vec<Frame>)> = names.map(|n| (n, vec![])).collect();
    let o = RenderOptions { rate: RATE, tail_seconds: 0.0, ..Default::default() };
    render_stems(
        p,
        &o,
        |_| true,
        |piece| {
            for ((_, v), t) in parts.iter_mut().zip(piece.tracks.iter().chain(piece.returns)) {
                v.extend_from_slice(t);
            }
            true
        },
    );
    for (t, x) in p.tracks.iter().zip(&mut parts) {
        x.1 = d.chained(p, t, std::mem::take(&mut x.1));
    }
    Ok(lines(p, "track", &parts))
}

pub fn limiter(l: &crate::master::Limited, gain: f64) -> String {
    format!(
        "last gain {gain:+.1} dB; limiter at most {:.1} dB, over 1 dB {:.1} % of the time, over 3 dB {:.1} %\n",
        l.worst_db,
        l.over_1 * 100.0,
        l.over_3 * 100.0
    )
}
