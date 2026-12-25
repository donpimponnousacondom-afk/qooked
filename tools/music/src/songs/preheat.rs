//! Preheat: driving techno in F# minor at 135 BPM. 104 bars, three minutes and five seconds, in circles.
//!
//! An oven gets hotter. There is one sequence and one knob: `heat` opens its filter from the first bar to the last. The
//! kick never changes its pace, but everything around it does: the backbeat, the hats, the bass and the timer begin at a
//! walk and end at a run, one after the other.
//!
//! The hook is a staircase of nine steps over two bars, 4+3+3+3+3 and 4+3+3+6 sixteenths, and in the last six there is
//! room for an answer. At first it has one floor. Every section climbs a step higher, up to the octave, and then it hangs
//! on the tritone: 1 b3 4 5 b7 | 8 b7 5 b5. The breakdown is the same staircase, four times slower.
//!
//!     bars   1-  8  pilot light   round kick, one blow a bar, a timer; the gas does not catch. The robot: "preheat"
//!     bars   9- 24  flame         the burner catches, backbeat, steam between the beats; from 17 pans and a dub chord
//!     bars  25- 40  simmer        the bass moves and pushes three times a beat; from 33 the chords climb, and strings
//!     bars  41- 48  glass door    the motif of the soundtrack on real pans; a drummer sits down and plays himself in
//!     bars  49- 64  roast         the drummer and the machine together; the bass pushes only where the steps are
//!     bars  65- 72  the knob      no floor, the slow staircase, a kettle; the robot: "more heat"; the knob is wound up,
//!                                 a beat of silence, and in it the timer says ting
//!     bars  73- 88  high heat     all of the staircase, and a low string plays it too, two octaves deeper; the chainsaw
//!                                 answers in the hole; from 81 pans have the staircase, and the bass is back
//!     bars  89-104  boiling over  the snare twice as often, the low string at a run; the motif, everybody at once; the
//!                                 alarm, and with bar 1 the oven door falls shut
use super::prelude::*;
use crate::dsp::SR;
use palette::{bass, drummer, kicks, kitchen, metal, moves, riff, synth as syn, voice};

const BPM: f64 = 135.0;
/// Every second sixteenth is a little late.
const SWING: f64 = 0.54;
/// F#1, the root. The kicks and the blows are tuned to it.
const ROOT: f64 = 30.0;
/// Seconds of a sixteenth and of a bar.
const SIXTEENTH: f64 = 15.0 / BPM;
const BAR: f64 = 240.0 / BPM;

/// How hot it is at a bar, from 0 to 1. Bars count from 1. The one knob of the song: it turns all the time, so slowly that
/// nobody should notice. In the last bar somebody switches the oven off.
fn heat(bar: f64) -> f64 {
    if bar < 104.0 { (bar - 1.0) / 103.0 } else { 1.0 - rise(bar - 104.0, 0.9) }
}

// The sequence ------------------------------------------------------------------------------------------------------

/// Where the nine steps of the staircase begin, in sixteenths. After the last one there is a hole.
const STAIRS: [usize; 9] = [0, 4, 7, 10, 13, 16, 20, 23, 26];
/// The motif of the soundtrack, twice: 3+3+2+3+3+2.
const MOTIF: [usize; 12] = [0, 3, 6, 8, 11, 14, 16, 19, 22, 24, 27, 30];

