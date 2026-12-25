//! The robot and the chainsaw, by which one knows this soundtrack. The robot speaks through the vocoder of `sound.rs`. In
//! `saw_talk` the motor of the chainsaw takes the place of the robot's saw waves.
//!
//! Words are the names of `samples/*.wav`. Notes are MIDI numbers as in `hz`: 29 is F1, 41 is F2. Every sound begins at
//! once, so that it sits where it is written.
use super::List;
use crate::desk::Bus;
use crate::dsp::{Osc, Rng, SR, Shape, Sound, Squash, Svf, amp, fall, frames, glide, hz, rise};
use crate::notation::{Part, Score, inst};
use crate::sound::{Speech, motor, path, reeds, saw};
use crate::space::{ROOM, Room};
use pf_model::{modulation, sampler};
use std::f64::consts::TAU;

pub const LIST: List = &[
    ("threat", || threat(&[41.0, 48.0, 53.0], 0.8, 1.592)),
    ("saw_bass", || saw_bass(29.0)),
    ("saw_gate", || saw_gate("X-ox-oxoX-oxx-X-", 146.0, 29.0)),
    ("saw_die", || saw_die(3.4)),
    ("say", || say("ultraqooked", &[41.0, 48.0, 53.0])),
    ("say_order", || say("order_up", &[41.0, 48.0, 53.0])),
    ("choir", || choir("ultraqooked", &[41.0, 48.0, 53.0, 56.0, 60.0])),
    ("whisper", || whisper("stay_sharp")),
    ("chop", || chop("ultraqooked", "3-.3-.3-3-.3-.3-|1-.2-.3---......", 146.0, 41.0)),
    ("hook", || hook(146.0, 41.0)),
    ("saw_talk", || saw_talk("ultraqooked", 41.0)),
    ("saw_rev", || saw_rev(8.0, 146.0, 29.0)),
    ("saw_hit", saw_hit),
];

// Tools -------------------------------------------------------------------------------------------------------------

/// The motif of the soundtrack, 1 1 b3 b2 1 b5, in semitones above the root: a note per syllable where the robot sings.
const MOTIF: [f64; 6] = [0.0, 0.0, 3.0, 1.0, 0.0, 6.0];
/// Around every voice: a dark plate, a moment late and without any lows, so that the words stay in front of it.
const BOOTH: Room =
    Room { gap: 0.045, bloom: 0.015, decay: [0.8, 1.5, 1.2, 0.5], low: 400.0, high: 4800.0, early: (0, 0.0) };
/// Far behind the voices: a hall that leaves the depth to the kick.
const HALL: Room =
    Room { gap: 0.055, bloom: 0.050, decay: [2.0, 3.6, 2.4, 1.0], low: 330.0, high: 4200.0, early: (0, 0.0) };
/// Behind the end of every word: silence.
const NEVER: f64 = 1e6;
/// Seconds of a sixteenth.
fn step(bpm: f64) -> f64 {
    15.0 / bpm
}
/// Two copies that drift in time and so in pitch, one on each side: what a chorus adds to a sound, without the sound.
fn drift(s: &Sound, depth: f64, rate: f64) -> Sound {
    Sound::stereo(s.seconds(), |t| {
        [0usize, 1].map(|side| {
            let wave = (TAU * (rate * t + 0.5 * side as f64)).sin();
            let at = ((t - 0.013 - depth * wave) * SR).max(0.0);
            let x = |k: usize| s.0.get(k).map_or(0.0, |x| x[side] as f64);
            let k = at as usize;
            x(k) + (x(k + 1) - x(k)) * at.fract()
        })
    })
}
/// Cuts the silence behind the last echo, and brings the peak to -1 dB.
fn done(s: Sound) -> Sound {
    let s = s.peak_to(-1.0);
    let end = s.0.iter().rposition(|x| x[0].abs().max(x[1].abs()) > 0.0012).map_or(0, |i| i + 1);
    let seconds = end as f64 / SR;
    s.cut(0.0, seconds).fade_out(0.15f64.min(seconds / 2.0))
}
/// Where notes begin and how many sixteenths they last, from a pattern with `-` to hold and `.` for silence.
fn hits(pattern: &str) -> Vec<(char, f64, f64)> {
    let steps: Vec<char> = pattern.chars().filter(|c| !" |".contains(*c)).collect();
    let held = |i: usize| 1 + steps[i + 1..].iter().take_while(|c| **c == '-').count();
    let starts = steps.iter().enumerate().filter(|(_, c)| !"-.".contains(**c));
    starts.map(|(i, c)| (*c, i as f64, held(i) as f64)).collect()
}
fn length(pattern: &str) -> f64 {
    pattern.chars().filter(|c| !" |".contains(*c)).count() as f64
}

// The robot ---------------------------------------------------------------------------------------------------------

