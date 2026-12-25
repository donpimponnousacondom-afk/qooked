//! A bass line of a chainsaw: the motor of the game tuned to every note, two saws that do not agree, an amplifier that is
//! turned up too far, and a filter that snaps shut like a rubber band. Below 100 Hz there is only a clean, steady sine. The
//! whole line is one sound, so the motor never starts from the same place twice, and it slides where the line says so:
//!
//!     riff::bass("F1!:2 . F2':2 . Ab1:2 | Gb1!~:3 .:5", 150.0, 0.5, 1.0)
//!
//! A word is a note and its length in sixteenths. `!` is an accent (it opens the filter), `'` is half as long as it takes, `~`
//! slides from the note before, `_` falls an octave as it ends, `.` is silence, `|` separates bars for the eye.
use super::List;
use crate::dsp::{Osc, Rng, SR, Shape, Sound, Squash, Svf, frames, hz, rise};
use crate::sound::{motor, motors};
use crate::space::ROOM;

pub const LIST: List = &[
    ("hook", || bass("F1!:2 . F1:2 . Ab1!:2 Gb1!:2 . F1:2 . B1!:2 | F1!:4 .:4 F2!' F1' . F2' .:4", 150.0, 0.5, 1.0)),
    ("bell", bell),
    ("lead", || {
        lead("F3!:2 . F3:2 . Ab3!~:2 Gb3!:2 . F3:2 . B3!:2 | C4!:2 . B3:2 . Ab3!:2 Gb3!~:2 . F3!_:5", 150.0, 0.5, 1.0)
    }),
];

/// The bell of the old machine, turned up until it barks: two pulses a fifth apart, C5 and G5. It plays the hook with the bass
/// and is short enough to leave room for everything else.
pub fn bell() -> Sound {
    let (mut a, mut b) = (Osc::default(), Osc::at(0.3));
    let f = hz(72.0);
    let ring = |t: f64| 0.72 * (-t / 0.035).exp() + 0.28 * (-t / 0.13).exp();
    let s = Sound::new(0.45, |t| (a.pulse(f, 0.5) + 0.75 * b.pulse(f * 1.498, 0.5)) * rise(t, 0.0004) * ring(t));
    let s = s.high_pass(430.0).eq(2000.0, 0.7, 5.0).peak_to(0.0).drive(Shape::Tube, 15.0).low_pass(7000.0).peak_to(0.0);
    // Two shadows of it, a moment late and not quite in tune, make it as wide as a chorus.
    let [left, right] = [(0.997, -0.9), (1.0035, 0.9)].map(|(by, side)| s.clone().speed(by).pan(side));
    let s = s.add(&left, 0.009, -7.0).add(&right, 0.013, -7.0);
    s.peak_to(0.0).space(&ROOM, -13.0).cut(0.0, 0.45).fade_out(0.25).peak_to(-1.0)
}

struct Note {
    from: f64,
    len: f64,
    /// MIDI number, 29 is F1.
    pitch: f64,
    accent: bool,
    glide: bool,
    /// Falls an octave as it ends, as when somebody lets the strings go.
    falls: bool,
}

/// Where a sixteenth begins, in seconds: every second one is late, by `swing` 0.5 not at all.
fn place(at: f64, step: f64, swing: f64) -> f64 {
    let odd = at.fract() == 0.0 && !(at as u64).is_multiple_of(2);
    (at + if odd { 2.0 * swing - 1.0 } else { 0.0 }) * step
}

fn read(line: &str, step: f64, swing: f64) -> (Vec<Note>, f64) {
    let (mut at, mut notes) = (0.0, vec![]);
    for word in line.split_whitespace().filter(|w| *w != "|") {
        let (name, len) = word.split_once(':').map_or((word, 1.0), |(n, l)| (n, l.parse().unwrap_or(1.0)));
        if !name.starts_with('.') {
            let c: Vec<char> = name.chars().collect();
            let base = [9.0, 11.0, 0.0, 2.0, 4.0, 5.0, 7.0][(c[0] as usize - 'A' as usize).min(6)];
            let flat = c.iter().filter(|c| **c == 'b').count() as f64;
            let octave = c.iter().find_map(|c| c.to_digit(10)).unwrap_or(1) as f64;
            let gate = if name.contains('\'') { 0.45 } else { 0.86 };
            notes.push(Note {
                from: place(at, step, swing),
                len: len * step * gate,
                pitch: base - flat + 12.0 * (octave + 1.0),
                accent: name.contains('!'),
                glide: name.contains('~'),
                falls: name.contains('_'),
            });
        }
        at += len;
    }
    (notes, at * step)
}