/// What the sequence plays, two bars a line. First how busy it is on the root between the steps: 0 not at all, 1 on the
/// eighths, 2 on every sixteenth, 3 also down into the octave below. The hole stays a hole. Then nine steps of the
/// staircase, or twelve of the motif: `~` slides from the step before and is held, `_` falls until it is gone, `.` is
/// silence.
const SEQUENCE: [(u32, &str); 52] = [
    // Pilot light: the staircase has one floor.
    (0, "F#3 F#3 F#3 F#3 F#3  A3 F#3 E3 C#3"),
    (0, "F#3 F#3 F#3 F#3 F#3  A3 F#3 E3 F#3"),
    (1, "F#3 F#3 F#3 F#3 F#3  A3 F#3 E3 C#3"),
    (1, "F#3 F#3 F#3 F#3 A3   . . . ."),
    // Flame: up to the fourth.
    (1, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 E3"),
    (1, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 A3"),
    (1, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 E3"),
    (1, "F#3 F#3 F#3 A3 F#3   B3 A3 B3 ."),
    (2, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 E3"),
    (2, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 A3"),
    (2, "F#3 F#3 F#3 F#3 A3   B3 A3 F#3 E3"),
    (2, "F#3 F#3 F#3 A3 B3   A3 B3 . ."),
    // Simmer: up to the fifth, and the note below it slides.
    (2, "F#3 F#3 F#3 A3 B3   C#4 B3 A3 F#3"),
    (2, "F#3 F#3 F#3 A3 B3   C#4 C4~ B3 A3"),
    (2, "F#3 F#3 F#3 A3 B3   C#4 B3 A3 F#3"),
    (2, "F#3 F#3 F#3 A3 B3   C#4 B3 C#4 ."),
    (2, "F#3 F#3 A3 B3 A3   C#4 C4~ B3 A3"),
    (2, "F#3 F#3 A3 B3 A3   C#4 B3 A3 F#3"),
    (2, "F#3 F#3 A3 B3 A3   C#4 C4~ B3 A3"),
    (2, "F#3 F#3 A3 B3 C#4   B3 C#4 . ."),
    // Glass door: it only ticks over.
    (2, ". . . . .   . . . ."),
    (2, ". . . . .   . . . ."),
    (2, ". . . . .   . . . ."),
    (0, ". . . . .   . . . ."),
    // Roast: up to the seventh.
    (2, "F#3 F#3 A3 B3 C#4   E4 C#4 C4~ B3"),
    (2, "F#3 F#3 A3 B3 C#4   E4 C#4 B3 A3"),
    (2, "F#3 F#3 A3 B3 C#4   E4 C#4 C4~ B3"),
    (2, "F#3 A3 B3 C#4 B3   E4 C#4 E4 ."),
    (3, "F#3 F#3 A3 B3 C#4   E4 C#4 C4~ B3"),
    (3, "F#3 F#3 A3 B3 C#4   E4 C#4 B3 A3"),
    (3, "F#3 F#3 A3 B3 C#4   E4 C#4 C4~ B3"),
    (3, "F#3 A3 B3 C#4 E4   E4_ . . ."),
    // The knob: others have the staircase.
    (0, ". . . . .   . . . ."),
    (0, ". . . . .   . . . ."),
    (0, ". . . . .   . . . ."),
    (0, ". . . . .   . . . ."),
    // High heat: the octave, and all of it.
    (2, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 C4~"),
    (2, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 B3"),
    (2, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 C4~"),
    (2, "F#3 A3 B3 C#4 E4   F#4 F#4 E4 F#4"),
    (3, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 C4~"),
    (3, "F#3 A3 B3 C#4 E4   A4 F#4 E4 C#4"),
    (3, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 C4~"),
    (3, "F#3 A3 B3 C#4 E4   F#4_ . . ."),
    // Boiling over: it jumps over the top step.
    (2, "F#3 A3 B3 C#4 E4   F#4 A4 F#4 E4"),
    (2, "F#3 A3 B3 C#4 E4   F#4 E4 C#4 C4~"),
    (2, "F#3 A3 B3 C#4 E4   F#4 A4 F#4 E4"),
    (2, "F#3 A3 B3 C#4 E4   B4 A4 F#4 ."),
    (0, "F#3 F#3 A3 G3 F#3 C4   F#3 F#3 A3 G3 F#3 C4"),
    (2, "F#4 F#4 A4 G4 F#4 C4   F#4 F#4 A4 G4 F#4 C4~"),
    (2, "F#3 A3 B3 C#4 E4   F#4 A4 B4 C5~"),
    (2, "F#3 A3 B3 C#4 E4   F#4_ . . ."),
];

/// One note of the sequence. Seconds, MIDI, and a force from 0 to 1. It slides to its pitch from the pitch `source`.
struct Note {
    from: f64,
    len: f64,
    source: f64,
    pitch: f64,
    force: f64,
    falls: bool,
}

/// The MIDI number of a name such as `F#3`.
fn midi(name: &str) -> f64 {
    let base = [9.0, 11.0, 0.0, 2.0, 4.0, 5.0, 7.0][(name.as_bytes()[0] - b'A') as usize % 7];
    let octave = name.chars().find_map(|c| c.to_digit(10)).unwrap_or(3) as f64;
    base + if name.contains('#') { 1.0 } else { 0.0 } + 12.0 * (octave + 1.0)
}

fn notes() -> Vec<Note> {
    let mut rng = Rng::new(41);
    let mut all: Vec<Note> = vec![];
    // The pitch of the last step.
    let mut before = midi("F#3");
    for (i, (busy, line)) in SEQUENCE.iter().enumerate() {
        let steps: Vec<&str> = line.split_whitespace().collect();
        let places: &[usize] = if steps.len() == MOTIF.len() { &MOTIF } else { &STAIRS };
        let hole = 28;
        for k in 0..32 {
            let step = places.iter().position(|p| *p == k);
            let name = step.map_or(".", |n| steps[n]);
            // While a note is held or falls, nothing comes after it. The second step and the seventh fall on the snare: they
            // ring on until the next one, so that one hears them behind it.
            let held = places.iter().zip(&steps).any(|(p, name)| {
                (p + 1 == k && name.contains('~'))
                    || (*p < k && name.contains('_'))
                    || (p % 16 == 4 && (p + 1..p + 3).contains(&k) && *name != ".")
            });
            // Between the steps: soft, softer still behind a step, and louder towards the next one.
            let near = places.iter().find(|p| **p > k).map_or(32, |p| *p) - k;
            let ghost = match busy {
                1 => k % 2 == 0 && k < hole,
                2 | 3 => k < hole,
                _ => false,
            };
            let ghost = ghost && !held;
            let (name, force) = match step {
                Some(n) if name != "." => (name, if [3, 8].contains(&(n % 9)) { 0.84 } else { 1.0 }),
                None if ghost && *busy == 3 && near == 2 => ("F#2", 0.5),
                None if ghost => ("F#3", if near == 1 { 0.5 } else { 0.38 }),
                _ => continue,
            };
            let late = if k % 2 == 1 { (2.0 * SWING - 1.0) * SIXTEENTH } else { 0.0 };
            let pitch = midi(name) + 0.03 * rng.white();
            all.push(Note {
                from: (32 * i + k) as f64 * SIXTEENTH + late,
                len: if name.contains('_') { 14.0 * SIXTEENTH } else { 3.0 * SIXTEENTH },
                source: if name.contains('~') { before } else { pitch },
                pitch,
                force: force * (1.0 + 0.06 * rng.white()),
                falls: name.contains('_'),
            });
            if step.is_some() {
                before = pitch;
            }
        }
    }
    // A note ends when the next one begins.
    for i in 1..all.len() {
        let until = all[i].from - all[i - 1].from;
        all[i - 1].len = all[i - 1].len.min(until);
    }
    all
}

/// The sequence, all 104 bars of it. A number is four bars. Six saws that hardly agree, a square below them and a little
/// struck steel go through a filter that snaps shut after every note, and then into a valve. As it gets hotter, the filter
/// opens, the notes get longer and wider, and the teeth of the chainsaw come through: its motor plays the same notes.
fn sequence() -> Sound {
    let notes = notes();
    let seconds = 104.0 * BAR;
    // For every frame the pitch, how loud, how long since the note began, and its force.
    let mut now = 0;
    let course: Vec<[f32; 4]> = (0..(seconds * SR) as usize + 2)
        .map(|i| {
            let t = i as f64 / SR;
            while now + 1 < notes.len() && t >= notes[now + 1].from {
                now += 1;
            }
            let n = &notes[now];
            let (age, hot) = ((t - n.from).max(0.0), heat(1.0 + t / BAR));
            // The hammer bends the string a little.
            let bend = (n.source - n.pitch) * (1.0 - rise(age, 0.1)) + 0.35 * n.force * (-age / 0.012).exp();
            let fall = if n.falls { -26.0 * rise(age - 0.25, 1.35).powi(2) } else { 0.0 };
            let gate = n.len * if n.falls { 1.0 } else { 0.58 + 0.2 * hot };
            let ring = if n.falls { 1.0 } else { 0.24 + 0.76 * (-age / (0.06 + 0.09 * hot)).exp() };
            let level = rise(age, 0.002) * (1.0 - rise(age - gate, 0.012)) * ring;
            [n.pitch + bend + fall, level, age, n.force].map(|v| v as f32)
        })
        .collect();
    let at = |t: f64| course[((t * SR).round() as usize).min(course.len() - 1)].map(f64::from);
    // How far the filter is open: `shut` when nothing happens, and so many times more when a note is struck.
    let open = |t: f64, shut: f64, snap: f64| {
        let ([_, _, age, force], hot) = (at(t), heat(1.0 + t / BAR));
        let struck = (0.35 + snap * force * force) * (-age / (0.045 + 0.06 * hot)).exp();
        (shut * 2f64.powf(4.3 * hot) * (1.0 + struck)).min(15_000.0)
    };
    let mut o = [[Osc::at(0.1), Osc::at(0.43), Osc::at(0.77)], [Osc::at(0.6), Osc::at(0.93), Osc::at(0.27)]];
    let (mut low, mut iron, mut ring) = (Osc::default(), Osc::default(), Osc::default());
    let mut f = [[Svf::default(); 2]; 2];
    let body = Sound::stereo(seconds, |t| {
        let [pitch, level, age, force] = at(t);
        let (hz, hot) = (hz(pitch), heat(1.0 + t / BAR));
        let apart = 0.0015 + 0.0055 * hot;
        let below = 0.75 * low.pulse(hz * 0.5, 0.46);
        let steel = 0.9 * hot * (-age / 0.03).exp() * iron.sine(2.0 * hz, 0.4 * ring.sine(7.07 * hz, 0.0));
        let cutoff = open(t, 240.0, 2.6);
        [0, 1].map(|c| {
            let side = [-1.0, 1.0][c];
            let [a, b, d] = &mut o[c];
            let saws = a.saw(hz * (1.0 + side * apart))
                + b.saw(hz * (1.0 - 1.45 * side * apart))
                + 0.4 * d.saw(2.0 * hz * (1.0 + 0.8 * side * apart));
            let x = (0.55 * saws + below + steel) * level * force;
            let first = f[c][0].run(x, cutoff, 1.5 + 0.5 * hot)[0];
            // What the shut filter takes away, the valve gets back.
            f[c][1].run(first, 1.5 * cutoff, 0.7)[0] * glide(hot, 1.7, 1.0, 1.0)
        })
    });
    let body = body.peak_to(0.0).drive(Shape::Tube, 11.0).high_pass(80.0).peak_to(0.0);
    // The teeth. Nobody hears them come.
    let run = sound::motors(seconds, 2, |t| hz(at(t)[0] + 12.0)).peak_to(0.0).drive(Shape::Clip, 12.0);
    let mut f = [[Svf::default(); 2]; 2];
    let teeth = run.map(|t, x| {
        let ([_, level, _, force], hot) = (at(t), heat(1.0 + t / BAR));
        let cutoff = open(t, 330.0, 2.6);
        let g = level * force * hot;
        [0, 1].map(|c| {
            let first = f[c][0].run(x[c] * g, cutoff, 1.2)[0];
            f[c][1].run(first, 1.4 * cutoff, 0.7)[0]
        })
    });
    let teeth = teeth.high_pass(900.0).peak_to(0.0).drive(Shape::Tube, 8.0).width(1.5).peak_to(0.0);
    let s = body.add(&teeth, 0.0, -6.0).peak_to(0.0);
    // Echoes, three sixteenths and six later, one on each side.
    let far = s.clone().high_pass(350.0).low_pass(4200.0);
    let s = s
        .add(&far.clone().pan(-0.8), 3.0 * SIXTEENTH, -12.0)
        .add(&far.pan(0.8), 6.0 * SIXTEENTH, -16.0)
        .eq(700.0, 0.8, -1.5);
    // Hot it is wide. Cold it is louder than the shut filter leaves it.
    let s = s.map(|t, [l, r]| {
        let hot = heat(1.0 + t / BAR);
        let (middle, side) = (0.5 * (l + r), 0.5 * (l - r) * (0.7 + 1.3 * hot));
        [middle + side, middle - side].map(|v| v * amp(4.5 * (1.0 - hot)))
    });
    // The record has room for 128 bars, so that each of its thirty-two places is a whole number of bars.
    cut(128.0, &[(0.0, 0.0, s.peak_to(-1.0))])
}

// Sounds that only this song needs ----------------------------------------------------------------------------------

/// The kick: very round, and over before the bass pushes.
fn round_kick() -> Sound {
    let s = kicks::club(ROOT).cut(0.0, 0.3).fade_out(0.11);
    s.lows(50.0, -2.0).eq(98.0, 0.9, 2.5).highs(3000.0, 2.0).peak_to(-1.0)
}

/// The kick of the last third: the same round body, and above it what a clipper makes of it.
fn hot_kick() -> Sound {
    let round = round_kick().low_pass(140.0).peak_to(0.0);
    let top = kicks::industrial(ROOT).high_pass(130.0).peak_to(0.0).drive(Shape::Clip, 6.0).eq(330.0, 0.9, -5.0);
    let top = top.eq(2800.0, 0.8, 4.0).map(|t, x| x.map(|v| v * fall((t - 0.03).max(0.0), 0.35))).peak_to(0.0);
    round.add(&top, 0.0, -3.0).cut(0.0, 0.3).fade_out(0.08).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0)
}

/// The backbeat: a big knife into the board, and everybody claps.
fn slap() -> Sound {
    let s = kitchen::chop().peak_to(0.0).add(&drummer::claps(), 0.0, -1.0).high_pass(120.0).peak_to(0.0);
    s.drive(Shape::Tanh, 6.0).highs(6000.0, -3.0).peak_to(-1.0)
}

/// Every crash of the song: bronze and steam.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&kitchen::sear(), 0.0, -7.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(300.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Steel, and a bite of the chainsaw in it.
fn bite() -> Sound {
    let saw = voice::saw_hit().cut(0.0, 0.26).fade_out(0.1).high_pass(180.0).peak_to(-2.0);
    let s = saw.add(&kitchen::anvil(1.0).high_pass(300.0), 0.0, 0.0).peak_to(0.0);
    s.drive(Shape::Clip, 4.0).cut(0.0, 0.4).fade_out(0.18).peak_to(-1.0)
}

/// One stroke on the cymbal backwards: it ends exactly on the beat.
fn swell(beats: f64) -> Sound {
    let long = beats * BAR / 4.0;
    let back = sound::take("crash_a").cut(0.0, long).reverse().high_pass(400.0);
    back.map(|t, x| x.map(|v| v * (t / long).powi(2))).fade_out(0.004).peak_to(-1.0)
}

/// The burner clicks for a beat and catches on the one. The sparks last a millisecond, and the robot still rings: they get
/// a push, and so does the gas behind them.
fn burner() -> Sound {
    let all = kitchen::burner(BPM);
    let sparks = all.clone().cut(0.0, BAR / 4.0).drive(Shape::Clip, 12.0).peak_to(-2.0);
    sparks.add(&all.cut(BAR / 4.0, 2.0 * BAR), BAR / 4.0, 0.0)
}

/// Somebody winds up the knob for three beats, and with every click there is more gas. Then it stops dead.
fn knob() -> Sound {
    let clicks = kitchen::ratchet(3.0, BPM).drive(Shape::Clip, 10.0).peak_to(-2.0);
    let mut at: Vec<f64> = vec![];
    for (i, [l, r]) in clicks.0.iter().enumerate() {
        let t = i as f64 / SR;
        if l.abs().max(r.abs()) > 0.6 && at.last().is_none_or(|last| t > last + 0.045) {
            at.push(t);
        }
    }
    let mut f = [Svf::default(); 2];
    // The flame of the burner without its bang.
    let gas = kitchen::burner(BPM).cut(0.5 * BAR, BAR).high_pass(140.0).highs(3000.0, 8.0).map(|t, x| {
        let open = at.iter().map(|k| rise(t - k, 0.03)).sum::<f64>() / at.len().max(1) as f64;
        let cutoff = 400.0 * 2f64.powf(5.0 * open);
        [0, 1].map(|c| f[c].run(x[c], cutoff, 1.2)[0] * (0.12 + 0.88 * open * open))
    });
    let s = clicks.add(&gas.peak_to(0.0), 0.0, 0.0).drive(Shape::Tanh, 4.0);
    s.cut(0.0, 12.0 * SIXTEENTH).fade_out(0.01).peak_to(-1.0)
}

// Records -----------------------------------------------------------------------------------------------------------

/// A record of so many bars. What lies on it: the bar where it begins, counted from 0, its level, the sound.
fn cut(bars: f64, parts: &[(f64, f64, Sound)]) -> Sound {
    let all = Sound::silence(bars * BAR);
    parts.iter().fold(all, |s, (at, by, x)| s.add(x, at * BAR, *by)).cut(0.0, bars * BAR)
}

/// A track that plays a record. The numbers in its patterns are places on it: every record has thirty-two.
fn record<'a>(s: &'a mut Score, name: &str, sound: Sound) -> Part<'a> {
    let p = s.play(name, sound).set(inst(sampler::MODE), 1.0).set(inst(sampler::POLY), 0.0);
    p.set(inst(sampler::RELEASE), 0.012)
}

/// A record from a sheet. A phrase begins with its place, in bars from 0, and its level in dB, and then come its lanes, one
/// in a line. A lane of one bar is played four times. `//` begins a remark.
fn sheet(bars: f64, text: &str, play: impl Fn(&[&str], u64) -> Sound) -> Sound {
    let mut phrases: Vec<(f64, f64, Vec<String>)> = vec![];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")) {
        let head: Vec<f64> = line.split_whitespace().map_while(|w| w.parse().ok()).collect();
        if let [at, by] = head[..] {
            phrases.push((at, by, vec![]));
        }
        let lane = line.trim_start_matches(|c: char| !c.is_ascii_uppercase());
        let lane =
            if lane.contains('|') { lane.into() } else { [lane, &lane[2..], &lane[2..], &lane[2..]].join(" | ") };
        phrases.last_mut().into_iter().for_each(|p| p.2.push(lane.clone()));
    }
    let made = phrases.iter().enumerate().map(|(seed, (at, by, lanes))| {
        let lanes: Vec<&str> = lanes.iter().map(String::as_str).collect();
        (*at, *by, play(&lanes, seed as u64 + 1))
    });
    cut(bars, &made.collect::<Vec<_>>())
}

/// Hats: eighths, then sixteenths that leave the steam its place, then the open hat between the beats. Only one hand keeps the
/// time at once: where the ride has the eighths, the hats stay between them. A number is two bars.
fn hats() -> Sound {
    const SHEET: &str = "
        // The pilot light: soft, between the beats.
         0 -2  H ..o. ..o. ..o. ..o. | ..o. ..o. ..o. g.o. | ..o. ..o. ..o. ..o. | ..o. g.o. ..o. g.og
        // The flame, and the flame with a chord.
         4 -3  H x..g x..g x..g x..g | x..g x..g x..g x.go | x..g x..g x..g x..g | x..g x.go x..g xg.o
         8 -2  H xg.o xg.g xg.o xg.g | xg.o xg.g xg.o xgoo | xg.o xg.g xg.o xg.g | xg.o xgog xg.o x2.o
        // Simmer.
        12 -1  H Xgxo xgxg Xgxo xgxo | Xgxo xgxg Xgxo xoxg | Xgxo xgxg Xgxo xgxo | Xgxo xoxg Xgx2 x.xo
        16 +0  H Xgxo xgxo Xgxo xoxg | Xgxo xgxo Xoxg x2xo | Xgxo xgxo Xgxo xoxg | Xgxo x2xo Xoxg xoxo
        // Behind the glass door the drummer sits down.
        20 -2  H X.x. x.x. X.x. x.xo | X.xo x.xo X.xo xoxo
        // High heat: the open hat, and little else. Then a hand more.
        24 +3  O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x.
               H x..g x..g x..g x..g | x..g x..g x..g x.og | x..g x..g x..g x..g | x..g x..g x..g xg.o
        28 +3  O ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. ..X. ..x. | ..X. ..x. .... ....
               H xo.g xg.o xo.g xg.o | xo.g xg.o xo.g xgog | xo.g xg.o xo.g xg.o | xo.g xgoo xg2. ....
        // The ride has the eighths.
        32 +5  H .x.o .x.g .x.o .x.g | .x.o .x.g .x.o .xgx | .x.o .x.g .x.o .x.g | .x.o .xgx .x.o .x2x
        // Boiling over.
        36 +0  O ..X. ..X. ..X. ..X.
               H X..o X..x X..o X..x | X..o X..x X..o Xo.x | X..o X..x X..o X..x | X..o Xo.x X..x 2x.2
        // The motif, with everybody, and then straight on.
        40 +0  O .... .... .... .... | .... .... .... .... | ..X. ..X. ..X. ..X. | ..X. ..X. ..X. ..X.
               H X.oX .oX. X.oX .oX. | X.oX .oX. X.oX .oXg | Xo.o X..x Xo.o X..x | Xo.o X..x Xo.o Xx.x";
    let all = sheet(64.0, SHEET, |lanes, seed| drummer::play(lanes, BPM, SWING, 0.0, seed));
    // They need a push into the tape, or only their first millisecond is loud.
    let all = all.high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 5.0).high_pass(700.0);
    all.eq(3600.0, 0.7, -6.0).width(1.4).peak_to(-1.0)
}

/// The cook: a timer in quarters, eighths and sixteenths, an igniter, blades, pans, a chain, a ratchet. A number is two bars.
fn cook() -> Sound {
    const SHEET: &str = "
        // The pilot light: the igniter clicks three times, and nothing happens.
         0 0  T x... x... x... x...
              I .... .... .... .... | .... .... .... .... | .... ..x. x.x. .... | .... .... .... ....
              D .... .... .... .... | .... .... .... ..g. | .... .... .... .... | .... .... .... .g..
        // The flame: he sharpens his knife.
         4 0  W ...o .g.. ...o .... | ...o .g.. ...o ..o. | ...o .g.. ...o .... | ...o .g.. .o.o ....
              D .... .... .g.. .... | .... .... .... ...g | .... .... .g.. .... | .... ..g. .... .g.o
         8 0  W ...o .g.. ...o .g.. | ...o .g.. ...o .go. | ...o .g.. ...o .g.. | ...o .g.. .o.o .g..
              D ..x. ...g .o.. ..g. | ..x. ...g .o.. o... | ..x. ...g .o.. ..g. | ..x. .og. .o.. o.g.
              K .... x... .... x...
        // Simmer: pots against the beat.
        12 0  T X.o. x.o. X.o. x.o.
              P x..o ..x. ..o. ...g | x..o ..x. .o.. ..o. | x..o ..x. ..o. ...g | x..o ..x. x..o ..x.
              D .... .g.. ...g .... | .g.. .g.. .... .g.. | .... .g.. ...g .... | .g.. .... .g.. .g..
              K .... x... .... x...
        16 0  T X.o. x.o. X.o. x.o.
              P x..o ..x. .xo. ..o. | x..o ..x. .o.x ..o. | x..o ..x. .xo. ..o. | x..o ..x. x.ox .xo.
              F .... .... .... .... | .... .... .... ..o. | .... .... .... .... | .... .... ..o. ....
              K .... x... .... x..g
        // The glass door.
        20 0  T x... x... x... x...
              D .... .... .... .... | .... ..g. .... .g.. | .... .... .... .... | .... ..g. .... .g.o
        // Roast.
        24 0  P x..o ..x. .... .... | x..o ..x. .o.. .... | x..o ..x. .... .... | x..o ..x. .o.x ..x.
              F .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... ..o. ....
              K .... x... .... x...
        28 0  P x..o ..x. .xo. ..o. | x..o ..x. .o.x ..o. | x..o ..x. .xo. ..o. | x..o ..x. x.ox .xo.
              W ...o .g.. ...o .g..
              K .... x... .... x...
        // High heat. After four bars somebody turns the ratchet, three, three and two.
        32 0  F .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... ..x. ..x.
              K .... X... .... X...
        48 0  R x..x ..x. x..x ..xo | x..x ..x. x..x ..x. | x..x ..x. x..x ..xo | x..x ..x. x.xo x.xo
              F .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .... ..x. ..x.
              K .... X... .... X...
        36 0  P x..o ..x. ..x. ...o | x..o ..x. ..x. .o.. | x..o ..x. ..x. ...o | x..o ..x. .xo. ..x.
              K .... X... .... X...
        // Boiling over: the timer runs in sixteenths.
        40 0  T xgog xgog xgog xgog
              P x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x..x ..x. | x..x ..x. x.xx .xx.
              F .... .... .... ..x. | .... .... .... .... | .... .... .... ..x. | .... ..o. .... ..x.
        44 0  T xgog xgog xgog xgog
              K ..x. ..x. ..x. ..x.
              P X..x ..X. X..x ..x.";
    let all = sheet(64.0, SHEET, |lanes, seed| kitchen::hands(lanes, BPM, SWING, seed));
    drummer::worn(all, 0.3).high_pass(200.0).eq(4000.0, 0.8, -2.5).peak_to(-1.0)
}

/// The drummer. First he plays himself in, then he plays beside the machine, and in the end he runs: his snare is between
/// the beats, twice as often as before. A number is a bar.
fn player() -> Sound {
    const SHEET: &str = "
        // Two bars alone. The last beat belongs to the igniter.
         0 +3  K X.x. ..x. .xX. ..x. | X.x. ..x. x.X. ....
               S .g.g X..g .g.g X.g. | .g.g X.g. .gg. X...
               R X.x. x.x. X.x. x.x. | X.x. x.x. X.x. ....
               H ..g. o.g. ..g. o.g. | ..g. o.g. ..g. ....
        // Roast: sixteenths on the hat, then he goes to the ride.
         4 +0  K o..o ..o. o.o. ..o. | o..o ..o. o..o ..o. | o..o ..o. o.o. ..o. | o..o ..o. o.oo ..o.
               S .... X..g .g.. X.g. | .g.. X..g .g.g X..g | .... X..g .g.. X.g. | .g.. X..g .gg. X.gg
               H X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x...
               O .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ..x.
         8 +0  K o..o ..o. o.o. ..o. | o..o ..o. o..o ..o. | o..o ..o. o.o. ..o. | o..o ..o. o.oo ..o.
               S .g.. X..g .g.g X.g. | .g.g X..g .g.g X.gg | .g.. X..g .g.g X.g. | .g.g X.gg .gg. X2gg
               R x.o. x.o. x.o. x.o.
        // High heat: only his snare, with more and more ghosts. Then he goes back to the ride, now against the beat.
        12 +0  S .g.g X..g .g.g X.g. | .g.g X..g ggXg X..g | .g.g X..g .g.g X.g. | .g.g X.gg .gXg X.2g
        16 +0  S .g.g X.gg .g.g X.g. | .gXg X..g ggXg X..g | .g.g X.gg .g.g X.g. | .gXg X.gg .gXg X.2g
               R x.X. x.X. x.X. x.X.
        // Boiling over: he runs.
        20 +0  S g.Xg ggXg g.Xg ggXg | g.Xg ggXg g.Xg gXXg | g.Xg ggXg g.Xg ggXg | g.Xg ggXg g.Xg XgX2
               R x.o. X.o. x.o. X.o.
        24 +0  S g.Xg ggXg g.Xg ggXg | ggXg ggXg g.Xg gXXg | g.Xg ggXg g.Xg ggXg | ggXg ggXg ggXg XgX2
               R x.X. x.X. x.X. x.X.
        // The motif, with everybody.
        28 +0  S Xg.X .gX. Xg.X .gX. | Xg.X .gX. Xg.X .gXg
               R X..X ..X. X..X ..X. | X..X ..X. X..X ..X.
               Y .... .... X... .... | .... .... X... ....";
    let all = sheet(32.0, SHEET, |lanes, seed| drummer::play(lanes, BPM, SWING, 0.0, seed + 20));
    drummer::worn(all, 0.35).high_pass(130.0).eq(4000.0, 0.8, -3.0).highs(7000.0, 3.0).peak_to(-1.0)
}

/// Fills. In the first half they are the cook's, in the second the drummer's, and no two are alike. A number is a beat.
fn fills() -> Sound {
    const POTS: &str = "
        // Bar 16, three pots. Bar 24, he clears the table. Bar 32, forks. Bar 40, the big knife.
        0.0 -3  P ..x. xoX. | .... ....
                D .g.. .... | .... ....
        0.5 +0  P X..x ..X. | .... ....
                D ..x. x..x | .... ....
                C X... x... | .... ....
        1.0 -2  F x.X. .... | .... ....
                D .x.x .... | .... ....
        1.5 +0  C X.x. X.xx | .... ....
                P .x.. ..X. | .... ....
                F .... ..X. | .... ....";
    // The place of every stroke in sixteenths, its drum, its force in dB. Nobody plays a fill on a grid.
    const DRUMS: [(f64, f64, &str); 4] = [
        // Bar 56: he looks up.
        (2.0, -1.0, "0S-2 2.04T-5 3.05T-8 4L-2 6.04F-1"),
        // Bar 80: down the stairs.
        (2.5, 0.0, "0S-1 0.96S-12 2S-4 3.05T-3 4T-1 5.04L-4 6L-1 7.03F0"),
        // Bar 88: against the beat, while the chainsaw runs up.
        (3.0, 0.0, "0S-1 3T-3 4.05T-8 6L-1 7.04S-13 8S-1 9.06S-11 10.95T-2 12L-3 13.05T-7 14F0 15F-4"),
        // Bar 96: a gallop into the motif.
        (4.0, 0.0, "0L-1 1.05S-10 2S-3 3L-1 4.06S-9 5S-3 6F0 7S-1"),
    ];
    let pots = sheet(2.0, POTS, |lanes, seed| {
        let s = drummer::worn(kitchen::hands(lanes, BPM, SWING, seed), 0.4).high_pass(110.0).peak_to(0.0);
        s.cut(0.0, 0.5 * BAR).fade_out(0.03)
    });
    DRUMS.iter().enumerate().fold(cut(8.0, &[(0.0, 0.0, pots)]), |s, (seed, (at, by, line))| {
        let strokes: Vec<(f64, char, f64)> = line
            .split_whitespace()
            .filter_map(|w| w.find(char::is_alphabetic).map(|k| (&w[..k], &w[k..k + 1], &w[k + 1..])))
            .filter_map(|(at, drum, by)| Some((at.parse().ok()?, drum.chars().next()?, by.parse().ok()?)))
            .collect();
        let long = if strokes.len() > 8 { 16.0 } else { 8.0 };
        let one = drummer::worn(drummer::fill(&strokes, long, BPM, seed as u64 + 31), 0.3).high_pass(75.0).peak_to(0.0);
        let one = one.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(0.0);
        s.add(&one.cut(0.0, long * SIXTEENTH).fade_out(0.03), at * BAR, *by)
    })
}

/// Pans that ring. A number is a bar.
fn pans() -> Sound {
    let play = |line: &[(f64, f64, f64)], seed: u64| kitchen::tune(line, 32.0, BPM, seed);
    // The motif, 1 1 b3 b2 1 b5. In the bar after it two small pans answer from the other end of the kitchen.
    let motif = |last: f64| {
        let steps = [(0.0, 54.0, 0.0), (3.0, 54.0, -3.0), (6.0, 57.0, -1.0), (8.0, 55.0, -1.5), (11.0, 54.0, -3.0)];
        [&steps[..], &[(14.0, last, 0.0), (22.0, 66.0, -9.0), (25.0, 61.0, -8.0), (30.0, 54.0, -7.0)]].concat()
    };
    let twice: Vec<_> = MOTIF.iter().zip([54.0, 54.0, 57.0, 55.0, 54.0, 60.0].iter().cycle()).collect();
    let twice: Vec<_> =
        twice.iter().map(|(k, note)| (**k as f64, **note, if *k % 8 == 0 { 0.0 } else { -2.0 })).collect();
    // Later they play the staircase along with the sequence, note for note.
    let stairs = |last: [f64; 4]| -> Vec<_> {
        let notes = [&[54.0, 57.0, 59.0, 61.0, 64.0], &last[..]].concat();
        let force = [0.0, -3.0, -2.0, -3.0, -1.0, 0.0, -2.0, -3.0, -1.0];
        STAIRS.iter().zip(notes).zip(force).map(|((k, note), force)| (*k as f64, note, force)).collect()
    };
    let all = cut(
        32.0,
        &[
            (0.0, 0.0, play(&motif(60.0), 1)),
            (2.0, 0.0, play(&motif(61.0), 2)),
            (4.0, 1.0, play(&twice, 3)),
            // It hangs on the tritone, it jumps over the top step, it comes back to it, it goes on climbing.
            (6.0, 0.0, play(&stairs([66.0, 64.0, 61.0, 60.0]), 4)),
            (8.0, 0.0, play(&stairs([69.0, 66.0, 64.0, 61.0]), 5)),
            (10.0, 0.0, play(&stairs([66.0, 69.0, 66.0, 64.0]), 6)),
            (12.0, 0.0, play(&stairs([71.0, 69.0, 66.0, 61.0]), 7)),
        ],
    );
    all.high_pass(150.0).peak_to(-1.0)
}

/// The staircase in the bass: half a chainsaw, half a rubber band, two octaves below the sequence. A number is a bar. This
/// notation has no sharps, F# is Gb.
fn low_string() -> Sound {
    const UP: &str = "Gb1!:3 . A1!:3 B1:2 . Db2!:2 . E2:2 .";
    const DOWN: &str = "Gb2!:3 . E2!:3 Db2!:2 . C2~:3 .:3";
    // The same, and the root runs between the steps.
    const RUN_UP: &str = "Gb1!:2 Gb1' Gb1' A1!:3 B1:2 Gb1' Db2!:2 Gb1' E2:2 Gb1'";
    const RUN_DOWN: &str = "Gb2!:2 Gb1' Gb1' E2!:3 Db2!:2 Gb1' C2~:3 .:3";
    const MOTIF: &str = "Gb1!:2 . Gb1:2 . A1!:2 G1!:2 . Gb1:2 . C2!:2";
    let line = [
        // High heat: nine steps, and air between them.
        UP,
        DOWN,
        UP,
        "Gb2!:3 . E2!:3 Db2!:2 . B1:2 .:4",
        UP,
        DOWN,
        UP,
        "Gb2!:3 . Gb2!:3 E2!:2 .:7",
        // Boiling over.
        RUN_UP,
        RUN_DOWN,
        RUN_UP,
        RUN_DOWN,
        RUN_UP,
        RUN_DOWN,
        RUN_UP,
        "B1!:3 . A1!:3 Gb1!:2 .:7",
        // The motif with everybody. Then the other bass has two bars. Once more the staircase, and one last blow.
        MOTIF,
        MOTIF,
        ".:16",
        ".:16",
        RUN_UP,
        RUN_DOWN,
        RUN_UP,
        "Gb1!:4 .:12",
    ];
    cut(32.0, &[(0.0, 0.0, riff::bass(&line.join(" | "), BPM, SWING, 1.0))])
}

/// The chainsaw answers in the hole of the staircase, ten times and every time in another way, and once it revs up. A number
/// is a beat.
fn saws() -> Sound {
    let answers = ["X-xx", "x.X-", "xxX-", "X--x", "x.xX", "X-X-", "X.xX", "xX-x", "Xxx-", "X-.X"];
    let rev = voice::saw_rev(4.0, BPM, ROOT).cut(0.0, 14.0 * SIXTEENTH).fade_out(0.012);
    answers.iter().enumerate().fold(cut(8.0, &[(4.0, -7.0, rev)]), |s, (i, x)| {
        s.add(&voice::saw_gate(x, BPM, 42.0).cut(0.0, BAR / 4.0), i as f64 * BAR / 4.0, 0.0)
    })
}

/// What is heard only once, or nearly. A number is a bar.
fn once() -> Sound {
    let (bite, lid) = (bite(), kitchen::lid(54.0));
    // The motif in steel: how far each blow is above the first.
    let blows =
        MOTIF.iter().zip([0.0, 0.0, 3.0, 1.0, 0.0, 6.0].iter().cycle()).fold(Sound::silence(0.1), |s, (k, up)| {
            s.add(&bite.clone().speed(2f64.powf(up / 12.0)), *k as f64 * SIXTEENTH, 0.0)
        });
    let timer = kitchen::hands(&["T x... x... x... x..."], BPM, SWING, 40);
    let pot = kitchen::boil(BPM);
    let all = cut(
        32.0,
        &[
            // The door falls shut, with all its iron, and a lid sings after it.
            (0.0, 1.0, metal::oven_door()),
            (0.0, -2.0, kitchen::door()),
            (0.0, -3.0, moves::blast(ROOT, 1).high_pass(75.0)),
            (0.0, -7.0, lid.clone()),
            (2.0, -6.0, kitchen::door()),
            (3.0, -7.0, kitchen::sear()),
            // A knife is drawn. It is free on the next bar.
            (4.8125, -7.0, kitchen::knife(BPM)),
            (6.5, -7.0, swell(6.0)),
            // The knob: the gas goes out, a pot boils, the timer goes on. The kettle screams until somebody takes it away.
            // Then he turns the gas up.
            (8.0, -4.0, kicks::boom(ROOT)),
            (8.0, -9.0, kitchen::sear()),
            (8.25, -15.0, voice::saw_die(4.5)),
            (8.0, -14.0, pot.clone()),
            (10.0, -13.0, pot.clone()),
            (12.0, -12.0, pot),
            (12.0, -12.0, kitchen::whistle(90.0, 2.0 * BAR)),
            (15.0, 0.0, knob()),
            // In the silence before the drop the timer says ting: the oven is hot.
            (15.75, -18.0, kitchen::bell(102.0)),
            (16.0, -4.0, moves::blast(ROOT, 2).high_pass(75.0)),
            // The glass door.
            (18.0, -7.0, kitchen::steam(0.8)),
            (18.0, -11.0, lid),
            (20.0, -5.0, blows),
            (22.0, -9.0, kitchen::ring(4.0, BPM)),
            (24.0, -7.0, swell(4.0)),
            (26.0, -5.0, bite),
            // Somebody works at the other end of the hall.
            (28.0, -12.0, metal::far(metal::anvil(42.0))),
        ],
    );
    let ticks = (0..6).fold(Sound::silence(0.1), |s, i| s.add(&timer, i as f64 * BAR, -9.0));
    all.add(&ticks, 8.0 * BAR, 0.0)
}

/// Long records take their time: four are made at once.
fn together<const N: usize>(makers: [fn() -> Sound; N]) -> [Sound; N] {
    use std::sync::{Mutex, atomic::AtomicUsize, atomic::Ordering::Relaxed};
    let (next, done) = (AtomicUsize::new(0), [const { Mutex::new(None) }; N]);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let Some((make, done)) =
                    Some(next.fetch_add(1, Relaxed)).and_then(|i| makers.get(i).zip(done.get(i)))
                {
                    let sound = make();
                    if let Ok(mut done) = done.lock() {
                        *done = Some(sound);
                    }
                }
            });
        }
    });
    done.map(|d| d.into_inner().ok().flatten().unwrap_or_default())
}