/// What the robot has for a throat: saws on the notes, the motor of the chainsaw on the lowest of them, and breath, all
/// through a valve. Saws alone sound like a toy.
fn throat(notes: &[f64], seconds: f64, bend: impl Fn(f64) -> f64) -> Sound {
    let saws = reeds(seconds, notes, 8.0, &bend).peak_to(0.0);
    let grit = motor(seconds, |t| 0.5 * hz(notes[0] + bend(t))).peak_to(0.0);
    let mut rng = Rng::new(11);
    let breath = Sound::stereo(seconds, |_| [rng.white(), rng.white()]).high_pass(1800.0).peak_to(0.0);
    saws.add(&grit, 0.0, -2.0).add(&breath, 0.0, -17.0).peak_to(0.0).drive(Shape::Tube, 10.0)
}
/// The robot in front, without a room: one voice on the chord, its chest an octave deeper, both of them once more through a
/// broken amplifier, and far behind, on both sides, another one an octave higher.
pub fn front(v: &Speech, notes: &[f64], seconds: f64, at: impl Fn(f64) -> f64, bend: impl Fn(f64) -> f64) -> Sound {
    let up: Vec<f64> = notes.iter().map(|n| n + 12.0).collect();
    let main = v.by(&throat(notes, seconds, &bend), &at, 1.0, -8.0).peak_to(0.0);
    let deep = reeds(seconds, &[notes[0] - 12.0, notes[0]], 3.0, &bend);
    let chest = v.by(&deep, &at, 1.0, -60.0).low_pass(300.0).mono().peak_to(0.0);
    let dirt = main.clone().add(&chest, 0.0, -6.0).high_pass(130.0).peak_to(0.0).drive(Shape::Tube, 22.0);
    let dirt = dirt.low_pass(5000.0).peak_to(0.0);
    let high = v.by(&reeds(seconds, &up, 16.0, &bend), &at, 1.04, -20.0).high_pass(600.0).peak_to(0.0);
    main.add(&chest, 0.0, -1.0).add(&dirt, 0.0, -5.0).add(&drift(&high, 0.004, 0.8), 0.0, -10.0)
}
/// Two robots per note and two deeper ones below them. Each has a head of its own, and none is quite in time or in tune:
/// `loose` says how far they stray, 1 is a choir.
pub fn crowd(
    v: &Speech,
    notes: &[f64],
    seconds: f64,
    loose: f64,
    at: impl Fn(f64) -> f64,
    bend: impl Fn(f64) -> f64,
) -> Sound {
    let mut rng = Rng::new(4);
    let mut all = Sound::silence(seconds);
    let monks = [(notes[0] - 12.0, 0.84), (notes[0], 0.88)];
    let others = notes.iter().flat_map(|n| [(*n, 0.86), (*n, 1.1)]);
    for (i, (n, head)) in monks.into_iter().chain(others).enumerate() {
        let (head, late, wobble) = (head + 0.14 * rng.unit(), 0.055 * loose * rng.unit(), 4.0 + 2.0 * rng.unit());
        // Nobody finds his note at once, and nobody keeps it.
        let (from, slow) = (5.0 * (rng.unit() - 0.7), TAU * rng.unit());
        let own = |t: f64| {
            let sway = 0.17 * (TAU * wobble * t).sin() + 0.15 * (TAU * 0.6 * t + slow).sin();
            bend(t) + loose * (sway + from * fall((t - late).max(0.0), 0.35))
        };
        let side = if i % 2 == 0 { 0.8 } else { -0.8 } * if n < 48.0 { 0.2 } else { 1.0 };
        let hiss = if i % 3 == 0 { -13.0 } else { -60.0 };
        let one = v.by(&throat(&[n], seconds, own), |t| at((t - late).max(0.0)), head, hiss);
        all = all.add(&one.pan(side), 0.0, if i < 2 { 4.0 } else { 0.0 });
    }
    let all = all.high_pass(140.0).eq(300.0, 0.7, -4.0).eq(2800.0, 0.6, 3.0).peak_to(0.0);
    let dirt = all.clone().drive(Shape::Tube, 20.0).low_pass(4500.0).peak_to(0.0);
    let all = all.add(&dirt, 0.0, -5.0);
    let wide = drift(&all, 0.005, 0.35).high_pass(400.0);
    let glue = Squash { threshold: -16.0, ratio: 3.0, attack: 0.01, release: 0.15 };
    all.add(&wide, 0.0, -6.0).peak_to(0.0).squash(glue).peak_to(0.0)
}
/// One in front, who says the words, and a few close behind him: one robot alone sounds flat.
fn speak(v: &Speech, notes: &[f64], seconds: f64, at: impl Fn(f64) -> f64, bend: impl Fn(f64) -> f64) -> Sound {
    let behind = crowd(v, notes, seconds, 0.4, &at, &bend);
    front(v, notes, seconds, at, bend).peak_to(0.0).add(&behind, 0.0, -4.0)
}
/// The end of every voice: no mud and no box, but words, one level, a warm overdrive, and the plate.
fn voice(s: Sound, plate: f64) -> Sound {
    let s = s.high_pass(90.0).lows(290.0, 5.0).eq(800.0, 0.6, -5.0).eq(3400.0, 0.6, 3.5).peak_to(0.0);
    let s = s.squash(Squash { threshold: -16.0, ratio: 4.0, attack: 0.006, release: 0.08 }).peak_to(0.0);
    s.drive(Shape::Tube, 7.0).space(&BOOTH, plate)
}
/// When the syllables of a word begin that is spoken as `at` says, and when the last vowel ends.
fn beats(v: &Speech, seconds: f64, at: impl Fn(f64) -> f64) -> (Vec<f64>, f64) {
    let looks = || (0..(seconds * 1000.0) as usize).map(|i| i as f64 / 1000.0);
    let starts = v.syllables().iter().filter_map(|s| looks().find(|t| at(*t) >= *s)).collect();
    (starts, looks().filter(|t| v.sung(at(*t)) > 0.3).last().unwrap_or(seconds))
}
/// How the pitch moves through a word: every syllable is the next note of `tune`, reached from below, and the last one
/// falls by `down` semitones as the power leaves it.
fn melody(tune: &[f64], (starts, end): (Vec<f64>, f64), down: f64) -> impl Fn(f64) -> f64 {
    let last = starts.last().copied().unwrap_or(0.0);
    let (from, long) = (last + 0.45 * (end - last), 0.55 * (end - last));
    move |t| {
        let k = starts.partition_point(|s| *s <= t).saturating_sub(1);
        let near = t - starts.get(k).copied().unwrap_or(0.0);
        tune[k % tune.len()] - 5.0 * fall(near, 0.13) - down * rise(t - from, long)
    }
}
fn chord(note: f64) -> [f64; 3] {
    [note, note + 7.0, note + 12.0]
}