/// The line at `bpm`. `open` moves the filter: 0.3 is behind a door, 1 as it is meant, 2 tears.
pub fn bass(line: &str, bpm: f64, swing: f64, open: f64) -> Sound {
    let (notes, seconds) = read(line, 15.0 / bpm, swing);
    // For every frame: how high, how loud, how long since the note began, and whether that was an accent.
    let mut now = 0;
    let course: Vec<(f64, f64, f64, bool)> = (0..frames(seconds) + 1)
        .map(|i| {
            let t = i as f64 / SR;
            while now + 1 < notes.len() && t >= notes[now + 1].from {
                now += 1;
            }
            let n = &notes[now];
            let age = t - n.from;
            let bend = match (n.glide, now.checked_sub(1)) {
                (true, Some(k)) => (notes[k].pitch - n.pitch) * (1.0 - rise(age, 0.08)),
                _ => 7.0 * (-age.max(0.0) / 0.012).exp(),
            };
            let level = if age < 0.0 { 0.0 } else { rise(age, 0.002) * (1.0 - rise(age - n.len, 0.014)) };
            (n.pitch + bend, level * if n.accent { 1.0 } else { 0.84 }, age.max(0.0), n.accent)
        })
        .collect();
    let at = |t: f64| course[((t * SR).round() as usize).min(course.len() - 1)];
    // The weight: saws an octave above the sub that do not agree, five on each side, behind a filter that snaps shut.
    let mut o: Vec<[Osc; 2]> = (0..5).map(|i| [Osc::at(0.37 * i as f64), Osc::at(0.61 * i as f64 + 0.2)]).collect();
    let mut low = Osc::default();
    let saws = Sound::stereo(seconds, |t| {
        let f = hz(at(t).0 + 12.0);
        let middle = 0.9 * low.pulse(f * 0.5, 0.42);
        let mut y = [middle; 2];
        for (i, o) in o.iter_mut().enumerate() {
            let off = [0.0, 0.0045, -0.005, 0.011, -0.012][i];
            y = [y[0] + 0.6 * o[0].saw(f * (1.0 + off)), y[1] + 0.6 * o[1].saw(f * (1.0 - off))];
        }
        y
    });
    let snapped = |s: Sound, shut: f64, snap: f64, tail: f64| {
        let mut f = [[Svf::default(); 2]; 2];
        s.map(|t, x| {
            let (_, level, age, accent) = at(t);
            let hz = open * (shut + if accent { snap } else { 0.45 * snap } * (-age / tail).exp());
            [0, 1].map(|c| {
                let first = f[c][0].run(x[c] * level, hz, 1.2)[0];
                f[c][1].run(first, hz * 1.5, 0.7)[0]
            })
        })
    };
    let body = saws.peak_to(0.0).drive(Shape::Tube, 8.0);
    let body = snapped(body, 420.0, 2600.0, 0.09).peak_to(0.0).drive(Shape::Tube, 17.0).peak_to(0.0);
    // The teeth: the motor, two of them an octave apart, only what is above the weight.
    let run = motors(seconds, 2, |t| hz(at(t).0 + 12.0)).peak_to(0.0);
    let run = run.add(&motor(seconds, |t| hz(at(t).0 + 24.0)).peak_to(0.0), 0.0, -3.0).peak_to(0.0);
    let teeth = snapped(run.drive(Shape::Clip, 12.0), 1500.0, 6500.0, 0.12);
    let teeth =
        teeth.high_pass(900.0).peak_to(0.0).drive(Shape::Tube, 10.0).eq(3200.0, 0.8, 3.0).width(1.4).peak_to(0.0);
    let growl = body.add(&teeth, 0.0, -9.0).high_pass(105.0).eq(900.0, 0.9, -3.0).peak_to(0.0);
    let growl = growl.drive(Shape::Clip, 3.0).low_pass(9000.0).peak_to(0.0);
    let mut o = Osc::default();
    let sub = Sound::new(seconds, |t| o.sine(hz(at(t).0), 0.0) * at(t).1).drive(Shape::Tube, 4.0).low_pass(130.0);
    sub.peak_to(-5.0).add(&growl, 0.0, -1.0).peak_to(-1.0)
}

/// The same hook for a guitar that was never one: four saws, a square an octave below them, their fifth, and the motor of the
/// chainsaw, all into one amplifier that is turned up too far and a cabinet that lets nothing out above 3 kHz. Its body lies
/// between 200 and 1200 Hz. It is played twice, once for each side, and no note is hit twice in the same way: some come a few
/// milliseconds late, some start flat, every note is reached from the one before. Written an octave above `bass`, F3 to C4.
pub fn lead(line: &str, bpm: f64, swing: f64, open: f64) -> Sound {
    let left = hand(line, bpm, swing, open, 3);
    let right = hand(line, bpm, swing, open, 8);
    let s = left.pan(-0.75).add(&right.pan(0.75), 0.0, 0.0).peak_to(0.0);
    s.squash(Squash { threshold: -14.0, ratio: 3.0, attack: 0.008, release: 0.09 }).peak_to(-1.0)
}

