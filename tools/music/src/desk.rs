//! The mixing desk behind Pulsefern. Pulsefern plays every track and hands them over one by one. Here they come together
//! in six groups, each with its own overdrive and compressor, in three rooms, and with everything but the drums making
//! way for the kick. Then the sum. The song is a circle for all of it: the end is what comes before the beginning. Only the
//! music of a film has an end, see `Film`.
use crate::dsp::{Biquad, Frame, RATE, Shape, Sound, Squash, amp, chain, db, envelope, frames, rise, shape};
use crate::master::{Limited, end, level, loudness, master, wrap};
use crate::space::{CAVE, PLATE, ROOM, Room, answer};
use pf_engine::{RenderOptions, render_stems};
use pf_model::{InstrumentKind, Project, Track, TrackId, strip};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A group of tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bus {
    /// The kick alone. Everything else makes way for it.
    Kick,
    Drums,
    Bass,
    Synth,
    /// The robot, the chainsaw, blows, risers: what sits on top.
    Voice,
    /// Blows, risers and noises, where the robot needs a group of its own.
    Effects,
}
pub const BUSES: [Bus; 6] = [Bus::Kick, Bus::Drums, Bus::Bass, Bus::Synth, Bus::Voice, Bus::Effects];

/// Settings of a group, all in dB, Hz and seconds.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub gain: f64,
    /// Overdrive. Lifts what is quiet by up to this much and leaves the peaks where they are: 0 is off, 3 is warm, 9 is dirt.
    pub drive: f64,
    pub shape: Shape,
    /// How much the compressor takes off the loud passages: 2 to 4 for glue, 0 is off.
    pub glue: f64,
    /// How far the kick pushes this group down, and how long until it is back.
    pub duck: f64,
    pub back: f64,
    /// Nothing below this passes.
    pub low_cut: f64,
    /// Below this both sides are the same.
    pub mono_below: f64,
    /// 1 leaves it, 1.5 is wider. Only above `mono_below`.
    pub width: f64,
    /// Everything above 6 kHz by this many dB.
    pub air: f64,
}

/// The rooms, how loud they answer in the sum, and how far the kick pushes them down.
#[derive(Clone, Copy, Debug)]
pub struct Rooms {
    pub room: f64,
    pub plate: f64,
    pub cave: f64,
    /// Pulsefern's own reverb and delay.
    pub returns: f64,
    pub duck: f64,
    pub back: f64,
}

/// The sum of everything.
#[derive(Clone, Copy, Debug)]
pub struct Sum {
    pub glue: f64,
    /// Overdrive of the whole, see `Strip::drive`.
    pub drive: f64,
    /// How many dB of the highest peaks are cut before the limiter.
    pub clip: f64,
    /// Everything below 100 Hz and above 6 kHz by this many dB.
    pub lows: f64,
    pub highs: f64,
}

/// For music that is played once, to a film: it begins and ends, and what rings on after the last bar is cut.
#[derive(Clone, Copy, Debug)]
pub struct Film {
    /// The bars whose loudness counts, the first and the last, counted from 1.
    pub loud: (u32, u32),
    /// The highest true peak in dB.
    pub ceiling: f64,
    /// From one place to another, in bars counted from 1, nothing sounds but the voice: no tail, no room.
    pub hush: &'static [(f64, f64)],
    /// Room for the sounds of the picture: from one place to another, in bars, a valley around so many Hz, its Q and its depth
    /// in dB. The kick and the voice keep theirs, and the drums give only two thirds, or the snare has no crack.
    pub shade: &'static [(f64, f64, f64, f64, f64)],
}

/// A chain of our own for one track. It gets all that the track plays in the song, and the length of a step in seconds.
pub type Chain = fn(Sound, f64) -> Sound;

/// What a song sets on the desk.
#[derive(Clone)]
pub struct Desk {
    pub strips: [Strip; 6],
    pub rooms: Rooms,
    pub sum: Sum,
    /// Per track its group and what it sends to the room, the plate and the cave, in dB.
    pub lanes: BTreeMap<TrackId, (Option<Bus>, [Option<f64>; 3])>,
    /// Tracks with a chain of their own, see `Part::through`.
    pub chains: BTreeMap<TrackId, Chain>,
    /// Not a loop but the music of a film.
    pub film: Option<Film>,
}