/// The robot says a word on a chord, finished: for breaks, for answers to a riff, once in eight bars. It is cold: one
/// note, at the third syllable the one a semitone above it, and at the end down. The lowest note should lie between 36
/// and 48, or the words get lost.
pub fn say(word: &str, notes: &[f64]) -> Sound {
    let v = Speech::of(word);
    let (seconds, at) = v.held(1.3);
    let tune = melody(&[0.0, 0.0, 1.0], beats(&v, seconds, &at), 8.0);
    done(voice(speak(&v, notes, seconds, &at, tune), -12.0).space(&HALL, -14.0))
}

/// A crowd of robots in a dark hall, slower, monks below them, and one in front who says the words. Give it a wide chord of
/// four or five notes: it is a pad that speaks.
pub fn choir(word: &str, notes: &[f64]) -> Sound {
    let v = Speech::of(word);
    let (long, at) = v.held(2.1);
    let seconds = long + 0.1;
    let tired = |t: f64| -2.0 * rise(t - long + 0.45, 0.5);
    let all = crowd(&v, notes, seconds, 1.0, &at, tired).space(&HALL, -3.0).peak_to(0.0);
    let first = voice(front(&v, &notes[..1], seconds, &at, tired), -60.0).peak_to(0.0);
    done(all.add(&first, 0.0, -4.0))
}

/// Only breath, close to both ears, and a dark hall far behind it: for a break, or right before a drop.
pub fn whisper(word: &str) -> Sound {
    let v = Speech::of(word).soft();
    let (seconds, at) = v.held(1.35);
    // Three times, one at each ear, and never quite together.
    let one = |seed: u64, late: f64, head: f64| {
        let mut rng = Rng::new(seed);
        let breath = Sound::new(seconds + 0.05, |_| rng.white());
        v.by(&breath, |t| at((t - late).max(0.0)), head, -11.0).peak_to(0.0)
    };
    let x = one(31, 0.0, 1.05).pan(-0.7).add(&one(77, 0.019, 0.97).pan(0.7), 0.0, -1.0);
    let x = x.add(&one(5, 0.007, 0.8), 0.0, -4.0).high_pass(150.0).eq(330.0, 0.7, 5.0).eq(1100.0, 0.8, -3.0);
    let x = x.highs(5200.0, -7.0).peak_to(0.0);
    let x = x.squash(Squash { threshold: -24.0, ratio: 4.0, attack: 0.003, release: 0.07 }).peak_to(0.0);
    done(x.drive(Shape::Tube, 9.0).space(&BOOTH, -13.0).space(&HALL, -12.0))
}

/// A word in pieces, in time. `pattern` has a character per sixteenth: `1` starts at the first syllable, `2` at the second,
/// `-` lets it go on, `.` is silence. "3-.3-.3-1-2-3---" on "ultraqooked" is cook, cook, cook, ultra-cooked. Syllables that
/// begin with a consonant cut best. The pieces climb along the motif, a filter opens over them, and the last one flies off
/// in echoes.
pub fn chop(word: &str, pattern: &str, bpm: f64, note: f64) -> Sound {
    let v = Speech::of(word);
    let starts = v.syllables();
    let ends: Vec<f64> = starts.iter().skip(1).copied().chain([v.seconds() - 0.04]).collect();
    let len = step(bpm);
    let mut points = vec![(0.0, NEVER)];
    let mut begins: Vec<f64> = vec![];
    for (c, at, held) in hits(pattern) {
        let k = (c.to_digit(10).unwrap_or(1) as usize).clamp(1, starts.len()) - 1;
        // The mouth has to close before it can say a T or a K.
        let (t, long) = (at * len, held * len - 0.045);
        // A syllable that nearly fits is said faster, so that it keeps its end.
        let all = ends[k] - starts[k];
        let fast = if long < all && long > 0.5 * all { all / long } else { 1.0 };
        points.extend([(t, NEVER), (t, starts[k]), (t + long, starts[k] + long * fast), (t + long, NEVER)]);
        begins.push(t);
    }
    let last = begins.last().copied().unwrap_or(0.0);
    let near = |t: f64| begins.partition_point(|b| *b <= t).saturating_sub(1);
    let bend = |t: f64| {
        MOTIF[near(t) % 6] - 5.0 * fall(t - begins[near(t)], 0.1) - 7.0 * rise(t - last - 2.0 * len, 2.0 * len)
    };
    let all = length(pattern) * len;
    let mut filter = [Svf::default(); 2];
    // Every piece begins hard.
    let s = speak(&v, &chord(note), all + 0.05, path(points), bend).peak_to(0.0).map(|t, x| {
        let hard = fall(t - begins[near(t)], 0.3);
        let open = glide(t, 1500.0, 9000.0, last.max(len)) * (1.0 + 0.8 * hard);
        [0, 1].map(|i| filter[i].run(x[i], open, 1.1)[0] * (0.55 + 0.45 * hard))
    });
    let away = s.clone().cut(last, all - last).high_pass(400.0).echoes(3.0 * len, 4, 4.0);
    let away = away.map(|t, x| x.map(|x| x * rise(t - 2.0 * len, len)));
    done(voice(s.add(&away, last, -5.0), -13.0))
}