/// One take of the lead, in the middle.
fn hand(line: &str, bpm: f64, swing: f64, open: f64, seed: u64) -> Sound {
    let (mut notes, seconds) = read(line, 15.0 / bpm, swing);
    let mut rng = Rng::new(seed * 977 + 5);
    // What a hand does: it is late by up to 9 ms, out of tune by up to 9 cents, and never equally strong.
    let own: Vec<[f64; 3]> = notes.iter().map(|_| [0.009 * rng.unit(), 0.09 * rng.white(), rng.white()]).collect();
    notes.iter_mut().zip(&own).skip(1).for_each(|(n, o)| n.from += if n.accent { 0.4 } else { 1.0 } * o[0]);
    let mut now = 0;
    let course: Vec<[f64; 4]> = (0..frames(seconds) + 1)
        .map(|i| {
            let t = i as f64 / SR;
            while now + 1 < notes.len() && t >= notes[now + 1].from {
                now += 1;
            }
            let (n, own) = (&notes[now], &own[now]);
            let age = t - n.from;
            // From the note before, quickly, or slowly if the line slides; the first one comes from below.
            let far = now.checked_sub(1).map_or(-5.0, |k| (notes[k].pitch - n.pitch).clamp(-7.0, 7.0));
            let way = if n.glide { 1.0 - rise(age, 0.12) } else { 0.6 * (-age.max(0.0) / 0.016).exp() };
            let shake = 0.28 * rise(age - 0.16, 0.25) * (std::f64::consts::TAU * 5.3 * age).sin();
            let fall = if n.falls { -14.0 * rise(age - 0.45 * n.len, 0.7 * n.len).powi(2) } else { 0.0 };
            let level = if age < 0.0 { 0.0 } else { rise(age, 0.003) * (1.0 - rise(age - n.len, 0.022)) };
            let hard = if n.accent { 1.0 } else { 0.72 } * (1.0 + 0.1 * own[2]);
            [n.pitch + far * way + own[1] + shake + fall, level, age.max(0.0), hard]
        })
        .collect();
    let at = |t: f64| course[((t * SR).round() as usize).min(course.len() - 1)];
    let mut o: Vec<Osc> = (0..7).map(|i| Osc::at(0.37 * i as f64 + 0.11 * seed as f64)).collect();
    let strings = Sound::new(seconds, |t| {
        let [pitch, level, age, hard] = at(t);
        let f = hz(pitch);
        let saws: f64 = [1.0, 1.0046, 0.9951, 1.0098].iter().zip(&mut o).map(|(by, o)| o.saw(f * by)).sum();
        let low = o[4].pulse(f * 0.5, 0.44);
        let fifth = o[5].saw(f * 1.4983) + 0.6 * o[6].saw(f * 0.7491);
        // A string is loud for a moment and then sinks.
        (0.55 * saws + 0.7 * low + 0.45 * fifth) * level * hard * (0.62 + 0.38 * (-age / 0.11).exp())
    });
    let run = motor(seconds, |t| hz(at(t)[0])).peak_to(0.0);
    let run = run.map(|t, x| x.map(|v| v * at(t)[1] * at(t)[3])).mono().peak_to(0.0);
    let pickup = strings.peak_to(0.0).add(&run, 0.0, -3.0).high_pass(95.0).eq(720.0, 0.6, 6.0).peak_to(0.0);
    let amp =
        pickup.drive(Shape::Tube, 21.0).high_pass(110.0).eq(1500.0, 0.7, -2.0).peak_to(0.0).drive(Shape::Clip, 5.0);
    // The filter of an old synthesizer behind the amplifier: every stroke opens it, a hard one further.
    let mut f = [[Svf::default(); 2]; 2];
    let s = amp.map(|t, x| {
        let [_, _, age, hard] = at(t);
        let hz = open * (780.0 + 2300.0 * hard * hard * (-age / 0.12).exp());
        [0, 1].map(|c| {
            let first = f[c][0].run(x[c], hz.min(9000.0), 1.3)[0];
            f[c][1].run(first, (1.6 * hz).min(12_000.0), 0.7)[0]
        })
    });
    // The cabinet.
    let s = s
        .high_pass(165.0)
        .eq(270.0, 0.8, -1.5)
        .eq(850.0, 0.7, 4.0)
        .eq(1700.0, 0.8, 4.0)
        .eq(3300.0, 0.8, -3.0)
        .low_pass(4000.0);
    s.map(|t, x| x.map(|v| v * (0.25 + 0.75 * at(t)[1]))).peak_to(-1.0)
}