impl Default for Desk {
    fn default() -> Self {
        let plain = Strip {
            gain: 0.0,
            drive: 0.0,
            shape: Shape::Tanh,
            glue: 0.0,
            duck: 0.0,
            back: 0.16,
            low_cut: 24.0,
            mono_below: 0.0,
            width: 1.0,
            air: 0.0,
        };
        Self {
            strips: [
                Strip { drive: 1.5, mono_below: 24_000.0, ..plain },
                Strip { drive: 3.0, glue: 3.0, duck: 1.0, back: 0.08, low_cut: 90.0, mono_below: 200.0, ..plain },
                Strip { drive: 3.0, glue: 2.0, duck: 9.0, mono_below: 130.0, ..plain },
                Strip { drive: 1.5, glue: 2.0, duck: 4.0, low_cut: 130.0, mono_below: 250.0, width: 1.2, ..plain },
                Strip { drive: 1.5, glue: 2.0, duck: 2.0, low_cut: 90.0, mono_below: 200.0, ..plain },
                Strip { drive: 1.5, glue: 2.0, duck: 2.0, low_cut: 28.0, mono_below: 200.0, ..plain },
            ],
            rooms: Rooms { room: 0.0, plate: 0.0, cave: 0.0, returns: 0.0, duck: 6.0, back: 0.22 },
            sum: Sum { glue: 1.5, drive: 1.0, clip: 2.0, lows: 0.0, highs: 0.0 },
            lanes: BTreeMap::new(),
            chains: BTreeMap::new(),
            film: None,
        }
    }
}

impl Desk {
    pub fn strip(&mut self, b: Bus) -> &mut Strip {
        &mut self.strips[b as usize]
    }
    fn bus(&self, p: &Project, track: usize) -> Bus {
        let t = &p.tracks[track];
        self.lanes.get(&t.id).and_then(|l| l.0).unwrap_or(match t.instrument.kind {
            _ if t.name.starts_with("Kick") => Bus::Kick,
            InstrumentKind::Drum => Bus::Drums,
            InstrumentKind::Bass => Bus::Bass,
            InstrumentKind::Sampler => Bus::Voice,
            _ => Bus::Synth,
        })
    }
    /// The track behind its own chain, if it has one. The fader comes after the chain, so it does not change the overdrive.
    pub fn chained(&self, p: &Project, t: &Track, mut x: Vec<Frame>) -> Vec<Frame> {
        let Some(chain) = self.chains.get(&t.id) else { return x };
        let (n, fader) = (x.len(), amp(t.strip[strip::VOLUME] as f64) as f32);
        x.iter_mut().flatten().for_each(|v| *v /= fader);
        x = chain(Sound(x), 15.0 / p.tempo.bpm()).0;
        x.resize(n, [0.0; 2]);
        x.iter_mut().flatten().for_each(|v| *v *= fader);
        x
    }
}

/// The groups, one after the other, for the report.
pub struct Mixed {
    pub sum: Vec<Frame>,
    pub groups: Vec<(String, Vec<Frame>)>,
    /// Every group with its rooms. Together they are the sum before it was mastered.
    pub stems: Vec<(String, Vec<Frame>)>,
    pub limited: Limited,
    pub gain: f64,
    pub notes: String,
}

/// How far everything makes way for the kick, frame by frame: 0 not at all, 1 fully. `hits` are the kicks with their force.
fn way(hits: &[(usize, f64)], n: usize, back: f64) -> Vec<f32> {
    // Down in 2 ms and there when the kick begins. It stays down for a third of the time and comes back in a curve.
    let (before, hold, up) = (frames(0.002), frames(back / 3.0), frames(back * 2.0 / 3.0).max(1));
    let mut w = vec![0.0f32; n];
    for (at, force) in hits {
        for i in 0..before + hold + up {
            let x = if i < before {
                rise(i as f64, before as f64)
            } else {
                1.0 - rise((i as f64 - (before + hold) as f64).max(0.0), up as f64)
            };
            let k = (at + n * 2 + i - before) % n;
            w[k] = w[k].max((x * force) as f32);
        }
    }
    w
}

/// Runs `f` over the frames, after it has heard the last two seconds: they come before the beginning.
fn around(x: &mut [Frame], mut f: impl FnMut([f64; 2]) -> [f64; 2]) {
    let n = x.len();
    for v in &x[n - n.min(2 * RATE as usize)..] {
        f(v.map(|v| v as f64));
    }
    for x in x.iter_mut() {
        *x = f(x.map(|v| v as f64)).map(|v| v as f32);
    }
}