/// The call of this soundtrack, two bars: the robots sing "ultra cooked" in the first, the chainsaw answers in the second. The
/// syllables fall on 3+3+2 sixteenths and on the notes 1 1 b3, then b2 1 b5 above `note`. "Cooked" is held until its K
/// and its T, which are the fourth beat. The rest of the bar belongs to the riff.
pub fn hook(bpm: f64, note: f64) -> Sound {
    let v = Speech::of("ultraqooked");
    let step = step(bpm);
    let bar = 16.0 * step;
    let k = v.syllables();
    let (tra, cooked, end) = (3.0 * step, 6.0 * step, 12.0 * step);
    // Where in the bar which moment of the speech is heard. The mouth closes before a T or a K.
    let word = path(vec![
        (0.0, k[0]),
        (0.05, k[0] + 0.05),
        (tra - 0.045, k[0] + 0.25),
        (tra - 0.045, NEVER),
        (tra, NEVER),
        (tra, k[1]),
        (tra + 0.08, k[1] + 0.085),
        (cooked - 0.045, k[1] + 0.33),
        (cooked - 0.045, NEVER),
        (cooked, NEVER),
        (cooked, k[2]),
        (cooked + 0.065, k[2] + 0.065),
        (end - 0.05, k[2] + 0.27),
        (end, k[2] + 0.32),
        (end + 0.06, k[2] + 0.385),
        (end + 0.18, k[2] + 0.51),
        (end + 0.18, NEVER),
    ]);
    let at = |t: f64| if t < 2.0 * bar { word(t % bar) } else { NEVER };
    // Every note is reached from below, and in the last one the power goes.
    let bend = |t: f64| {
        let x = t % bar;
        let (i, from) = if x < tra {
            (0, 0.0)
        } else if x < cooked {
            (1, tra)
        } else {
            (2, cooked)
        };
        let last = if t < bar { 0.0 } else { rise(x - 9.0 * step, 3.0 * step) };
        MOTIF[i + if t < bar { 0 } else { 3 }] - 5.0 * fall(x - from, 0.13) - 9.0 * last
    };
    let robots = speak(&v, &chord(note), 2.0 * bar, at, bend).peak_to(0.0);
    let robots = robots.map(|t, x| x.map(|x| x * if t < bar { 1.0 } else { 0.4 }));
    let answer = |t: f64| if t < bar { NEVER } else { at(t) };
    let motor = growl(&v, note, 2.0 * bar + 0.4, &[bar, bar + tra, bar + cooked], answer, bend).fade_out(0.4);
    let motor = motor.peak_to(0.0).map(|t, x| x.map(|x| x * rise(t - bar, 0.003)));
    done(voice(robots.add(&motor, 0.0, 0.0), -13.0).space(&HALL, -13.0))
}

// The chainsaw ------------------------------------------------------------------------------------------------------

/// A sound of the chainsaw as it is in the game.
fn raw(name: &str) -> Sound {
    let s = saw(name);
    Sound(s.frames).speed(s.rate as f64 / SR)
}
/// How the motor follows the trigger: `want` is the throttle, and it needs `up` seconds to run up and `down` to fall back.
fn throttle(seconds: f64, up: f64, down: f64, want: impl Fn(f64) -> f64) -> impl Fn(f64) -> f64 {
    let mut now = 0.0;
    let v: Vec<f64> = (0..frames(seconds) + 2)
        .map(|i| {
            let w = want(i as f64 / SR);
            now += (w - now) / (SR * if w > now { up } else { down });
            now
        })
        .collect();
    move |t| v[((t * SR) as usize).min(v.len() - 1)]
}