pub fn song() -> Score {
    let mut s = Score::new("Preheat", "Techno", BPM, "F#", Scale::Minor, (SWING * 1000.0) as u16);
    let [sequence, low_string, hats, cook, player, fills, pans, saws, once] =
        together([sequence, low_string, hats, cook, player, fills, pans, saws, once]);

    // Kicks -----------------------------------------------------------------------------------------------------------

    // Seven bars alike, and one that leads on.
    let eight = |bar: &str, last: &str| format!("{} | {last}", [bar; 7].join(" | "));
    let four = "X... X... X... X...";
    // Later the fourth bar has a push at its end.
    let kick =
        |last: &str| format!("K {}", [four, four, four, "X... X... X... X..x", four, four, four, last].join(" | "));
    s.kit("Kick Round", &[(K, round_kick())])
        .mix(-4.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        // The robot speaks in bar 8.
        .pat("A", &[&format!("K {}", eight(four, "X... .... .... ...."))])
        .auto(chan(strip::VOLUME), &[(0, -4.5), (127, -4.0)])
        .pat("B", &[&kick("X... X... X... ....")])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        // Before a new section the floor is gone for two beats.
        .pat("C", &[&kick("X... X... .... ....")])
        .auto(chan(strip::VOLUME), &[(0, -4.0)])
        // The glass door is shut: he only taps, and then he waits for the drummer.
        .pat(
            "F",
            &["K X... X... X... X... | X... X... X... X... | X... X... X... X... | X... X... X... X... \
               | X... X... X... X... | X... X... X... X..x | .... .... .... .... | .... .... .... ...."],
        )
        .auto(chan(strip::VOLUME), &[(0, -8.0), (95, -6.0)]);
    s.kit("Kick Hot", &[(K, hot_kick())])
        .mix(-3.5, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("J", &[&kick("X... X... X... ....")])
        .pat("K", &[&kick("X... X... .... ....")])
        // Two bars in the rhythm of the motif, and at the end the alarm has the floor.
        .pat(
            "M",
            &["K X..X ..X. X..X ..X. | X..X ..X. X..X ..X. | X... X... X... X... | X... X... X... X..x \
               | X... X... X... X... | X... X... X... X... | X... X... X... X..x | X... .... .... ...."],
        );

    // Drums -----------------------------------------------------------------------------------------------------------

    let backbeat = ".:4 C4n!:8 C4n!:4";
    s.play("Slap", slap())
        .bus(Drums)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .room(-12.0)
        .cave(-19.0)
        // Half as fast as the song: one blow a bar.
        .pat("A", &[&eight(".:8 C4nv90:8", ".:16")])
        .pat("B", &[backbeat])
        .pat("C", &[&eight(backbeat, ".:4 C4n!:4 .:8")])
        // The last third has the knife and the drummer's snare in one blow.
        .pat("J", &[backbeat])
        .auto(chan(strip::VOLUME), &[(0, -6.0)])
        .pat("K", &[&eight(backbeat, ".:4 C4n!:4 .:8")])
        .auto(chan(strip::VOLUME), &[(0, -6.0)])
        // In the motif it falls on the two notes that stand out, the third and the tritone.
        .pat("M", &[&format!("{0} | {0} | {1} | .:16", ".:6 C4n!:8 C4n!:2", [backbeat; 5].join(" | "))])
        .auto(chan(strip::VOLUME), &[(0, -4.0), (31, -4.0), (32, -6.0)]);
    s.play("Whip", drummer::whip())
        .bus(Drums)
        .mix(-3.5, 0.0, 0.0, 0.0)
        .room(-15.0)
        .cave(-20.0)
        .pat("B", &[backbeat])
        .pat("C", &[&eight(backbeat, ".:4 C4n!:4 .:8")])
        .pat("M", &[&format!(".:16 | .:16 | {} | .:16", [backbeat; 5].join(" | "))]);
    // The steam valve is the open hat of the song. It opens between the beats, in every section a little further.
    let steam = ". . C4n . . . C4n . . . C4n . . . C4n! .";
    let steam = [steam.to_string(), eight(steam, ". . C4n . . . C4n . . . . . . . . .")];
    let valve = s.play("Valve", kitchen::steam(0.16)).bus(Drums).mix(-11.0, 0.0, 0.0, 0.0).room(-18.0);
    [("B", 9.0), ("C", 17.0), ("D", 25.0), ("E", 33.0), ("G", 49.0), ("H", 57.0)].iter().enumerate().fold(
        valve,
        |p, (i, (name, bar))| {
            let open = (-12.0 + 9.0 * heat(*bar)) as f32;
            p.pat(name, &[&steam[i % 2]]).human(3, 10).auto(chan(strip::VOLUME), &[(0, open)])
        },
    );
    record(&mut s, "Hats", hats)
        .bus(Drums)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("A", &["0:64 0:48 .:16"])
        .pat("B", &["2:64 2:32 3:28 .:4"])
        .pat("C", &["4:64 4:32 5:24 .:8"])
        .pat("D", &["6:64 6:32 7:28 .:4"])
        // The strings begin: for four bars only the timer and the steam keep the time.
        .pat("E", &[".:64 8:32 9:24 .:8"])
        .pat("F", &[".:64 10:32 .:32"])
        .pat("J", &["12:64 14:32 15:24 .:8"])
        .pat("K", &["16:64 16:48 .:16"])
        .pat("L", &["18:64 18:32 19:24 .:8"])
        .pat("M", &["20:64 21:48 .:16"]);
    record(&mut s, "Cook", cook)
        .bus(Drums)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-16.0)
        .cave(-24.0)
        .pat("A", &["0:64 0:48 .:16"])
        .pat("B", &["2:64 2:32 3:16 2:12 .:4"])
        .pat("C", &["4:64 4:48 5:8 .:8"])
        .pat("D", &["6:64 6:48 7:12 .:4"])
        .pat("E", &["8:64 8:48 9:8 .:8"])
        .pat("F", &["10:64 10:32 .:32"])
        .pat("G", &["12:64 12:48 13:8 .:8"])
        .pat("H", &["14:64 14:48 15:8 .:8"])
        .pat("J", &["16:64 24:48 25:8 .:8"])
        .pat("K", &["18:64 18:48 .:16"])
        .pat("L", &["20:64 20:48 21:8 .:8"])
        .pat("M", &["22:64 22:48 .:16"]);
    record(&mut s, "Drummer", player)
        .bus(Drums)
        .mix(3.5, 0.0, 0.0, 0.0)
        .room(-18.0)
        .pat("F", &[".:96 0:32"])
        .auto(chan(strip::VOLUME), &[(0, 11.0)])
        .pat("G", &["4:64 4:48 7:8 .:8"])
        .auto(chan(strip::VOLUME), &[(0, 3.5)])
        .pat("H", &["8:64 8:48 11:8 .:8"])
        .pat("J", &["12:64 12:48 15:8 .:8"])
        .pat("K", &["16:64 16:48 .:16"])
        .pat("L", &["20:64 20:48 23:8 .:8"])
        .pat("M", &["28:32 26:32 24:48 .:16"]);
    record(&mut s, "Fills", fills)
        .bus(Drums)
        .mix(0.0, 0.0, 0.0, 0.0)
        .room(-12.0)
        .cave(-21.0)
        .pat("B", &[".:120 0:8"])
        .pat("C", &[".:120 2:8"])
        .pat("D", &[".:124 4:4"])
        .pat("E", &[".:120 6:8"])
        .pat("G", &[".:120 8:8"])
        .pat("J", &[".:120 10:8"])
        .pat("K", &[".:112 12:16"])
        .pat("L", &[".:120 16:8"]);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("B", &["C4n!:32 .:96"])
        .pat("E", &["C4nv60:32 .:96"])
        .pat("J", &["C4n!:64 C4nv50:64"])
        .pat("L", &["C4n!:64 C4nv80:64"])
        .pat("M", &["C4nv100:64 C4nv90:48 C4n!:16"]);

    // The robot. It speaks twice --------------------------------------------------------------------------------------

    // In bar 8, over nothing, and in bar 71, when the kettle is gone.
    s.play("Robot", voice::say("preheat", &[42.0, 49.0, 54.0]))
        .bus(Voice)
        .mix(-2.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:113 C4n!:15"]);
    s.play("Robot, more", voice::say("more_heat", &[42.0, 49.0, 54.0]))
        .bus(Voice)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("I", &[".:97 C4n!:15 .:16"]);

    // Bass ------------------------------------------------------------------------------------------------------------

    // It pushes between the kicks, once a beat, then twice, then three times. It sounds an octave deeper than it is written.
    let warm = |bar: f64| (230.0 * 3.6f64.powf(heat(bar))) as f32;
    let join = |bars: &[&str]| bars.join(" | ");
    let one = |last: &str| format!(". . F#2! . . . F#2! . . . F#2! . . . {last}! .");
    let two = |last: &str| format!(". . F#2! F#2v66' . . F#2! F#2v66' . . F#2! F#2v66' . . {last}");
    let three = |n: &str| spread(n, ". *v60' *! *v84' . *v60' *! *v84' . *v60' *! *v84' . *v60' *! *v84'");
    // Eight bars, F# F# D E.
    let pushes = |last: &str| {
        join(&[
            &three("F#2"),
            ". F#2v60' F#2! F#2v84' . F#2v60' F#2! F#2v84' . F#2v60' F#2! F#2v84' . F#2v60' A2! F#2v84'",
            &three("F#2"),
            ". F#2v60' F#2! F#2v84' . F#2v60' F#2! F#2v84' . F#2v60' F#2! E2v84' . E2v60' E2! E2v84'",
            &three("D2 D2 E2"),
            last,
        ])
    };
    // In bars 33, 57 and 81 a second half begins: there the chords climb, F# A D E, and the last beat leads on.
    let led = |n: &str, to: &str| {
        spread(&format!("{n}/{to}"), ". *v60' *! *v84' . *v60' *! *v84' . *v60' *! *v84' . *v60' +! +v84'")
    };
    let climb = join(&[
        &three("F#2"),
        &led("F#2", "E2"),
        &three("A2"),
        &led("A2", "E2"),
        &three("D2"),
        &led("D2", "E2"),
        &three("E2"),
        ". E2v60' E2! E2v84' . E2v60' E2! E2v84' .:8",
    ]);
    // From the roast on it knows the staircase: it pushes where the steps are, and in the hole it is silent or leads on.
    let up = |n: &str| spread(n, ". *v60' *! *v70' . . *v60' *! . *v60' *! . . *! *v84' *v60'");
    let down = |n: &str, last: &str| spread(n, &format!(". *v60' *! *v70' . . *v60' *! . *v60' *! . {last}"));
    bass::drive(&mut s, "Drive")
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat(
            "A",
            &[&join(&[
                &one("F#2"),
                &one("F#2"),
                &one("F#2"),
                &one("E2"),
                &one("F#2"),
                &one("F#2"),
                &one("A2"),
                ".:16",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(1.0)), (127, warm(9.0))])
        .pat(
            "B",
            &[&join(&[
                &two("F#2! F#2v66'"),
                &two("F#2! E2v84'"),
                &two("F#2! F#2v66'"),
                &two("A2! F#2v84'"),
                &two("F#2! F#2v66'"),
                &two("F#2! E2v84'"),
                &two("F#2! F#2v66'"),
                ". . F#2! F#2v66' . . F#2! F#2v66' . . A2! F#2v84' . . . .",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(9.0)), (127, warm(17.0))])
        .pat(
            "C",
            &[&join(&[
                &two("F#2! E2v84'"),
                &two("A2! F#2v84'"),
                &two("F#2! E2v84'"),
                ". . F#2! F#2v66' . . F#2! A2v66' . . A2! F#2v66' . . E2! E2v84'",
                &two("F#2! E2v84'"),
                &two("A2! F#2v84'"),
                &two("F#2! E2v84'"),
                ". . F#2! F#2v66' . . F#2! F#2v66' .:8",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(17.0)), (127, warm(25.0))])
        .pat("D", &[&pushes(". E2v60' E2! E2v84' . E2v60' E2! E2v84' . E2v60' E2! E2v84' . E2! E2! E2'")])
        .auto(inst(synth::CUTOFF), &[(0, warm(25.0)), (127, warm(33.0))])
        .pat("E", &[&climb])
        .auto(inst(synth::CUTOFF), &[(0, warm(33.0)), (127, warm(41.0))])
        // Below the pans it only marks the bars.
        .pat(
            "F",
            &["F#2!:6 .:10 | .:16 | F#2!:6 .:10 | .:16 | F#2!:6 .:2 F#2!:6 .:2 | F#2!:6 .:2 C3n!:6 .:2 | .:16 | .:16"],
        )
        .auto(inst(synth::CUTOFF), &[(0, 200.0), (95, 500.0)])
        .pat(
            "G",
            &[&join(&[
                &up("F#2"),
                &down("F#2", ". . . ."),
                &up("F#2"),
                &down("F#2", ". . E2! E2v84'"),
                &up("F#2"),
                &down("F#2", ". . . ."),
                &up("F#2"),
                ". F#2v60' F#2! F#2v70' . . F#2v60' F#2! . A2v60' A2! . . F#2! E2! .",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(49.0)), (127, warm(57.0))])
        .pat(
            "H",
            &[&join(&[
                &up("F#2"),
                &down("F#2", ". . . F#2v84'"),
                &up("A2"),
                &down("A2", ". . . E2v84'"),
                &up("D2"),
                &down("D2", ". . . D2v84'"),
                &up("E2"),
                ". E2v60' E2! E2v70' . . E2v60' E2! .:8",
            ])],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(57.0)), (127, warm(65.0))])
        // With the pans above it the chords climb once more.
        .pat("K", &[&climb])
        .auto(inst(synth::CUTOFF), &[(0, warm(81.0)), (127, warm(89.0))])
        // The motif between straight kicks, for two bars.
        .pat(
            "M",
            &[".:16 | .:16 \
               | . F#2v60' F#2! F#2v84' . F#2v60' F#2! A2v84' . G2nv60' G2n! G2nv84' . F#2v60' C3n! C3nv84' \
               | . F#2v60' F#2! F#2v84' . F#2v60' F#2! A2v84' . G2nv60' G2n! G2nv84' . F#2v60' C3n! C3nv84' \
               | .:16 | .:16 | .:16 | .:16"],
        )
        .auto(inst(synth::CUTOFF), &[(0, warm(97.0)), (111, warm(103.0))])
        .duck("Whip", -30.0, 5.0, 0.09);
    // From the biggest drop on the low string has the whole staircase, and this one waits.
    record(&mut s, "Low string", low_string)
        .bus(Bass)
        .mix(1.5, 0.0, 0.0, 0.0)
        .room(-20.0)
        .pat("J", &["0:128"])
        .pat("L", &["8:128"])
        .pat("M", &["16:128"])
        .duck("Whip", -25.0, 5.0, 0.06);

    // Music -----------------------------------------------------------------------------------------------------------

    // Four bars have a number on this record. Every section plays its own eight.
    let place = |k: u32| format!("{}:128", 2 * k);
    // Where the low string plays the staircase too, it gets the lows.
    let foot = |name: char| if "JLM".contains(name) { 190.0 } else { 30.0 };
    let seq = record(&mut s, "Sequence", sequence).fx(Filter, &[("type", 2.0), ("cutoff", 30.0), ("resonance", 0.0)]);
    ('A'..='M')
        .enumerate()
        .fold(seq, |p, (k, name)| {
            p.pat(&name.to_string(), &[&place(k as u32)]).fx_auto(0, "cutoff", &[(0, foot(name))])
        })
        .bus(Synth)
        .mix(3.0, 0.0, 0.0, 0.0)
        .room(-19.0)
        .cave(-22.0)
        .duck("Whip", -24.0, 4.0, 0.05);
    // The answer: a dub chord in the hole of the staircase. When the bass moves, it goes along.
    syn::stab_techno(&mut s, "Dub")
        .mix(-1.0, 0.0, 0.0, 0.0)
        .pat("C", &[".:16 | .:12 F#3!:2 .:2 | .:16 | .:12 F#3!:2 .:2 | .:16 | .:12 F#3!:2 .:2 | .:16 | .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (127, 1600.0)])
        .pat(
            "D",
            &[".:3 F#3!:2 .:11 | .:12 F#3!:2 .:2 | .:3 F#3!:2 .:11 | .:12 F#3!:2 .:2 \
               | .:3 B2!:2 .:11 | .:12 B2!:2 .:2 | .:3 C#3!:2 .:11 | .:12 C#3!:2 .:2"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 1500.0), (127, 3200.0)])
        .pat("F", &["F#3!:2 .:14 | .:16 | F#3!:2 .:14 | .:16 | .:16 | .:16 | .:16 | .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (64, 2500.0)])
        .pat(
            "H",
            &[".:3 F#3!:2 .:11 | .:12 F#3!:2 .:2 | .:3 F#3!:2 .:11 | .:12 F#3!:2 .:2 \
               | .:3 B2!:2 .:11 | .:12 B2!:2 .:2 | .:3 C#3!:2 .:11 | .:16"],
        )
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (127, 4500.0)]);
    // Strings: far behind the second half of a part. In the breakdown they climb the staircase, four times slower: its hole
    // is the bar in which somebody winds up the knob.
    syn::pad_cold(&mut s, "Strings")
        .duck("Robot, more", -34.0, 3.0, 0.25)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat("E", &["C#4,F#4:32 C#4,E4:32 D4,F#4:32 B3,E4:24 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 900.0), (119, 3500.0)])
        .pat("I", &["F#3,F#4:16 A3,A4:12 B3,B4:12 C#4,C#5:12 E4,E5:12 F#4,F#5:16 E4,E5:12 C#4,C#5:12 C4n,C5n:8 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 700.0), (64, 2600.0), (111, 7000.0)])
        .auto(chan(strip::VOLUME), &[(0, -13.0), (64, -8.0), (111, -4.0), (112, -4.0), (115, -40.0)])
        .pat("K", &["F#4,A4:32 E4,A4:32 F#4,A4:32 E4,B4:24 .:8"])
        .auto(inst(sampler::CUTOFF), &[(0, 2500.0), (119, 6000.0)]);
    syn::pad_dark(&mut s, "Pad")
        .duck("Robot, more", -34.0, 3.0, 0.25)
        .mix(-12.0, 0.0, 0.0, 0.0)
        .pat("I", &["F#2,C#3,A3:32 D3,F#3,A3:32 E3,G#3,B3:32 F#2,C#3,F#3:16 .:16"])
        .auto(inst(sampler::CUTOFF), &[(0, 500.0), (64, 1300.0), (111, 3200.0)]);
    record(&mut s, "Pans", pans)
        .bus(Synth)
        .duck("Whip", -28.0, 3.0, 0.08)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .room(-10.0)
        .cave(-17.0)
        .pat("F", &["0:32 2:32 4:32 .:32"])
        .auto(chan(strip::VOLUME), &[(0, 5.0)])
        .pat("K", &["6:32 8:32 6:32 8:16 .:16"])
        .pat("L", &["10:32 6:32 10:32 12:24 .:8"])
        .pat("M", &["4:32 .:32 6:32 8:16 .:16"]);

    // Effects ---------------------------------------------------------------------------------------------------------

    // Fire: the burner clicks for a beat and catches on the one. Later it only flares up.
    s.play("Burner", burner()).bus(Effects).mix(-1.0, 0.0, 0.0, 0.0).pat("A", &[".:124 C4n!:4"]);
    s.play("Flame", kitchen::burner(BPM).cut(BAR / 4.0, 2.0 * BAR))
        .bus(Effects)
        .mix(6.0, 0.0, 0.0, 0.0)
        .duck("Kick Hot", -30.0, 3.0, 0.16)
        .pat("D", &["C4nv60:64 .:64"])
        .pat("J", &["C4n!:64 .:64"]);
    record(&mut s, "Saw", saws)
        .bus(Effects)
        .mix(2.0, 0.0, 0.0, 0.0)
        .cave(-20.0)
        .pat("J", &[".:28 0:4 .:28 1:4 .:28 2:4 .:32"])
        .pat("K", &[".:28 3:4 .:28 4:4 .:28 5:4 .:16 16:16"])
        .pat("L", &[".:28 6:4 .:28 7:4 .:28 8:4 .:16 9:4 .:12"]);
    record(&mut s, "Once", once)
        .bus(Effects)
        .mix(3.0, 0.0, 0.0, 0.0)
        .cave(-18.0)
        .pat("A", &["0:32 .:80 2:16"])
        .pat("B", &[".:62 28:34 .:32"])
        .pat("C", &["3:16 .:96 4:16"])
        .pat("E", &[".:96 6:32"])
        .pat("F", &["18:32 .:96"])
        .pat("G", &[".:62 28:34 .:32"])
        .pat("I", &["8:128"])
        .pat("J", &["16:32 .:96"])
        .pat("K", &[".:112 24:16"])
        .pat("L", &["26:16 .:112"])
        .pat("M", &["20:32 .:80 22:16"]);

    s.desk.strip(Kick).drive = 3.5;
    s.desk.strip(Drums).gain = -1.5;
    s.desk.strip(Drums).drive = 4.0;
    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Drums).width = 1.3;
    s.desk.strip(Synth).drive = 3.0;
    s.desk.strip(Synth).duck = 5.0;
    s.desk.strip(Synth).width = 1.4;
    s.desk.strip(Voice).low_cut = 40.0;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.drive = 1.5;
    s.desk.sum.clip = 4.0;

    //                          kicks drums     fx  voc bass music      effects
    //                          rnd   slp       cra rob drv  seq        brn
    //                          |hot  |whp          |mor|low |dub       |flm
    //                          ||    ||vlv         ||  ||   ||str      ||saw
    //                          ||    |||hat        ||  ||   |||pad     |||once
    //                          ||    ||||cook      ||  ||   ||||pan    ||||
    //                          ||    |||||drm      ||  ||   |||||      ||||
    //                          ||    ||||||fil     ||  ||   |||||      ||||
    s.scene("pilot light", "    A-    A--AA--   -   A-  A-   A----      A--A");
    s.scene("flame", "          B-    B-BBB-B   B   --  B-   B----      ---B");
    s.scene("flame, chord", "   C-    C-CCC-C   -   --  C-   CC---      ---C");
    s.scene("simmer", "         B-    B-DDD-D   B   --  D-   DD---      -D--");
    s.scene("simmer, strings", "C-    C-EEE-E   E   --  E-   EDE--      ---E");
    s.scene("glass door", "     F-    ---FFF-   -   --  F-   FF--F      A--F");
    s.scene("roast", "          B-    -BG-GGG   B   --  G-   G----      ---G");
    s.scene("roast, chord", "   C-    -CH-HH-   E   --  H-   HHE--      ----");
    s.scene("the knob", "       --    -------   -   -I  --   I-II-      ---I");
    s.scene("high heat", "      -J    JB-JJJJ   J   --  -J   J----      -JJJ");
    s.scene("high heat, pans", "-K    KC-KKKK   E   --  K-   K-K-K      --KK");
    s.scene("boiling", "        -J    JB-LLLL   L   --  -L   L---L      -DLL");
    s.scene("boiling over", "   -M    MM-MMM-   M   --  MM   M---M      ---M");
    s.song(&[
        (Intro, "pilot light", 8),
        (Drop, "flame", 8),
        (Main, "flame, chord", 8),
        (Main, "simmer", 8),
        (Main, "simmer, strings", 8),
        (Breakdown, "glass door", 8),
        (Drop, "roast", 8),
        (Main, "roast, chord", 8),
        (Breakdown, "the knob", 8),
        (Drop, "high heat", 8),
        (Main, "high heat, pans", 8),
        (Drop, "boiling", 8),
        (Main, "boiling over", 8),
    ]);
    s
}