/// Overdrive that keeps the peaks where they are and lifts everything quiet by `by` dB.
fn drive(x: &mut Vec<Frame>, by: f64, s: Shape) {
    let peak = x.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs())) as f64;
    if by <= 0.0 || peak < 1e-6 {
        return;
    }
    let top = |g: f64| (s.at(g) - s.at(0.0)).abs().max((s.at(-g) - s.at(0.0)).abs());
    let slope = (s.at(1e-4) - s.at(-1e-4)) / 2e-4;
    let (mut lo, mut hi) = (0.01f64, 100.0f64);
    for _ in 0..40 {
        let g = (lo * hi).sqrt();
        if db(g * slope / top(g)) < by { lo = g } else { hi = g }
    }
    let out = (peak / top(lo)) as f32;
    *x = shape(x, s, lo / peak, true).into_iter().map(|v| [v[0] * out, v[1] * out]).collect();
}

/// The threshold at which `s` takes `by` dB off the loud passages.
fn glue(x: &mut [Frame], by: f64, ratio: f64, attack: f64, release: f64) -> f64 {
    if by <= 0.0 {
        return 0.0;
    }
    let loud = envelope(x, true);
    let mut sorted: Vec<f32> = loud.iter().step_by(97).copied().filter(|l| *l > -70.0).collect();
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.sort_by(f32::total_cmp);
    let high = sorted[sorted.len() * 9 / 10] as f64;
    let s = Squash { threshold: high - by / (1.0 - 1.0 / ratio), ratio, attack, release };
    let g = s.gains(&loud, true);
    for (x, g) in x.iter_mut().zip(&g) {
        let g = amp(*g as f64 + by * 0.6) as f32;
        *x = [x[0] * g, x[1] * g];
    }
    -g.iter().fold(0.0f32, |a, g| a.min(*g)) as f64
}

fn run_strip(x: &mut Vec<Frame>, s: &Strip, hits: &[(usize, f64)]) -> f64 {
    let mut cut = [[Biquad::pass_q(s.low_cut, 0.541, true), Biquad::pass_q(s.low_cut, 1.307, true)]; 2];
    around(x, |v| [chain(&mut cut[0], v[0]), chain(&mut cut[1], v[1])]);
    drive(x, s.drive, s.shape);
    let taken = glue(x, s.glue, 4.0, 0.025, 0.09);
    let below = s.mono_below.clamp(1.0, 23_000.0);
    let mut side = [Biquad::pass(below, true); 2];
    let mut air = [Biquad::shelf(6000.0, s.air, true); 2];
    let (g, wide) = (amp(s.gain), if s.mono_below >= 20_000.0 { 0.0 } else { s.width });
    around(x, |v| {
        let mid = (v[0] + v[1]) / 2.0;
        let mut apart = (v[0] - v[1]) / 2.0 * wide;
        if s.mono_below > 0.0 {
            apart = chain(&mut side, apart);
        }
        [air[0].run((mid + apart) * g), air[1].run((mid - apart) * g)]
    });
    if s.duck > 0.0 {
        let way = way(hits, x.len(), s.back);
        for (x, w) in x.iter_mut().zip(way) {
            let g = amp(-s.duck * w as f64) as f32;
            *x = [x[0] * g, x[1] * g];
        }
    }
    taken
}

/// Cuts the highest peaks round, `by` dB of them. Two per mille of the time may lie above that line already.
fn clip(x: &mut [Frame], by: f64) {
    if by <= 0.0 {
        return;
    }
    let mut peaks: Vec<f32> = x.chunks(480).map(|c| c.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()))).collect();
    peaks.sort_by(f32::total_cmp);
    let line = peaks[peaks.len() * 99 / 100] as f64 * amp(-by);
    // Straight up to 0.7 of the line, then round, and never above it.
    let bend = |v: f32| {
        let (a, s) = ((v.abs() as f64) / line, v.signum());
        if a <= 0.7 { v } else { s * (line * (0.7 + 0.3 * ((a - 0.7) / 0.3).tanh())) as f32 }
    };
    x.iter_mut().flatten().for_each(|v| *v = bend(*v));
}