/// The motor speaks. Every syllable, there are `pulls` of them, is a pull at the trigger: it roars up from two octaves
/// below, far over the note and back to it as the chain bites, and before the next one it falls and sputters.
fn growl(
    v: &Speech,
    note: f64,
    seconds: f64,
    pulls: &[f64],
    at: impl Fn(f64) -> f64,
    bend: impl Fn(f64) -> f64,
) -> Sound {
    let trigger = |t: f64| {
        let released = pulls.iter().any(|p| (p - 0.12..p - 0.01).contains(&t));
        if v.loud(at(t)) > 0.12 && !released { 1.0 } else { 0.0 }
    };
    let pull = throttle(seconds, 0.05, 0.07, trigger);
    let load = throttle(seconds, 0.24, 0.05, trigger);
    let turn = |t: f64| hz(note + bend(t)) * 2f64.powf(2.2 * pull(t) - 2.2 + 0.85 * pull(t) * (1.0 - load(t)));
    let run = motor(seconds, turn).peak_to(0.0);
    let half = motor(seconds, |t| turn(t) * 0.5).peak_to(0.0);
    // It fires twice per turn: the same pitch once more, as clean as it gets, so that the vowels have something to shape.
    let mut o = Osc::default();
    let edge = Sound::new(seconds, |t| o.saw(2.0 * turn(t)));
    let tone = run.clone().drive(Shape::Clip, 12.0).add(&half.clone().drive(Shape::Clip, 12.0), 0.0, -4.0);
    let words = v.by(&tone.add(&edge, 0.0, -6.0), &at, 0.96, -8.0).peak_to(0.0);
    let dirt = words.clone().high_pass(150.0).peak_to(0.0).drive(Shape::Tube, 20.0).low_pass(5000.0).peak_to(0.0);
    // The motor as it is: its exhaust below the words, its chain above them, and all of it between them. For S, K and T
    // it holds its breath.
    let bare = run.add(&half, 0.0, -3.0).high_pass(110.0).peak_to(0.0).drive(Shape::Tube, 13.0).peak_to(0.0);
    let still = |t: f64| 1.0 - (v.loud(at(t)) - v.sung(at(t))).clamp(0.0, 0.8);
    let exhaust = bare.clone().low_pass(300.0).peak_to(0.0).map(|t, x| x.map(|x| x * (0.2 + 0.8 * pull(t)) * still(t)));
    let chain = bare.clone().high_pass(2400.0).peak_to(0.0).map(|t, x| x.map(|x| x * pull(t) * still(t)));
    let pause = bare.map(|t, x| x.map(|x| x * (0.4 + 0.6 * pull(t)) * (1.0 - v.loud(at(t))).max(0.0)));
    words.add(&dirt, 0.0, -5.0).add(&exhaust, 0.0, -5.0).add(&chain, 0.0, -10.0).add(&pause, 0.0, -1.0)
}

/// The chainsaw says a word, on the motif. The signature of the soundtrack: keep it for the moments that count, and give it
/// room, best a bar without drums. `note` is best between 36 and 43, where a motor at full throttle has its place.
pub fn saw_talk(word: &str, note: f64) -> Sound {
    let v = Speech::of(word);
    let (long, at) = v.held(1.6);
    let seconds = long + 0.6;
    let at = |t: f64| if t < long { at(t) } else { NEVER };
    let said = beats(&v, long, at);
    let x = growl(&v, note, seconds, &said.0.clone(), at, melody(&MOTIF, said, 10.0)).fade_in(0.003).fade_out(0.4);
    let wide = drift(&x, 0.003, 0.7).high_pass(500.0);
    let x = x.add(&wide, 0.0, -7.0).high_pass(125.0).eq(250.0, 0.8, -4.5).highs(2600.0, 2.0);
    done(voice(x, -16.0).space(&ROOM, -15.0).space(&HALL, -13.0))
}

/// The motor runs up for so many beats, pulled once in every beat, and is at its height exactly where the next bar begins,
/// `note` in its throat. There it stops dead, and a dark hall answers for two seconds.
pub fn saw_rev(beats: f64, bpm: f64, note: f64) -> Sound {
    let beat = 60.0 / bpm;
    let all = beats * beat;
    let turn = |t: f64| {
        let x = (t / all).min(1.0);
        let pull = 1.2 * (1.0 - x) * fall(t % beat, 0.7 * beat);
        hz(note) * 2f64.powf(2.2 * x.powi(2) - 0.6 - pull)
    };
    // The same motor three times, an octave apart: the deep one keeps the weight when the others scream.
    let layer = |ratio: f64| motor(all, |t| turn(t) * ratio).peak_to(0.0).drive(Shape::Clip, 12.0);
    let run = layer(1.0).add(&layer(0.5), 0.0, 1.0).add(&layer(2.01), 0.0, -9.0).peak_to(0.0);
    let mut o = Osc::default();
    let drone = Sound::new(all, |t| o.saw(turn(t) * 0.5)).low_pass(400.0).peak_to(0.0);
    let mut rng = Rng::new(9);
    let mut wind = [Svf::default(); 2];
    let wind = Sound::stereo(all, |t| {
        let open = glide(t, 250.0, 9000.0, all);
        [0, 1].map(|i| wind[i].run(rng.white(), open, 1.2)[1])
    });
    let mut filter = [Svf::default(); 2];
    let run = run.add(&drone, 0.0, -4.0).map(|t, x| {
        let open = glide(t, 500.0, 6000.0, all);
        // Sixteenths, deeper and deeper.
        let gate = 1.0 - 0.75 * (t / all).powi(2) * (1.0 - fall(t % (beat / 4.0), 0.25 * beat));
        let g = amp(-15.0 + 15.0 * t / all) * gate;
        [0, 1].map(|i| filter[i].run(x[i], open, 1.4)[0] * g)
    });
    // The lows leave slowly, and what is left goes to the sides.
    let mut thin = [Svf::default(); 2];
    let run = run.peak_to(0.0).drive(Shape::Tube, 12.0).lows(260.0, 2.0).eq(3000.0, 0.7, -6.0).map(|t, x| {
        let low = glide(t, 45.0, 190.0, all);
        [0, 1].map(|i| thin[i].run(x[i], low, 0.7)[2])
    });
    let run = run.fade_out(0.004);
    let grows = |s: Sound, by: f64| s.map(|t, x| x.map(|x| x * (t / all).min(1.0).powf(by)));
    let wide = grows(drift(&run, 0.006, 0.9).high_pass(250.0), 0.9);
    let hall = grows(run.clone().only_space(&HALL), 1.4).peak_to(0.0);
    let s = run.add(&wide, 0.0, -1.0).add(&grows(wind, 1.5), 0.0, -8.0).peak_to(0.0);
    let s = s.add(&hall, 0.0, -4.0).peak_to(0.0).drive(Shape::Tanh, 5.0);
    // Behind the bar line the hall makes way for the drop.
    done(s.map(|t, x| x.map(|x| x * if t < all { 1.0 } else { 0.7 * fall(t - all, 2.4) })))
}

/// One bite into steel: an accent for the first beat, or for a full stop.
pub fn saw_hit() -> Sound {
    let mut o = Osc::default();
    let blow = Sound::new(0.7, |t| {
        o.sine(38.0 + 60.0 * fall(t, 0.5) + 190.0 * fall(t, 0.06), 0.0) * rise(t, 0.001) * fall(t, 0.75)
    });
    // The trigger pulled and let go: up in no time, and down within a fifth of a second.
    let bark = |ratio: f64| {
        let turn = |t: f64| ratio * if t < 0.03 { 210.0 } else { glide(t - 0.03, 210.0, 52.0, 0.2) };
        motor(0.6, turn).map(|t, x| x.map(|x| x * fall((t - 0.17).max(0.0), 0.5))).peak_to(0.0).drive(Shape::Clip, 14.0)
    };
    // The chain tears at the metal, tooth by tooth.
    let teeth = |speed: f64| {
        let tear = |t: f64| 0.35 + 0.65 * fall(t % 0.028, 0.05);
        raw("metal").speed(speed).map(|t, x| x.map(|x| x * tear(t) * fall(t, 0.6))).peak_to(0.0).drive(Shape::Clip, 6.0)
    };
    // The very first moment belongs to the steel.
    let spark = raw("metal").high_pass(2500.0).map(|t, x| x.map(|x| x * fall(t, 0.06))).peak_to(0.0);
    let x = bark(1.0).add(&bark(0.5), 0.0, 0.0).add(&teeth(0.75), 0.0, -3.0).add(&teeth(0.5), 0.0, -4.0);
    let x =
        x.high_pass(95.0).eq(190.0, 0.8, 2.0).eq(3200.0, 0.6, 3.0).peak_to(0.0).drive(Shape::Clip, 8.0).peak_to(0.0);
    let x = x.add(&spark, 0.0, -2.0).add(&blow, 0.0, 1.0).peak_to(0.0).drive(Shape::Tanh, 4.0);
    // The hall answers without its own hollow ring.
    let hall = x.clone().only_space(&HALL).eq(480.0, 0.7, -3.0).highs(3000.0, 2.0);
    let s = x.space(&ROOM, -8.0).add(&hall, 0.0, -5.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -21.0, ratio: 4.0, attack: 0.018, release: 0.16 }).peak_to(0.0);
    done(s.drive(Shape::Tanh, 5.0).low_pass(11_000.0).map(|t, x| x.map(|x| x * fall((t - 1.0).max(0.0), 2.4))))
}