/// Plays the project and mixes it. `part` are bars, as in `RenderOptions`. A whole song becomes a loop.
pub fn mix(
    p: &Project,
    d: &Desk,
    part: Option<(u32, u32)>,
    tail: f32,
    lufs: f64,
    ceiling: f64,
) -> Result<Mixed, String> {
    const ROOMS: [(&str, &Room, u64); 3] = [("room", &ROOM, 11), ("plate", &PLATE, 12), ("cave", &CAVE, 13)];
    let o = RenderOptions { rate: RATE, tail_seconds: tail, part, ..Default::default() };
    let to: Vec<Bus> = (0..p.tracks.len()).map(|i| d.bus(p, i)).collect();
    let sends: Vec<[Option<f32>; 3]> = p
        .tracks
        .iter()
        .map(|t| d.lanes.get(&t.id).map_or([None; 3], |l| l.1.map(|v| v.map(|v| amp(v) as f32))))
        .collect();
    const N: usize = BUSES.len();
    // The groups, the rooms of each group, Pulsefern's returns.
    const RETURNS: usize = N + N * ROOMS.len();
    let mut f: Vec<Vec<Frame>> = vec![vec![]; RETURNS + 1];
    let add = |to: &mut Vec<Frame>, at: usize, x: &[Frame], g: f32| {
        to.resize(to.len().max(at + x.len()), [0.0; 2]);
        for (o, x) in to[at..].iter_mut().zip(x) {
            *o = [o[0] + x[0] * g, o[1] + x[1] * g];
        }
    };
    // From a track to its group and its rooms.
    let send = |f: &mut [Vec<Frame>], i: usize, at: usize, x: &[Frame]| {
        add(&mut f[to[i] as usize], at, x, 1.0);
        for (k, g) in sends[i].iter().enumerate() {
            if let Some(g) = g {
                add(&mut f[N + to[i] as usize * ROOMS.len() + k], at, x, *g);
            }
        }
    };
    // Tracks with a chain of their own wait here until they are complete.
    let mut own: Vec<Option<Vec<Frame>>> =
        p.tracks.iter().map(|t| d.chains.contains_key(&t.id).then(Vec::new)).collect();
    let mut at = 0;
    let summary = render_stems(
        p,
        &o,
        |_| true,
        |piece| {
            for (i, x) in piece.tracks.iter().enumerate() {
                match &mut own[i] {
                    Some(own) => own.extend_from_slice(x),
                    None => send(&mut f, i, at, x),
                }
            }
            for x in piece.returns {
                add(&mut f[RETURNS], at, x, 1.0);
            }
            at += piece.mix.len();
            f.iter_mut().for_each(|v| v.resize(at, [0.0; 2]));
            true
        },
    )
    .ok_or("stopped")?;
    if summary.dropped + summary.faults > 0 {
        return Err(format!("{} notes were dropped, {} channels reset", summary.dropped, summary.faults));
    }
    std::thread::scope(|s| {
        for (x, t) in own.iter_mut().zip(&p.tracks) {
            s.spawn(move || *x = x.take().map(|x| d.chained(p, t, x)));
        }
    });
    own.iter().enumerate().for_each(|(i, x)| x.iter().for_each(|x| send(&mut f, i, 0, x)));
    let music = summary.music_frames as usize;
    let mut notes = String::new();
    let rings = f
        .iter()
        .flat_map(|v| &v[v.len() - v.len().min(RATE as usize / 2)..])
        .flatten()
        .fold(0.0f32, |a, v| a.max(v.abs()));
    if rings > 0.003 {
        let _ = writeln!(notes, "WARNING: something still rings {tail} seconds after the last bar ({rings:.3})");
    }
    // Every start of a kick, with its force. On a drum machine only its lane K counts.
    let kicks: Vec<(usize, f64)> = summary
        .trace
        .iter()
        .filter(|e| to[e.track as usize] == Bus::Kick && (e.sample as usize) < music)
        .filter(|e| {
            p.tracks[e.track as usize].instrument.kind != InstrumentKind::Drum || e.on.is_some_and(|n| n.0 == 0)
        })
        .filter_map(|e| e.on.map(|n| (e.sample as usize, (n.1 as f64 / 100.0).min(1.0))))
        .collect();
    let whole = part.is_none();
    let close = |v: Vec<Frame>| match (whole, d.film) {
        (true, None) => wrap(v, music),
        (true, Some(_)) => end(v, music),
        _ => v,
    };
    let len = if whole { music } else { f[0].len() };
    let mut taken = [0.0f64; N];
    let (groups, rooms) = f.split_at_mut(N);
    std::thread::scope(|s| {
        for ((x, set), t) in groups.iter_mut().zip(&d.strips).zip(&mut taken) {
            let (kicks, close) = (&kicks, &close);
            s.spawn(move || {
                *x = close(std::mem::take(x));
                if x.iter().flatten().any(|v| *v != 0.0) {
                    *t = run_strip(x, set, kicks);
                }
            });
        }
        let set = &d.rooms;
        let levels = [set.room, set.plate, set.cave];
        for (i, x) in rooms.iter_mut().enumerate() {
            let (kicks, close) = (&kicks, &close);
            s.spawn(move || {
                let sent = std::mem::take(x);
                let room = (i < N * ROOMS.len()).then_some(i % ROOMS.len());
                let mut y = match room.map(|k| ROOMS[k]) {
                    _ if sent.iter().flatten().all(|v| *v == 0.0) => vec![[0.0; 2]; len],
                    Some((_, r, seed)) => close(answer(&sent, r, seed)),
                    None => close(sent),
                };
                y.resize(len, [0.0; 2]);
                let g = amp(room.map_or(set.returns, |k| levels[k]));
                for (v, w) in y.iter_mut().zip(way(kicks, len, set.back)) {
                    let g = (g * amp(-set.duck * w as f64)) as f32;
                    *v = [v[0] * g, v[1] * g];
                }
                *x = y;
            });
        }
    });
    let bar = music / p.song_bars().max(1) as usize;
    let film = d.film.filter(|_| whole);
    let rooms = |b: usize| (0..ROOMS.len()).map(move |k| N + b * ROOMS.len() + k);
    let speaks = |i: usize| i == Bus::Voice as usize || rooms(Bus::Voice as usize).any(|k| k == i);
    for (from, to) in film.map_or(&[][..], |f| f.hush) {
        let [from, to] = [from, to].map(|x| ((x - 1.0) * bar as f64) as usize);
        // Down within eight milliseconds, and up again just before the next blow.
        let (down, up) = (384, 48);
        for (_, v) in f.iter_mut().enumerate().filter(|(i, _)| !speaks(*i)) {
            for (k, x) in v.iter_mut().enumerate().take(to).skip(from - down) {
                let g = (from.saturating_sub(k) as f32 / down as f32).max(1.0 - (to - k) as f32 / up as f32);
                *x = x.map(|x| x * g.max(0.0));
            }
        }
    }
    for (from, to, hz, q, by) in film.map_or(&[][..], |f| f.shade) {
        let [from, to] = [from, to].map(|x| (((x - 1.0) * bar as f64) as usize).min(len));
        // In and out within 20 ms. The filter has heard half a second when it comes in.
        let fade = frames(0.02) as f64;
        for (i, v) in f.iter_mut().enumerate().filter(|(i, _)| !speaks(*i) && *i != Bus::Kick as usize) {
            let share = if i == Bus::Drums as usize { 0.67 } else { 1.0 };
            let mut set = [Biquad::peak(*hz, *q, by * share); 2];
            for (k, x) in v.iter_mut().enumerate().take(to).skip(from.saturating_sub(RATE as usize / 2)) {
                let y = [set[0].run(x[0] as f64), set[1].run(x[1] as f64)];
                let w = rise(k as f64 - from as f64, fade) * rise((to - k) as f64, fade);
                *x = [0, 1].map(|c| x[c] + (w * (y[c] - x[c] as f64)) as f32);
            }
        }
    }
    let mut sum = vec![[0.0f32; 2]; len];
    f.iter().for_each(|v| add(&mut sum, 0, v, 1.0));
    let raw = loudness(&sum);
    let s = &d.sum;
    let mut tone =
        [[Biquad::pass(24.0, true), Biquad::shelf(100.0, s.lows, false), Biquad::shelf(6000.0, s.highs, true)]; 2];
    around(&mut sum, |v| [chain(&mut tone[0], v[0]), chain(&mut tone[1], v[1])]);
    let sum_taken = glue(&mut sum, s.glue, 2.0, 0.03, 0.12);
    drive(&mut sum, s.drive, Shape::Tanh);
    clip(&mut sum, s.clip);
    let loud = film.map(|f| (f.loud.0 as usize - 1) * bar..f.loud.1 as usize * bar);
    let (sum, limited, gain) = master(&sum, loud, lufs, d.film.map_or(ceiling, |f| f.ceiling));
    let _ = write!(notes, "raw sum {raw:.1} LUFS; compressors take at most");
    for (b, t) in BUSES.iter().zip(taken) {
        let _ = write!(notes, " {b:?} {t:.1},");
    }
    let _ = writeln!(notes, " sum {sum_taken:.1} dB; {} kicks", kicks.len());
    let peak = sum.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs())) as f64;
    let _ = writeln!(notes, "peak to loudness {:.1} dB", db(peak) - level(&sum));
    let together = |parts: &[usize]| {
        parts.iter().fold(vec![[0.0; 2]; len], |mut s, i| {
            add(&mut s, 0, &f[*i], 1.0);
            s
        })
    };
    let stem = |name: &str, buses: &[Bus]| {
        let parts: Vec<usize> =
            buses.iter().flat_map(|b| [*b as usize].into_iter().chain(rooms(*b as usize))).collect();
        (name.to_string(), together(&parts))
    };
    let stems = vec![
        stem("drums", &[Bus::Kick, Bus::Drums]),
        stem("bass", &[Bus::Bass]),
        stem("music", &[Bus::Synth]),
        stem("voice", &[Bus::Voice]),
        stem("effects", &[Bus::Effects]),
        ("returns".into(), together(&[RETURNS])),
    ];
    let mut groups: Vec<(String, Vec<Frame>)> = vec![];
    for (k, r) in ROOMS.iter().enumerate() {
        let parts: Vec<usize> = (0..N).map(|b| N + b * ROOMS.len() + k).collect();
        groups.push((format!("({})", r.0), together(&parts)));
    }
    let returns = f.pop().unwrap_or_default();
    f.truncate(N);
    let buses = BUSES.iter().map(|b| format!("{b:?}")).zip(f);
    let groups = buses.chain(groups).chain([("(returns)".into(), returns)]).collect();
    Ok(Mixed { sum, groups, stems, limited, gain, notes })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_makes_way_before_the_kick_is_there() {
        let n = RATE as usize;
        let w = way(&[(1000, 1.0), (20_000, 0.5)], n, 0.15);
        assert!(
            w[1000] > 0.999 && w[1000 - 96] < 0.01 && w[1000 + frames(0.05)] > 0.99 && w[1000 + frames(0.151)] == 0.0
        );
        assert!((w[20_000] - 0.5).abs() < 0.001);
        // A kick at the very beginning is prepared at the end of the loop.
        let w = way(&[(0, 1.0)], n, 0.15);
        assert!(w[0] > 0.999 && w[n - 48] > 0.4 && w[n - 200] == 0.0);
    }

    #[test]
    fn overdrive_keeps_the_peak_and_lifts_the_rest() {
        let mut x: Vec<Frame> = (0..48_000)
            .map(|i| {
                let v = (i as f64 * 220.0 * std::f64::consts::TAU / RATE as f64).sin()
                    * if i < 24_000 { 0.5 } else { 0.05 };
                [v as f32; 2]
            })
            .collect();
        drive(&mut x, 6.0, Shape::Tanh);
        let peak = |r: std::ops::Range<usize>| x[r].iter().flatten().fold(0.0f32, |a, v| a.max(v.abs())) as f64;
        assert!((peak(5000..20_000) - 0.5).abs() < 0.01, "{}", peak(5000..20_000));
        let lift = db(peak(30_000..40_000) / 0.05);
        assert!((lift - 6.0).abs() < 0.3, "{lift}");
    }

    #[test]
    fn a_chain_of_our_own_comes_before_the_fader() {
        use crate::notation::Score;
        let mut s = Score::new("Test", "Techno", 120.0, "F", pf_model::Scale::Phrygian, 500);
        s.bass("Bass", "Acid Saw").mix(-6.0, 0.0, 0.0, 0.0).through(|x, step| {
            assert!((step - 0.125).abs() < 1e-9);
            x.map(|_, v| v.map(|v| v.min(0.5)))
        });
        // Pulsefern has turned a level of 1 down already. The chain sees 1 and cuts it to one half.
        let fader = amp(-6.0) as f32;
        let y = s.desk.chained(&s.p, &s.p.tracks[0], vec![[fader; 2]; 64]);
        assert!(y.len() == 64 && y.iter().flatten().all(|v| (v - 0.5 * fader).abs() < 1e-6), "{:?}", y[0]);
    }
}