/// The robot says "ultra qooked" as if the hall belonged to it. "Qooked" begins after `cooked` seconds, and after `all`
/// seconds everything is cut off dead, the hall too: there the drop begins. The first word is on the root and the second a
/// tritone below it, the last note of the hook. Its head is large and its breath slow; below it stand a clean sub and the
/// motor, which has stopped caring.
pub fn threat(notes: &[f64], cooked: f64, all: f64) -> Sound {
    let v = Speech::of("ultraqooked");
    let u = |x: f64| x * cooked;
    // Vowels are held, consonants keep their time: only so a slow word stays a word.
    let course = [
        (0.0, 0.02),
        (u(0.38), 0.25),
        (u(0.59), 0.42),
        (u(0.85), 0.64),
        (u(0.90), 0.70),
        (u(0.90), NEVER),
        (cooked - 0.03, NEVER),
        (cooked - 0.03, 1.03),
        (cooked + 0.055, 1.115),
        (cooked + 0.375, 1.285),
        (cooked + 0.445, 1.355),
        (cooked + 0.51, 1.42),
        (cooked + 0.565, 1.475),
        (cooked + 0.63, 1.54),
        (cooked + 0.63, NEVER),
    ];
    let seconds = cooked + 0.66;
    let at = path(course.to_vec());
    let said = beats(&v, seconds, &at);
    let tune = melody(&[0.0, 0.0, -6.0], said, 3.0);
    // Three heads that say the same: a large one in front, a larger one below it, and a crowd at the walls.
    let front = front(&v, notes, seconds, &at, &tune).peak_to(0.0);
    let below: Vec<f64> = notes.iter().map(|n| n - 12.0).collect();
    let giant = v.by(&throat(&below, seconds, &tune), &at, 0.82, -30.0).peak_to(0.0).drive(Shape::Tube, 12.0);
    let giant = giant.high_pass(70.0).low_pass(1300.0).peak_to(0.0);
    let behind = crowd(&v, notes, seconds, 0.3, &at, &tune).high_pass(300.0);
    let words = front.add(&giant, 0.0, -5.0).add(&behind, 0.0, -9.0).peak_to(0.0);
    let words = words.high_pass(80.0).lows(260.0, 3.5).eq(750.0, 0.6, -4.0).eq(2400.0, 0.7, 5.0).highs(5500.0, -2.0);
    let words = words.peak_to(0.0).squash(Squash { threshold: -16.0, ratio: 4.0, attack: 0.006, release: 0.07 });
    let words = words.peak_to(0.0).drive(Shape::Tube, 8.0).peak_to(0.0);
    // The hall is dark and answers late. It makes way while the mouth is open, or the word would drown in it, and stands there
    // as large as it is when the word is over.
    let mut near = 0.0f64;
    let hall = words.clone().only_space(&HALL).high_pass(150.0).peak_to(0.0).map(|t, x| {
        let open = if at(t) < NEVER / 2.0 { v.loud(at(t)).min(1.0) } else { 0.0 };
        near += (open - near) / (SR * if open > near { 0.004 } else { 0.07 });
        x.map(|x| x * amp(-16.0 * near.sqrt()))
    });
    // What lies below: F1 under the first word, B1 under the second, and down.
    let mut o = Osc::default();
    let floor = |t: f64| {
        let slide = 6.0 * rise(t - cooked + 0.03, 0.06) - 13.0 * rise(t - cooked - 0.25, 0.5);
        hz(notes[0] - 12.0 + slide)
    };
    let sub = Sound::new(all, |t| {
        let blow = 0.55 + 0.45 * fall(t, 0.5) + if t > cooked { 0.45 * fall(t - cooked, 0.5) } else { 0.0 };
        // It is gone a moment before the end: only the hall is left, so that the drop finds an empty floor.
        o.sine(floor(t), 0.0) * rise(t, 0.006) * blow * rise(all - 0.08 - t, 0.09)
    });
    let sub = sub.peak_to(0.0).drive(Shape::Tube, 5.0).low_pass(150.0).peak_to(0.0);
    let idle = motor(all, |t| hz(notes[0] - 12.0) * (0.5 + 0.35 * (t / all).powi(2))).peak_to(0.0);
    let idle = idle.drive(Shape::Clip, 10.0).high_pass(70.0).low_pass(520.0).peak_to(0.0);
    let s = words.add(&hall, 0.0, -2.5).add(&sub, 0.0, -8.0).add(&idle, 0.0, -13.0).peak_to(0.0);
    s.drive(Shape::Tanh, 3.0).cut(0.0, all).fade_out(0.012).peak_to(-1.0)
}

/// Seconds until `saw_bass` runs evenly. From there on it can be looped.
const BITE: f64 = 0.5;
/// Seconds that it fades at the end.
const LEAVE: f64 = 0.04;

/// The motor as a bass, tuned to `note`, with a clean sub below: every note is a pull at the trigger. Two bars long at
/// least. It is made for `saw_riff`.
pub fn saw_bass(note: f64) -> Sound {
    let f = hz(note);
    // Once around the motor's 118 turns: there the loop closes. Within it the filter breathes three times.
    let round = 118.0 / f;
    let seconds = BITE + round + LEAVE;
    // The motor comes from below, over the note and back to it. The sub comes from above, as a blow does.
    let pull = |t: f64| f * 2f64.powf(-1.2 * fall(t, 0.10) + 0.6 * rise(t, 0.04) * fall(t, 0.40));
    let drop = |t: f64| f * 2f64.powf(0.9 * fall(t, 0.08));
    let high = motor(seconds, |t| 2.0 * pull(t)).peak_to(0.0);
    let run = high.clone().add(&motor(seconds, pull).peak_to(0.0), 0.0, -1.0);
    let mut o = [Osc::default(), Osc::at(0.3)];
    let edge = Sound::new(seconds, |t| o[0].saw(pull(t)) + 0.6 * o[1].saw(2.0 * pull(t)));
    let run = run.peak_to(0.0).add(&edge.peak_to(0.0), 0.0, -4.0).high_pass(70.0).peak_to(0.0).drive(Shape::Clip, 12.0);
    // Open at first, then closing with a peak, and all of that into another stage of overdrive.
    let mut filter = [Svf::default(); 2];
    let mid = run.map(|t, x| {
        let breath = (TAU * 3.0 * (t - BITE) / round).sin() * rise(t, BITE);
        let open = 1100.0 * 2f64.powf(0.9 * breath) + 6000.0 * fall(t, 0.45);
        [0, 1].map(|i| filter[i].run(x[i], open, 2.2)[0])
    });
    let mid = mid.peak_to(0.0).drive(Shape::Tube, 15.0).high_pass(95.0).eq(250.0, 0.7, 3.0).eq(950.0, 0.6, -5.0);
    // The chain rattles above all of it.
    let chain = high.high_pass(2300.0).peak_to(0.0).map(|t, x| x.map(|x| x * (0.4 + 0.6 * fall(t, 0.3))));
    let mut o = Osc::default();
    let sub = Sound::new(seconds, |t| o.sine(drop(t), 0.0) * rise(t, 0.001) * (0.8 + 0.2 * fall(t, 0.3)));
    let all = mid.peak_to(0.0).map(|t, x| x.map(|x| x * (0.6 + 0.4 * fall(t, 0.4)))).add(&sub, 0.0, -4.0);
    let all = all.add(&chain, 0.0, -14.0).peak_to(0.0);
    all.drive(Shape::Tanh, 5.0).low_pass(9000.0).fade_out(LEAVE).peak_to(-1.0)
}

/// The motor cut in rhythm, a character per sixteenth: `x` a short pull, `X` a hard one with a blow below, `o` a dark
/// one, `-` holds it, and at `.` it only turns over.
pub fn saw_gate(pattern: &str, bpm: f64, note: f64) -> Sound {
    let len = step(bpm);
    let hits = hits(pattern);
    let seconds = length(pattern) * len;
    // Which hit, how long ago, and how far the trigger is pulled.
    let near =
        |t: f64| hits.iter().rfind(|h| h.1 * len <= t).map_or(('.', 9.0, 0.0), |h| (h.0, t - h.1 * len, h.2 * len));
    let force = |c: char| match c {
        'X' => 1.0,
        'o' => 0.45,
        '.' => 0.0,
        _ => 0.72,
    };
    let pull = throttle(seconds, 0.012, 0.05, |t| {
        let (c, d, long) = near(t);
        if d < long - 0.02 { force(c) * (0.55 + 0.45 * fall(d, 0.4)) } else { 0.0 }
    });
    let turn = |t: f64| {
        let (c, d, _) = near(t);
        hz(note) * 2f64.powf(0.9 * (pull(t) - 0.7).min(0.0) + 1.2 * force(c) * fall(d, 0.12))
    };
    let mut filter = [Svf::default(); 2];
    let run = motor(seconds, turn).peak_to(0.0).add(&motor(seconds, |t| 2.0 * turn(t)).peak_to(0.0), 0.0, -4.0);
    let run = run.peak_to(0.0).drive(Shape::Clip, 14.0).map(|t, x| {
        let p = pull(t);
        [0, 1].map(|i| filter[i].run(x[i], 260.0 + 4800.0 * p * p, 1.6)[0] * (0.10 + 0.9 * p))
    });
    let mut o = Osc::default();
    let blow = Sound::new(seconds, |t| {
        let (c, d, _) = near(t);
        let v = o.sine(48.0 + 90.0 * fall(d, 0.07), 0.0);
        if c == 'X' { v * rise(d, 0.002) * fall(d, 0.3) } else { 0.0 }
    });
    let run = run.high_pass(70.0).eq(180.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tube, 10.0).peak_to(0.0);
    let wide = drift(&run, 0.002, 1.3).high_pass(500.0);
    let s = run.add(&wide, 0.0, -8.0).add(&blow, 0.0, -2.0).peak_to(0.0).drive(Shape::Tanh, 5.0);
    done(s.space(&ROOM, -7.0).space(&BOOTH, -17.0))
}

/// The motor turns over by itself, unevenly, and after `seconds` it has run out: a cough, the last strokes, nothing.
pub fn saw_die(seconds: f64) -> Sound {
    let mut rng = Rng::new(77);
    let (mut lump, mut want, mut left) = (0.0, 0.0, 0);
    let run: Vec<f64> = (0..frames(seconds) + 2)
        .map(|_| {
            if left == 0 {
                (want, left) = (0.16 * rng.white(), frames(0.05 + 0.12 * rng.unit()));
            }
            left -= 1;
            lump += (want - lump) * 0.0006;
            lump
        })
        .collect();
    // The last third: it loses its turns, catches itself once, and stops.
    let life = |t: f64| {
        let x = ((t / seconds - 0.62) / 0.38).clamp(0.0, 1.0);
        1.0 - 0.8 * x.powf(1.3) + 0.28 * (-((x - 0.55) / 0.07).powi(2)).exp()
    };
    let turn = |t: f64| 30.0 * (1.0 + run[((t * SR) as usize).min(run.len() - 1)]) * life(t);
    let s = motor(seconds, turn).peak_to(0.0).drive(Shape::Tube, 12.0).high_pass(45.0).eq(180.0, 0.8, 4.0);
    s.low_pass(5200.0)
        .map(|t, x| x.map(|x| x * (0.25 + 0.75 * life(t).min(1.0))))
        .fade_out(0.12)
        .space(&ROOM, -10.0)
        .peak_to(-1.0)
}

// Instruments -------------------------------------------------------------------------------------------------------

/// The chainsaw as a bass that plays the notes that are written, best from C1 to C2. Every note opens the filter, and
/// accents (`!`) open it further. Moves: `inst(sampler::CUTOFF)` from 200 Hz to 6 kHz, `inst(sampler::RESONANCE)`.
pub fn saw_riff<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    const ROOT: f64 = 29.0;
    let x = saw_bass(ROOT);
    let all = x.seconds();
    s.play(name, x)
        .set(inst(sampler::ROOT), ROOT as f32)
        .set(inst(sampler::LOOP), 1.0)
        .set(inst(sampler::LOOP_START), (BITE / all) as f32)
        .set(inst(sampler::END), ((all - LEAVE) / all) as f32)
        .set(inst(sampler::LOOP_FADE), 0.004)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .set(inst(sampler::CUTOFF), 1400.0)
        .set(inst(sampler::RESONANCE), 0.25)
        .set(inst(sampler::MOD + modulation::ENV_DECAY), 0.16)
        .route(0, modulation::source::ENV, sampler::CUTOFF, 0.3, false)
        .route(1, modulation::source::ACCENT, sampler::CUTOFF, 0.2, false)
        .bus(Bus::Bass)
        .room(-12.0)
}
