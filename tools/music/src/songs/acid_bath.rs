//! Acid Bath: 104 bars at 140 BPM in A Phrygian, a loop of three minutes. Acid techno with two silver boxes.
//!
//! The hook is the name of the song: "a-cid bath" on b3 b2 1, C Bb A, two notes before the bar line, three sixteenths
//! apart, and the last syllable on it. The robot sings it once, alone, and from then on the low box says it every two bars.
//! The high box answers from the fifth, where the low one leaves a hole. In the climax a third voice sings the same three
//! notes half as fast, the ground moves below it, and whenever it takes a breath the low box says the name into the next
//! root. At the end all of them say it together.
//!
//!     bars   1-  8  the tub fills   kick, water, the low box nearly shut; the robot says the name into a silence
//!     bars   9- 24  drop one        the low box sings the hook, after eight bars the high one answers
//!     bars  25- 32  grease          dry and small: the motif of the album in clicks, a drum full of water, a hot pan
//!     bars  33- 48  drop two        the boxes talk: bar by bar, half bar by half bar, at last they share every bar of the motif
//!     bars  49- 56  the saw         a riff for the chainsaw and the low box, the name in its rests, and a stop within the word
//!     bars  57- 72  the plug        no floor. It drains, and the motif lies over eight bars; then it boils again
//!     bars  73- 96  drop three      one opening of the filter, 24 bars long: hook, "more heat", third voice, all together
//!     bars  97-104  it runs over    the motif, and the filter falls shut again, into the first bar
use super::prelude::*;
use crate::dsp::{chain, frames};
use crate::sound::Speech;
use palette::{bass, drummer, kicks, metal, moves, riff, synth as syn, voice};

const BPM: f64 = 140.0;
/// Every second sixteenth is a hair late.
const SWING: f64 = 0.52;
/// A1, the root. Kicks and blows are tuned to it.
const ROOT: f64 = 33.0;

// Sounds of this song ---------------------------------------------------------------------------------------------------

/// The kick: the low end of a club, and above 110 Hz what a clipper leaves of a harder one. `edge` is how hard, in dB.
fn kick(edge: f64) -> Sound {
    let low = kicks::club(ROOT).low_pass(110.0).eq(95.0, 0.9, 2.0).peak_to(0.0);
    let top = kicks::hard(ROOT).high_pass(110.0).peak_to(0.0).drive(Shape::Clip, 5.0 + edge);
    let top = top.eq(330.0, 0.9, -5.0).eq(3000.0, 0.8, 3.0);
    let top = top.map(|t, x| x.map(|v| v * fall((t - 0.03).max(0.0), 0.4))).peak_to(0.0);
    low.add(&top, 0.0, edge - 5.0).cut(0.0, 0.34).fade_out(0.06).peak_to(0.0).drive(Shape::Tanh, 2.5).peak_to(-1.0)
}

/// Fat in a hot pan, in the rhythm that `line` gives it: drops that burst, thousands of them. `X`, `x` and `o` throw in
/// something wet, `.` lets it fry.
fn sizzle(line: &str) -> Sound {
    let one = moves::seconds(0.25, BPM);
    let wet = |c: char| match c {
        'X' => 1.0,
        'x' => 0.6,
        'o' => 0.35,
        _ => 0.0,
    };
    let steps: Vec<f64> = line.chars().filter(|c| !" |".contains(*c)).map(wet).collect();
    let mut rng = Rng::new(31);
    let mut hot = 0.0;
    let s = Sound::stereo(steps.len() as f64 * one, |t| {
        let step = (t / one) as usize % steps.len();
        let since = t - step as f64 * one;
        // It flares up in no time and calms down until the next drop falls in.
        hot = (steps[step] * fall(since, 0.22)).max(hot * 0.9995).max(0.05);
        let burst = if rng.unit() < 0.10 * hot { rng.unit().powi(3) * 6.0 } else { 0.0 };
        let (side, hiss) = (rng.unit(), 0.10 * hot);
        [side, 1.0 - side].map(|p| (burst * p * rng.white().signum() + hiss * rng.white()) * hot.sqrt())
    });
    s.band_pass(7000.0, 0.6).high_pass(3500.0).peak_to(0.0).drive(Shape::Tanh, 6.0).peak_to(-1.0)
}

/// A drum full of water: a thump under the surface, and the bubble that comes up from it. A bubble climbs as it gets smaller.
fn glug(note: f64) -> Sound {
    let (mut skin, mut drop) = (Osc::default(), Osc::default());
    let mut rng = Rng::new(note as u64);
    let thump = Sound::new(0.4, |t| {
        skin.sine(hz(note) * (0.82 + 0.5 * rise(t, 0.15) + 1.2 * fall(t, 0.03)), 0.0) * rise(t, 0.001) * fall(t, 0.3)
    });
    let bubble = Sound::new(0.16, |t| {
        drop.sine(hz(note + 19.0) * (1.0 + 1.1 * rise(t, 0.09)), 0.0) * rise(t, 0.004) * fall(t, 0.11)
    });
    let slap = Sound::new(0.05, |t| rng.white() * fall(t, 0.025)).band_pass(2600.0, 0.8).peak_to(0.0);
    let s = thump.add(&bubble, 0.07, -11.0).add(&slap, 0.0, -9.0).peak_to(0.0).drive(Shape::Tube, 9.0);
    s.high_pass(95.0).fade_out(0.05).peak_to(-1.0)
}

/// Somebody kicks the tub: iron on concrete, tuned to the root. The lows are the business of the kick.
fn tub() -> Sound {
    metal::girder(ROOT).high_pass(150.0).peak_to(0.0).drive(Shape::Tube, 5.0).space(&CAVE, -12.0).peak_to(-1.0)
}

/// Somebody pulls the plug: a whirl that gets deeper and slower, in time, and swallows a bubble with every turn: six turns a
/// beat, then four, two, one. The bubbles go down the scale. Nine beats.
fn drain() -> Sound {
    const TURNS: [u32; 9] = [6, 6, 6, 4, 4, 2, 2, 1, 1];
    const DOWN: [f64; 11] = [50.0, 48.0, 46.0, 45.0, 43.0, 41.0, 40.0, 38.0, 36.0, 34.0, 33.0];
    let beat = moves::seconds(1.0, BPM);
    let all = beat * TURNS.len() as f64;
    let mut rng = Rng::new(13);
    let mut turn = 0.0;
    let mut mouth = [Svf::default(); 2];
    let whirl = Sound::stereo(all, |t| {
        let x = t / all;
        turn += TURNS[((t / beat) as usize).min(TURNS.len() - 1)] as f64 / (beat * 48_000.0);
        let sway = |side: f64| (std::f64::consts::TAU * (turn + 0.25 * side)).sin();
        [0, 1].map(|i| {
            let s = sway(i as f64);
            let hole = glide(t, 1500.0, 170.0, all) * 2f64.powf((0.25 + 0.9 * x) * s);
            mouth[i].run(rng.white(), hole, 5.0)[1] * (0.45 + 0.55 * s.max(-0.4)) * (0.3 + 0.7 * (1.0 - x))
        })
    });
    let falls = TURNS.iter().enumerate().flat_map(|(b, n)| (0..*n).map(move |k| b as f64 + k as f64 / *n as f64));
    let s = falls.fold(whirl.peak_to(0.0), |s, at| {
        let x = at / TURNS.len() as f64;
        let one = glug(DOWN[(x * DOWN.len() as f64) as usize]).low_pass(1800.0);
        s.add(&one.pan(0.6 * (9.0 * at).sin()), at * beat, -16.0 + 15.0 * x)
    });
    s.high_pass(90.0).fade_out(0.1).peak_to(0.0).drive(Shape::Tube, 6.0).space(&CAVE, -10.0).peak_to(-1.0)
}

/// Every crash of the song: bronze from two rooms at once.
fn crash() -> Sound {
    let s = sound::take("crash_a").add(&sound::take("clash"), 0.0, -2.0).add(&sound::take("crash_b"), 0.004, -4.0);
    s.high_pass(300.0).peak_to(0.0).drive(Shape::Tanh, 4.0).peak_to(-1.0)
}

/// Iron on iron, with a bite of the chainsaw in it: the blow on the one of a drop.
fn bite() -> Sound {
    let iron = sound::take("anvil").speed(1.06).add(&sound::take("china"), 0.0, -7.0).high_pass(400.0).peak_to(0.0);
    let s = voice::saw_hit().cut(0.0, 0.3).fade_out(0.1).high_pass(180.0).peak_to(-2.0);
    s.add(&iron.drive(Shape::Tube, 6.0).peak_to(0.0), 0.0, -2.0).cut(0.0, 0.45).fade_out(0.2).peak_to(-1.0)
}

/// The robot sings the name on the hook, C Bb A in parallel fifths: "a-cid" is six sixteenths long, and "bath" is the one of
/// the next bar. `iron` lets the motor of the chainsaw sing along.
fn call(iron: bool) -> Sound {
    let word = Speech::of("acid_bath");
    let one = moves::seconds(0.25, BPM);
    let (cid, bath) = (3.0 * one, 6.0 * one);
    let (seconds, never) = (bath + 1.3, 1e6);
    // Which moment of the word is heard when. The S comes before its beat, so that the vowel is on it.
    let at = sound::path(vec![
        (0.0, 0.0),
        (cid - 0.125, 0.262),
        (cid - 0.005, 0.385),
        (cid + 0.20, 0.55),
        (cid + 0.285, 0.64),
        (cid + 0.285, never),
        (bath - 0.025, never),
        (bath - 0.025, 0.955),
        (bath + 0.02, 0.99),
        (bath + 0.72, 1.29),
        (bath + 0.92, 1.46),
        (bath + 0.92, never),
    ]);
    let tune = |t: f64| {
        let near = |from: f64| rise(t - from + 0.03, 0.05);
        3.0 - 2.0 * near(cid) - near(bath) - 4.0 * fall(t, 0.09) - 7.0 * rise(t - bath - 0.6, 0.5)
    };
    let note = ROOT + 12.0;
    let mut rng = Rng::new(17);
    let mut throat = |notes: &[f64], cents: f64, motor: f64| {
        let saws = sound::reeds(seconds, notes, cents, tune).peak_to(0.0);
        let grit = sound::motor(seconds, |t| 0.5 * hz(notes[0] + tune(t))).peak_to(0.0);
        let breath = Sound::stereo(seconds, |_| [rng.white(), rng.white()]).high_pass(1800.0).peak_to(0.0);
        saws.add(&grit, 0.0, motor).add(&breath, 0.0, -17.0).peak_to(0.0).drive(Shape::Tube, 10.0)
    };
    let feet = [note, note + 7.0, note + 12.0];
    let front = word.by(&throat(&feet, 7.0, -3.0), &at, 1.0, -7.0).peak_to(0.0);
    let chest = word.by(&throat(&[note - 12.0, note], 3.0, -9.0), &at, 0.9, -60.0).low_pass(320.0).mono().peak_to(0.0);
    let dirt = front.clone().add(&chest, 0.0, -6.0).high_pass(130.0).peak_to(0.0).drive(Shape::Tube, 22.0);
    // Two more behind him, one at each side, and neither has his head.
    let sides =
        [(-0.8, 0.88, 0.011), (0.8, 1.12, 0.019)].into_iter().fold(Sound::silence(seconds), |s, (p, head, late)| {
            let one =
                word.by(&throat(&[note + 12.0, note + 19.0], 14.0, -12.0), |t| at((t - late).max(0.0)), head, -14.0);
            s.add(&one.high_pass(350.0).peak_to(0.0).pan(p), 0.0, 0.0)
        });
    let mut s = front.add(&chest, 0.0, -2.0).add(&dirt.low_pass(5000.0).peak_to(0.0), 0.0, -5.0).add(&sides, 0.0, -9.0);
    if iron {
        // The motor roars up to every syllable from an octave below.
        let pull = |t: f64| [0.0, cid, bath].iter().map(|p| fall((t - p).abs(), 0.16)).fold(0.0, f64::max);
        let run = sound::motor(seconds, |t| hz(note + tune(t)) * 2f64.powf(-0.9 * pull(t)));
        let run = word.by(&run.peak_to(0.0).drive(Shape::Clip, 12.0), &at, 0.92, -10.0).high_pass(120.0).peak_to(0.0);
        s = s.peak_to(0.0).add(&run.drive(Shape::Tube, 12.0).peak_to(0.0), 0.0, -2.0);
    }
    let s = s.high_pass(95.0).lows(290.0, 3.0).eq(800.0, 0.6, -4.0).eq(3300.0, 0.6, 4.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -16.0, ratio: 4.0, attack: 0.005, release: 0.08 }).peak_to(0.0);
    s.drive(Shape::Tube, 7.0).space(&PLATE, -15.0).space(&CAVE, -15.0).peak_to(-1.0)
}

// The hand on the filter ------------------------------------------------------------------------------------------------

/// An overdrive makes everything bright again that the filter in front of it had closed, and then nothing chirps any more. So
/// the boxes have a second filter behind it that does what the first one does: every note opens it, an accent further, and it
/// falls shut. A hand is on it for the whole song: the bar, how far it stays open there in Hz, how many octaves a note opens
/// it, and the fader in dB.
type Hand = [(f64, f64, f64, f64)];

const LOW_HAND: &Hand = &[
    // The tub fills. Twice it peeks out for the name.
    (1.0, 260.0, 1.2, -2.0),
    (4.6, 280.0, 1.6, -2.0),
    (4.62, 450.0, 2.8, -1.0),
    (5.1, 380.0, 2.4, -1.0),
    (5.3, 300.0, 1.8, -2.0),
    (6.6, 330.0, 2.0, -2.0),
    (6.62, 560.0, 3.0, -1.0),
    (7.1, 480.0, 2.8, -1.0),
    (7.3, 380.0, 2.2, -2.0),
    (8.4, 520.0, 3.0, -2.0),
    // Drop one opens, the grease is dry and small, drop two is wider.
    (9.0, 420.0, 3.0, 0.0),
    (17.0, 560.0, 3.3, 0.0),
    (24.9, 760.0, 3.4, 0.0),
    (25.0, 420.0, 2.6, 0.0),
    (32.5, 800.0, 3.2, 0.0),
    (33.0, 700.0, 3.3, 0.0),
    (48.5, 1300.0, 3.5, 0.0),
    // Below the chainsaw it closes, and steps back a little.
    (49.0, 900.0, 3.2, -0.7),
    (56.9, 420.0, 2.4, -2.0),
    // Under water, and up, but never as loud as what comes after it.
    (65.0, 240.0, 1.0, -2.0),
    (70.0, 480.0, 2.2, -3.0),
    (72.5, 900.0, 3.2, -7.0),
    // The climax: one turn, 24 bars long. It stands a step behind the third voice, but not for the last word.
    (73.0, 280.0, 1.8, 0.0),
    (80.5, 570.0, 2.25, 0.0),
    // "More heat", says the robot, and for half a bar the hand turns the knob as far as it goes.
    (80.52, 380.0, 2.2, -5.0),
    (80.95, 3000.0, 2.6, -1.0),
    (81.0, 600.0, 2.3, -1.5),
    (94.9, 2180.0, 3.1, -1.5),
    (95.0, 2200.0, 3.1, 0.0),
    (96.8, 2600.0, 3.2, 0.0),
    // And back, into the first bar.
    (97.0, 1900.0, 3.2, 0.0),
    (105.0, 260.0, 1.2, 0.0),
];

const HIGH_HAND: &Hand = &[
    (17.0, 650.0, 3.0, 0.0),
    (32.9, 900.0, 3.2, 0.0),
    (33.0, 800.0, 3.2, 1.0),
    (48.5, 1500.0, 3.4, 1.0),
    // In the empty hall it hums.
    (57.0, 900.0, 1.0, -6.0),
    (64.9, 1700.0, 1.2, -6.0),
    (73.0, 500.0, 2.6, -1.0),
    (80.9, 900.0, 3.0, -1.0),
    // Behind the third voice.
    (81.0, 900.0, 3.0, -5.0),
    (88.9, 1400.0, 3.2, -5.0),
    (89.0, 1400.0, 2.6, -5.0),
    (96.8, 3000.0, 3.0, -4.0),
];

/// How bright the synthesizer is at every moment, from 0 to 1: what its own filter does, before the overdrive hides it.
fn bright(dry: &Sound) -> Vec<f64> {
    let high = dry.clone().mono().high_pass(700.0);
    let (mut all, mut top) = (0.0f64, 0.0f64);
    let follow = |now: &mut f64, v: f64| *now += (v - *now) * if v > *now { 0.02 } else { 0.0012 };
    let look = |(x, h): (&[f32; 2], &[f32; 2])| {
        follow(&mut all, (x[0] as f64 + x[1] as f64).abs() / 2.0);
        follow(&mut top, (h[0] as f64).abs());
        (top / (all + 1e-4)).min(1.0)
    };
    dry.0.iter().zip(&high.0).map(look).collect()
}

/// Turns the knob: 24 dB per octave, and it whines more the further it opens. `dry` is the synthesizer, `wet` what the
/// overdrive made of it. It also makes way for the claps on two and four, wherever there are any.
fn turned(dry: &Sound, wet: Sound, hand: &Hand) -> Sound {
    let beat = moves::seconds(1.0, BPM);
    let place = |t: f64| {
        let at = 1.0 + t / beat / 4.0;
        let k = hand.partition_point(|p| p.0 <= at);
        let (from, to) = (hand[k.saturating_sub(1)], hand[k.min(hand.len() - 1)]);
        (at, from, to, ((at - from.0) / (to.0 - from.0).max(1e-6)).clamp(0.0, 1.0))
    };
    let open = bright(dry);
    let mut open = open.iter();
    let mut f = [[Svf::default(); 2]; 2];
    let s = wet.map(|t, v| {
        let (_, from, to, part) = place(t);
        let far = from.2 + (to.2 - from.2) * part;
        let hz = glide(part, from.1, to.1, 1.0) * 2f64.powf(far * open.next().copied().unwrap_or(0.0));
        [0, 1].map(|i| {
            let half = f[i][0].run(v[i], hz.min(15_000.0), 2.0 + 0.6 * far)[0];
            f[i][1].run(half, (1.8 * hz).min(18_000.0), 0.7)[0]
        })
    });
    s.drive(Shape::Tanh, 3.0).map(|t, v| {
        let (at, from, to, part) = place(t);
        let clap = (t / beat - 1.0).rem_euclid(2.0) * beat;
        let bare = at < 5.0 || (57.0..67.0).contains(&at) || (71.0..73.0).contains(&at);
        let way = if bare { 0.0 } else { 0.6 * fall(clap, 0.5) };
        let g = amp(from.3 + (to.3 - from.3) * part) * (1.0 - way);
        v.map(|v| v * g)
    })
}

/// Below 150 Hz the low box makes way for every kick, and above that the desk pushes it down only a little: the last word of
/// the hook falls on a kick, and it needs its attack.
fn grounded(x: Sound) -> Sound {
    let beat = moves::seconds(1.0, BPM);
    let mut f = [false, true].map(|high| [[Biquad::pass(150.0, high); 2]; 2]);
    x.map(|t, v| {
        let way = 1.0 - rise((t + 0.002) % beat - 0.055, 0.11);
        [0, 1].map(|i| chain(&mut f[0][i], v[i]) * amp(2.0 - 7.0 * way) + chain(&mut f[1][i], v[i]))
    })
}

// The breaths -----------------------------------------------------------------------------------------------------------

/// From which bar to which nobody sounds but the robot. What comes after such a hole lands.
const BREATHS: [(f64, f64); 9] = [
    // The last sixteenth before the high box, before drop two, before the third voice, and before the loop begins again.
    (16.9375, 17.0),
    (32.9375, 33.0),
    (80.9375, 81.0),
    (104.9375, 105.0),
    // Before the chainsaw, and before somebody pulls the plug.
    (48.8125, 49.0),
    (56.75, 57.0),
    // The robot is alone.
    (72.5625, 73.0),
    // After the last word of the climax, and after what the drummer has to say to that.
    (96.625, 96.75),
    (96.9375, 97.0),
];
/// No room at all, in dB.
const NO: f64 = -120.0;
const DRY: [f64; 3] = [NO; 3];

/// A sound in its rooms: room, plate and cave, in dB. Dry or wet, it stops dead for every breath of the song.
fn held(x: Sound, rooms: [f64; 3]) -> Sound {
    let own = [&ROOM, &PLATE, &CAVE].into_iter().zip(rooms).filter(|(_, by)| *by > NO);
    let mut s = own.fold(x.clone(), |s, (room, by)| s.add(&x.clone().only_space(room), 0.0, by));
    let beat = moves::seconds(1.0, BPM);
    let all = s.0.len();
    for (from, to) in BREATHS {
        let [from, to] = [from, to].map(|bar| frames((bar - 1.0) * 4.0 * beat).min(all));
        // It is gone within eight milliseconds and comes back in one.
        for (k, v) in s.0.iter_mut().enumerate().take(to).skip(from.saturating_sub(384)) {
            let g = (from.saturating_sub(k) as f32 / 384.0).max(1.0 - (to - k) as f32 / 48.0).max(0.0);
            *v = v.map(|v| v * g);
        }
    }
    s
}

// The lines -------------------------------------------------------------------------------------------------------------

/// The low box rolls between the kicks. Its first note is the last one of the hook, "bath".
const ROLL: &str = "A2!:3 . . A2v58' A3!' A2v58' . A2v70' G2v84 A2~v70' . A2v58' C3v84' A2v58'";
/// The same with a hole for the hook: "a-cid". Every syllable is struck, and between the two the kick and the clap fall into a
/// gap. What slides is the roll.
const NAME: &str = "A2v84' A2v58' A3!' A2v58' . A2v70' G2v84 A2~v70' . . C3!:2 . Bb2!:3";
/// It runs into the hook from the fifth.
const RUN: &str = "A2v84' A2v58' A3!' A2v58' . A2v70' . . E3! D3~ C3!:2 . Bb2!:3";
/// It asks: the hook climbs instead of falling.
const ASK: &str = "A2v84' A2v58' A3!' A2v58' . A2v70' G2v84 A2~v70' . . C3!:2 . D3!:3";
/// The motif of the album, 1 1 b3 b2 1 b5.
const MOTIF: &str = "A2!:2 . A2:2 . C3!:2 Bb2!:2 . A2:2 . Eb3n!:2";

/// The ground of the climax: the root, its octave and the step below it.
const ON_A: [&str; 3] = ["A2", "A3", "G2"];
const ON_F: [&str; 3] = ["F2", "F3", "E2"];
const ON_G: [&str; 3] = ["G2", "G3", "F2"];
/// The roll over any of them, a bar long, and the front of a bar that ends with two notes of the hook.
const GROUND: &str = "*!:3 . . *v58' +!' *v58' . *v70' -v84 *~v70' . *v58' +v84' *v58'";
const LEADING: &str = "*v84' *v58' +!' *v58' . *v70' -v84 *~v70' . .";
/// The same in the last eight bars, when nobody holds it back any more. The accents are for the word.
const STORM: &str = "*!' *v74' +v90' *v70' . *v70' +v90' *v84' . *v70' -v84 *~v70' . *v70' +v90' *v80'";
const RUSHING: &str = "*!' *v74' +v90' *v70' . *v70' -v84 *~v70' . .";

/// One bar of `shape` over a root: `*` stands for the root, `+` for its octave, `-` for the step below. `word` is what follows.
fn over(root: [&str; 3], shape: &str, word: &str) -> String {
    let bar = ["*", "+", "-"].iter().zip(root).fold(shape.to_string(), |s, (mark, note)| s.replace(mark, note));
    format!("{bar} {word}")
}

/// How a knob is turned: `step:value`, with a straight line between two of them.
fn turns(text: &str) -> Vec<(u32, f32)> {
    let point = |w: &str| w.split_once(':').and_then(|(at, v)| Some((at.parse().ok()?, v.parse().ok()?)));
    text.split_whitespace().map(|w| point(w).expect("step:value")).collect()
}

/// What the drummer's hands do: drum, step and level, as in `S1.95/-5`.
fn strokes(text: &str) -> Vec<(f64, char, f64)> {
    let stroke = |w: &str| {
        let (at, by) = w.get(1..)?.split_once('/')?;
        Some((at.parse().ok()?, w.chars().next()?, by.parse().ok()?))
    };
    text.split_whitespace().map(|w| stroke(w).expect("drum, step and level")).collect()
}

pub fn song() -> Score {
    let mut s = Score::new("Acid Bath", "Acid techno", BPM, "A", Scale::Phrygian, (SWING * 1000.0) as u16);
    let bars = |lines: &[&str]| lines.join(" | ");

    // Drums -------------------------------------------------------------------------------------------------------------

    let four = "C4 . . . C4 . . . C4 . . . C4 . . .";
    // The first one of every section gets more: a crash and the last word of the robot lie on it.
    let first = "C4v106 . . . C4v103 . . . C4 . . . C4 . . .";
    // It stumbles, at the end of every fourth bar.
    let stumble = "C4 . . . C4 . . . C4 . . C4v70 . . C4v84 .";
    // Seven bars and a half, then a breath.
    let breath = bars(&[first, four, four, four, four, four, four, "C4 . . . C4 . . . .:8"]);
    s.play("Kick", kick(0.0))
        .bus(Kick)
        .mix(-0.5, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, DRY))
        .pat("A", &[&bars(&[first, four, four, four, four, four, four, four])])
        .pat("B", &[&breath])
        .pat("C", &[&bars(&[first, four, four, stumble, four, four, four, stumble])])
        .pat("D", &[&bars(&[first, four, four, four, four, four, four, "C4 . . . C4 . . . C4 . . . .:4"])])
        // While the tub fills it holds back a little: the first drop is a step up.
        .pat("E", &[&breath])
        .auto(chan(strip::VOLUME), &turns("0:-2.5"));
    s.play("Kick, hard", kick(4.0))
        .bus(Kick)
        .mix(-0.5, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, DRY))
        .pat("A", &[&bars(&[first, four, four, stumble, four, four, four, stumble])])
        .pat("B", &[&bars(&[first, four, four, four, four, four, four, "C4 . . . C4 . . . .:8"])])
        // The last eight bars of the climax, up to the last word, and nowhere is it stronger.
        .pat("C", &[&bars(&[first, four, four, stumble, four, four, four, "C4 . . . C4 . . . C4v106 .:7"])])
        .auto(chan(strip::VOLUME), &turns("0:0"));
    // Behind a door, for the way out of the breakdown.
    s.play("Kick, door", kick(0.0).low_pass(170.0).peak_to(-1.0))
        .bus(Kick)
        .mix(-8.0, 0.0, 0.0, 0.0)
        // Two bars before the drop it is gone, and the low box climbs an octave: no floor at all.
        .pat("A", &[&bars(&[four, four, four, four, four, four, ".:16", ".:16"])]);
    // A hair late: the kick comes first.
    let back = ". . . . C4!>14 . . . . . . . C4!>14 . . .";
    let last = ". . . . C4!>14 . . . C4!:8";
    let stick = ". . . . C4v90>14 . . . . . . . C4v90>14 . . .";
    s.play("Claps", drummer::claps())
        .bus(Drums)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .eq(0.0, -3.0, 0.0)
        .through(|x, _| held(x.eq(3500.0, 0.7, -2.5), [NO, -9.0, -13.0]))
        .pat("A", &[&bars(&[".:16", ".:16", ".:16", ".:16", back, back, back, ". . . . C4! . . . .:8"])])
        .pat("B", &[&bars(&[back, back, back, ". . . . C4! . . . . . . C4v64 C4! . . ."])])
        .pat("C", &[&bars(&[back, back, back, back, back, back, back, ". . . . C4! . . . .:8"])])
        // One lonely clap in the breakdown, later four bars of them. The last two bars belong to the water.
        .pat("D", &[&bars(&[".:16", ". . . . . . . . . . . . C4v84 . . .", ".:16", ".:16"])])
        .pat("E", &[&bars(&[".:16", ".:16", back, back, back, back, ".:16", ".:16"])])
        .pat("F", &[&bars(&[back, back, back, back, back, back, back, last])]);
    s.play("Whip", drummer::whip())
        .bus(Drums)
        .mix(-2.2, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, [-15.0, NO, -20.0]))
        .pat("A", &[back])
        .pat("B", &[&bars(&[back, back, back, back, back, back, back, ". . . . C4! . . . .:8"])])
        // In drop one it only gives the claps a stick.
        .pat("C", &[&bars(&[stick, stick, stick, stick, stick, stick, stick, ". . . . C4v90>14 . . . .:8"])])
        .pat("D", &[&bars(&[back, back, back, back, back, back, back, last])]);
    // Sixteen bars of hats on one record, four for every part of the song. A piece of it is half a bar.
    let hats = drummer::play(
        &[
            "H ..X. ..X. ..X. ..X. | ..X. ..X. ..X. .gXg | .gX. .gXg .gX. .gXg | .gXg ogXg .gXg ogXo \
             | X.og x.og X.og x.og | X.og x.og X.og xgog | X.og x.og Xgog x.og | X.og xgog X.og xoXo \
             | x.gx .gx. x.gx .gxg | x.gx .gx. xgox .gx. | x.gx .gx. x.gx .gxg | x.gx .gxo x.xg oxxo \
             | XgxgXgxo XgxgXgxo | XgxgXgxo XgxoXgxo | XgxgXgxo XgxgXgxo | XgxoXgxo XoxgXoXo",
            "O .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... ..x. \
             | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. .... \
             | .... .... .... .... | .... .... .... ..x. | .... .... .... .... | .... .x.. .... .... \
             | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. ..x. | ..x. ..x. ..x. .x..",
            "R .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | .... .... .... .... | .... .... .... .... | .... .... .... .... | .... .... .... .... \
             | X... x... X... x... | X... x... X... x... | X... x... X... x... | X... x... X... x.x.",
        ],
        BPM,
        SWING,
        0.0,
        5,
    );
    let hats = hats.high_pass(500.0).peak_to(0.0).drive(Shape::Tanh, 5.0).high_pass(700.0).peak_to(-1.0);
    s.play("Hats", hats)
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .mix(-4.5, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, DRY))
        .pat("A", &["0:64 0:56 .:8"])
        .pat("B", &["8:64"])
        .pat("C", &["16:64"])
        .pat("D", &["24:64"])
        .pat("E", &["24:64 24:56 .:8"])
        .pat("F", &[".:64 0:56 .:8"])
        .pat("G", &["8:64 8:56 .:8"]);
    // The drummer beside the machine: he has no kick of his own to add, only his hands.
    let beside = drummer::play(
        &[
            "S .... x..g .g.. x..g | ..g. x..g .g.g x.g. | .... x..g .g.. x..g | ..g. x..g .g.. x.go",
            "K x..o ..o. x..o .... | x..o ..o. x.o. ..o. | x..o ..o. x..o .... | x..o ..o. x.o. ....",
            "H X.xo x.xo X.xo x.xo | X.xo x.xo X.xo x.xg | X.xo x.xo X.xo x.xo | X.xo x.xo X.x. ....",
            "O .... .... .... .... | .... .... .... ...x | .... .... .... .... | .... .... .... .x..",
        ],
        BPM,
        SWING,
        0.0,
        9,
    );
    s.play("Drummer", drummer::worn(beside, 0.35).high_pass(140.0).peak_to(-1.0))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .mix(-5.0, 0.0, 0.0, 0.0)
        .pat("A", &["0:64 0:56 .:8"]);
    s.play("Sizzle", sizzle("..X. .oX. ..X. .xXo | ..X. .oX. ..X. oxXx"))
        .bus(Drums)
        .mix(-3.0, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, DRY))
        .pat("A", &["C4:32"])
        .pat("B", &["C4:32 C4:32 C4:32 C4:24 .:8"])
        // On its own stove.
        .pat("C", &["C4:32"])
        .auto(chan(strip::VOLUME), &turns("0:1"));
    // The drum full of water: the motif in clear water, and a roll that begins as single bubbles.
    s.play("Water", glug(45.0))
        .bus(Drums)
        .set(inst(sampler::ROOT), 45.0)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, [-14.0, NO, -12.0]))
        .pat("A", &["A2v90 . . A2v64 . . C3v90 . Bb2v70 . . A2v64 . . Eb3nv90 . | A2v90 . . A2v64 . . C3v90 . Bb2v70 . . A2v64 . A2v46 . ."])
        .pat("B", &["A2 .:7 .:3 C3v70 .:4 | .:6 Bb2v84 . . . . A2v64 .:4"])
        .pat(
            "C",
            &[&bars(&[
                "A2v70 . . . . . . . C3v64 . . . . . . .",
                "A2v70 . . . . . . . Bb2v64 . . . C3v64 . . .",
                "A2v74 . . . Bb2v64 . . . C3v70 . . . Bb2v64 . . .",
                "A2v74 . . . Bb2v64 . . . C3v74 . . . Eb3nv70 . C3v60 .",
                "A2v80 . A2v50 . Bb2v74 . A2v50 . C3v80 . A2v50 . Bb2v74 . A2v50 .",
                "A2v84 . A2v54 . Bb2v80 . A2v54 . C3v84 . A2v54 . Eb3nv84 . C3v60 .",
                "A2v88 A2v50 A2v60 A2v50 Bb2v88 A2v50 A2v60 A2v50 C3v92 A2v54 A2v64 A2v54 Eb3nv92 C3v60 Bb2v70 A2v60",
                "A2v96 A2v60 Bb2v70 A2v60 C3v100 Bb2v70 Eb3n! Eb3n! .:8",
            ])],
        );
    s.play("Pan", metal::far(metal::pan(45.0)))
        .bus(Effects)
        .set(inst(sampler::ROOT), 45.0)
        .mix(-14.0, 0.35, 0.0, 0.0)
        .pat("A", &["A2 . . A2v64 . . C3 . Bb2v80 . . A2v64 . . Eb3n . | .:16 | .:16 | .:16"])
        // Once more, two rooms away.
        .pat("B", &[".:64 A2v80 . . A2v60 . . C3v80 . Bb2v64 . . A2v60 . . Eb3nv80 . .:48"]);

    // The two boxes -----------------------------------------------------------------------------------------------------

    let cut = inst(synth::CUTOFF);
    let whine = inst(synth::RESONANCE);
    let length = inst(synth::F_DECAY);
    // While the high box speaks the low one closes its mouth, and it opens it for the hook, a little further every time.
    let polite = |shut: f32, open: [f32; 4]| -> Vec<(u32, f32)> {
        let pair = |(i, o): (usize, f32)| {
            let at = 32 * i as u32;
            [(at, o), (at + 3, o), (at + 6, shut), (at + 23, shut), (at + 26, o)]
        };
        open.into_iter().enumerate().flat_map(pair).collect()
    };
    bass::acid(&mut s, "Low")
        .mix(-4.0, 0.0, 0.0, 0.0)
        .set(inst(synth::FILTER_ENV), 0.55)
        // Its rooms are in the chain: they hold their breath as well.
        .room(NO)
        .plate(NO)
        .through(|x, step| {
            let s = grounded(turned(&x.clone(), bass::acid_amp(x, step), LOW_HAND)).eq(1100.0, 0.5, -2.0);
            held(s, [-8.0, -12.0, NO])
        })
        // Nearly shut: one feels the roll and hears a promise.
        .pat("A", &[&bars(&[ROLL, ROLL, ROLL, NAME, ROLL, NAME, ROLL, "A2v84' A2v58' A3!' A2v58' . A2!' . . .:8"])])
        .auto(cut, &turns("0:200 57:235 58:420 66:360 68:245 89:270 90:480 98:420 100:320 119:600"))
        .auto(whine, &turns("0:0.5 96:0.6 119:0.74"))
        .auto(length, &turns("0:0.3 119:0.5"))
        // Drop one, first half: it has the floor for itself.
        .pat("B", &[&bars(&[ROLL, NAME, ROLL, RUN, ROLL, NAME, ROLL, ASK])])
        .auto(
            cut,
            &turns("0:300 22:280 26:420 35:400 40:290 54:300 58:520 67:450 72:300 86:330 90:520 99:480 104:330 118:380 122:800 127:700"),
        )
        .auto(whine, &turns("0:0.66 64:0.7 120:0.76"))
        .auto(length, &turns("0:0.42 64:0.5 120:0.7"))
        // Second half: it leaves room for the answers.
        .pat(
            "C",
            &[&bars(&[
                "E3!:3 . . A2v58' A3v84' A2v58' . A2v70' . . . A2v58' C3v84' A2v58'",
                NAME,
                "A2!:3 . . A2v58' A3v84' A2v58' . A2v70' . . . A2v58' C3v84' A2v58'",
                RUN,
                "A2!:3 . . A2v58' A3v84' A2v58' . A2v70' . . . A2v58' C3v84' A2v58'",
                NAME,
                "A2!:3 . . A2v58' A3v84' A2v58' . A2v70' . . . A2v58' C3v84' A2v58'",
                "A2!:2 . A2v58' A2!' . . . .:8",
            ])],
        )
        .auto(cut, &polite(240.0, [380.0, 460.0, 560.0, 760.0]))
        .auto(whine, &turns("0:0.68 64:0.72 127:0.76"))
        .auto(length, &turns("0:0.45 64:0.55 127:0.7"))
        // Clicks: the motif, and the name after it.
        .pat(
            "D",
            &[&bars(&[
                "A2!' . . A2' . . C3!' . Bb2' . . A2' . . Eb3n!' .",
                "A2!' . . A2' . . G2v70' A2' . . C3!:2 . Bb2!:2 .",
                "A2!' . A3v64' A2' . . C3!' . Bb2' . A3v64' A2' . . Eb3n!' E3~'",
                "A2!' . . A2' . . G2v70' A2' . . C3!:2 . Bb2!:2 .",
                "A2!' . . A2' . . C3!' . Bb2' . . A2' . . Eb3n!' .",
                "A2!' . . A2' . . G2v70' A2' . . C3!:2 . Bb2!:2 .",
                "A2!' . A3v64' A2' . A3v64' C3!' . Bb2' . A3v64' A2' . A3v64' Eb3n!' E3~'",
                "G3!' F3!' Eb3n!' C3!' Bb2!' A2!' . . .:8",
            ])],
        )
        .auto(cut, &turns("0:300 64:380 96:340 119:800"))
        .auto(whine, &turns("0:0.6 119:0.7"))
        .auto(length, &turns("0:0.2 96:0.25 119:0.45"))
        // Drop two: it speaks, then it listens.
        .pat(
            "E",
            &[&bars(&[
                "A2!:2 . D3!:2 C3~ A2' . . A2v60' A2' . F3!:2 E3~ C3'",
                "A2!:2 . . A2v58' . A2v58' . . A2v58' . . A2v58' . A2v70' .",
                "A2!:2 . D3!:2 C3~ A2' . . A2v60' A2' . F3!:2 G3~ E3'",
                "A2!:2 . . A2v58' . A2v58' . . A2v58' . . A2v58' . A2v70' .",
                "F2!:2 . Bb2!:2 A2~ F2' . . F2v60' F2' . D3!:2 C3~ A2'",
                "F2!:2 . . F2v58' . F2v58' . . F2v58' . . F2v58' . F2v70' .",
                "G2!:2 . C3!:2 Bb2~ G2' . . G2v60' G2' . E3!:2 D3~ Bb2'",
                "G2!:2 . . G2v58' . G2v58' . . G2v58' . . .:4",
            ])],
        )
        .auto(
            cut,
            &turns("0:400 15:480 18:240 30:240 32:480 47:600 50:240 62:240 64:440 79:560 82:240 94:240 96:540 111:760 114:280 127:400"),
        )
        .auto(whine, &turns("0:0.68 127:0.76"))
        .auto(length, &turns("0:0.5 127:0.7"))
        // Half a bar each, and then the motif in turns, three, three and two.
        .pat(
            "F",
            &[&bars(&[
                "A2!:2 . D3!:2 C3~ A2' . .:8",
                "A2!' A2v60' A2' . F3!:2 E3~ C3' .:8",
                "A2!:2 . D3!:2 C3~ A2' . .:8",
                "A2!' A2v60' A2' . F3!:2 G3~ E3' .:8",
                "A2!' A2v60' A2v74' . . . C3!' C3v64' . . . A2!' A2v60' A2v74' . .",
                "A2!' A2v60' A2v74' . . . C3!' C3v64' . . . A2!' A2v60' A2v74' . .",
                "A2!' . A2v84' . C3!' . C3v84' . Bb2!' . Bb2v84' . D3!' . D3v84' .",
                "E3! D3~ C3!~ Bb2~ E3! D3~ C3!~ Bb2~ .:8",
            ])],
        )
        .auto(cut, &turns("0:480 64:560 112:1000 127:1400"))
        .auto(whine, &turns("0:0.7 127:0.78"))
        .auto(length, &turns("0:0.5 64:0.35 127:0.3"))
        // The riff of the chainsaw, an octave above it and softer, and the name while the saw rests. Meanwhile it closes
        // again. In the last bar it does not get to the end of the word: the last syllable is the boom behind the silence.
        .pat(
            "G",
            &[&bars(&[
                "A2!:4 . . A2v76:2 . . A2v76:2 C3v90:2 Bb2v76:2",
                NAME,
                "A2v90:4 . . A2v76:2 . . A2v76:2 C3v90:2 Bb2v76:2",
                RUN,
                "A2v90:4 . . A2v76:2 . . A2v76:2 C3v90:2 Bb2v76:2",
                NAME,
                "A2v90:4 . . A2v76:2 . . A2v76:2 C3v90:2 D3v90:2",
                "E3!:4 . . C3!:2 . Bb2!:3 .:4",
            ])],
        )
        .auto(cut, &turns("0:700 32:450 64:320 127:220"))
        .auto(whine, &turns("0:0.72 127:0.6"))
        .auto(length, &turns("0:0.6 127:0.4"))
        // It wakes up below the water, and in the last two bars it climbs an octave.
        .pat(
            "H",
            &[&bars(&[
                ROLL,
                ROLL,
                ROLL,
                NAME,
                ROLL,
                NAME,
                "A3!:3 . . A3v58' A4!' A3v58' . A3v70' G3v84 A3~v70' . A3v58' C4v84' A3v58'",
                "A3v84' A3v58' A4!' A3v58' A3!' A3v70' A4!' . .:8",
            ])],
        )
        .auto(cut, &turns("0:200 64:260 96:420 119:1200"))
        .auto(whine, &turns("0:0.5 64:0.62 119:0.78"))
        .auto(length, &turns("0:0.3 64:0.45 119:0.9"))
        // Drop three: 24 bars, one turn of the knob. It ends in sixteenths, below the words of the robot.
        .pat(
            "I",
            &[&bars(&[
                ROLL,
                NAME,
                ROLL,
                RUN,
                ROLL,
                NAME,
                NAME,
                "A2!' A2v58' A3!' A2v58' . A2v70' G2v84 A2~v70' A2v84' A2v58' A2v90' A2v58' A2v96' A2v70' A2!' .",
            ])],
        )
        .auto(cut, &turns("0:240 119:335 120:300 127:2600"))
        .auto(whine, &turns("0:0.62 119:0.68 120:0.8 127:0.86"))
        .auto(length, &turns("0:0.35 119:0.45 127:0.6"))
        // The ground moves, and the name leads to it every time: its last note is the next root.
        .pat(
            "J",
            &[&bars(&[
                &over(ON_A, GROUND, ""),
                &over(ON_A, LEADING, "A2!:2 . G2!:3"),
                &over(ON_F, GROUND, ""),
                &over(ON_F, LEADING, "Bb2!:2 . A2!:3"),
                &over(ON_G, GROUND, ""),
                &over(ON_G, LEADING, "C3!:2 . Bb2!:3"),
                &over(ON_A, GROUND, ""),
                &over(ON_A, LEADING, "C3!:2 . Bb2!:3"),
            ])],
        )
        .auto(cut, &turns("0:340 127:640"))
        .auto(whine, &turns("0:0.68 127:0.74"))
        .auto(length, &turns("0:0.45 127:0.6"))
        // At the end all of them say it together: twice in a bar, then in sixteenths.
        .pat(
            "K",
            &[&bars(&[
                &over(ON_A, STORM, ""),
                &over(ON_A, RUSHING, "A2!:2 . G2!:3"),
                &over(ON_F, STORM, ""),
                &over(ON_F, RUSHING, "Bb2!:2 . A2!:3"),
                &over(ON_G, STORM, ""),
                &over(ON_G, RUSHING, "E3!:2 . D3!:3"),
                "C3!:3 Bb2!:3 A2!:2 C3!:3 Bb2!:3 A2!:2",
                "C3! Bb2! A2! . C3! Bb2! A2! . A2! . . . .:4",
            ])],
        )
        .auto(cut, &turns("0:640 127:1500"))
        .auto(whine, &turns("0:0.75 127:0.83"))
        .auto(length, &turns("0:0.6 127:0.9"))
        // It runs over, and the filter falls shut.
        .pat(
            "L",
            &[&bars(&[
                MOTIF,
                "A2!:2 . A2:2 . . . .:2 C3!:2 . Bb2!:3",
                MOTIF,
                "A2!:2 . A2:2 . . . .:2 C3!:2 . Bb2!:3",
                MOTIF,
                "A2!:2 . A2:2 . . . .:2 C3!:2 . Bb2!:3",
                MOTIF,
                "A2!:2 . A2:2 . . . .:8",
            ])],
        )
        .auto(cut, &turns("0:1400 32:800 64:500 96:300 127:220"))
        .auto(whine, &turns("0:0.74 127:0.55"))
        .auto(length, &turns("0:0.8 127:0.35"));

    let siren = inst(synth::LFO_DEPTH);
    bass::acid_scream(&mut s, "High")
        .bus(Synth)
        .set(inst(synth::SUB), 0.0)
        .set(inst(synth::OSC2_SEMI), 0.0)
        .set(inst(synth::OSC_MIX), 0.35)
        .set(inst(synth::FILTER_ENV), 0.5)
        .set(inst(synth::RESONANCE), 0.72)
        .mix(-9.0, 0.22, 0.0, 0.0)
        .plate(NO)
        .cave(NO)
        .through(|x, step| {
            let s = turned(&x.clone(), bass::scream_amp(x, step), HIGH_HAND).eq(3500.0, 0.6, -2.0);
            held(s, [NO, -12.0, -14.0])
        })
        // It answers from the fifth, always over the hole. In bar 22 it has learned the word.
        .pat(
            "A",
            &[&bars(&[
                ".:4 E4!:3 F4!:3 E4v90:2 . C4!' D4v90' .",
                ".:16",
                ".:4 E4!:3 G4!:3 F4v90:2 . E4!' D4v90' .",
                ".:16",
                ".:4 E4!:3 F4!:3 E4v90:2 . C4!' D4v90' .",
                ".:10 C4!:2 . Bb3!:3",
                "A3!:2 . . E4!:3 F4!:3 E4v90:2 D4v90:2 C4!:2",
                "Bb3!:2 . . . . . . E4! F4~ E4~ D4~ C4!~ D4~ C4~ Bb3~",
            ])],
        )
        .auto(cut, &turns("0:500 48:700 64:600 112:950 127:1400"))
        .auto(length, &turns("0:0.45 127:0.8"))
        // Drop two, bar by bar.
        .pat(
            "B",
            &[&bars(&[
                ".:16",
                ". . . E4!:2 F4~ E4' . . E4v60' E4' . C4!:2 D4~ E4'",
                ".:16",
                ". . . E4!:2 G4~ F4' . . E4v60' D4' . Bb3!:2 C4~ D4'",
                ".:16",
                ". . . C4!:2 D4~ C4' . . C4v60' C4' . A3!:2 Bb3~ C4'",
                ".:16",
                ". . . D4!:2 E4~ D4' . . D4v60' D4' . D4! E4~ F4~ G4~",
            ])],
        )
        .auto(cut, &turns("0:600 64:760 127:1200"))
        .auto(length, &turns("0:0.5 127:0.65"))
        // Half a bar each, then the motif in turns.
        .pat(
            "C",
            &[&bars(&[
                "A4!:2 . .:5 . E4v60' E4' . A4!:2 G4~ E4'",
                ".:8 E4!:2 . C4!:2 Bb3~ A3' .",
                ".:8 . E4v60' E4' . A4!:2 G4~ E4'",
                ".:8 E4!:2 . F4!:2 E4~ C4' .",
                ". . . A4!' A4v60' A4v74' . . Bb4!' Bb4v64' Bb4v74' . . . Eb4n!' Eb4nv64'",
                ". . . A4!' A4v60' A4v74' . . Bb4!' Bb4v64' Bb4v74' . . . Eb5n!' E5~'",
                ". A4!' . A4v84' . C5!' . C5v84' . Bb4!' . Bb4v84' . D5!' . D5v84'",
                "E4! D4~ C4!~ Bb3~ E4! D4~ C4!~ Bb3~ .:8",
            ])],
        )
        .auto(cut, &turns("0:700 64:900 112:1400 127:1900"))
        .auto(length, &turns("0:0.5 64:0.35 127:0.3"))
        // The breakdown: the name, slowly, somebody hums it in an empty hall.
        .pat(
            "D",
            &[&bars(&[
                ".:16",
                ".:8 C4!:8",
                "Bb3~:8 A3~:8",
                "A3~:8 .:8",
                ".:16",
                ".:8 E4!:8",
                "D4~:6 C4~:6 Bb3~:4",
                "A3~:12 .:4",
            ])],
        )
        .auto(cut, &turns("0:420 56:760 64:480 120:1000"))
        .auto(length, &turns("0:1.8"))
        .auto(siren, &turns("0:0.04 127:0.12"))
        // Drop three: from bar five it answers again, first behind the hand.
        .pat(
            "F",
            &[&bars(&[
                ".:16",
                ".:16",
                ".:16",
                ".:16",
                ".:4 E4!:3 F4!:3 E4v90:2 . C4!' D4v90' .",
                ".:16",
                ".:4 E4!:3 G4!:3 F4v90:2 . . . .",
                ".:16",
            ])],
        )
        .auto(cut, &turns("64:500 127:800"))
        .auto(length, &turns("0:0.5"))
        // Behind the third voice it only throws sparks, and none while the low box says the word.
        .pat(
            "G",
            &[&bars(&[
                ". . A4v84' . . E5v84' . . A4v70' . . E5v84' . F5!' E5v70' .",
                ". . A4v84' . . E5v84' . . .:8",
                ". . A4v84' . . C5v84' . . A4v70' . . C5v84' . F5!' E5v70' .",
                ". . A4v84' . . C5v84' . . .:8",
                ". . Bb4v84' . . D5v84' . . Bb4v70' . . D5v84' . G5!' F5v70' .",
                ". . Bb4v84' . . D5v84' . . .:8",
                ". . A4v84' . . E5v84' . . A4v70' . . E5v84' . F5!' E5v70' .",
                ". . A4v84' . . E5v84' . . .:8",
            ])],
        )
        .auto(cut, &turns("0:700 127:1200"))
        .auto(length, &turns("0:0.4 127:0.5"))
        // And in the last eight bars it sings along, an octave above.
        .pat(
            "H",
            &[&bars(&[
                "E5!:5 . F5!:5 . E5!:4",
                "C5!:9 .:7",
                "F5!:5 . E5!:5 . D5!:4",
                "C5!:9 .:7",
                "E5!:5 . F5!:5 . G5!:4",
                "E5!:9 .:7",
                "C5!:3 Bb4!:3 A4!:2 C5!:3 Bb4!:3 A4!:2",
                "C5! Bb4! A4! . C5! Bb4! A4! . A5!' . . . .:4",
            ])],
        )
        .auto(cut, &turns("0:900 127:2200"))
        .auto(length, &turns("0:0.9 127:1.2"));

    // Climax ------------------------------------------------------------------------------------------------------------

    // The third voice, which nobody has heard before bar 81: half a guitar, and half the chainsaw. It sings the name half as
    // fast as the box, and every time it takes a breath the box says it. Sixteen bars on one record.
    let third = riff::lead(
        &bars(&[
            "C4!:5 . Bb3!:5 . A3!:4",
            "A3:9 .:7",
            "E4!:5 . D4!:5 . C4!:4",
            "Bb3!:5 . C4!~:3 . .:6",
            "C4!:5 . Bb3!:5 . A3!:4",
            "G3!:9 .:7",
            "A3!:5 . Bb3!~:5 . C4!:4",
            "E4!_:8 .:8",
            // Higher, and at last the name, as fast as the box says it.
            "E4!:5 . F4!~:5 . E4!:4",
            "C4!:9 .:7",
            "F4!:5 . E4!:5 . D4!:4",
            "C4!:9 .:7",
            "E4!:5 . F4!~:5 . G4!:4",
            "E4!_:9 .:7",
            "C4!:3 Bb3!:3 A3!:2 C4!:3 Bb3!:3 A3!:2",
            "C4! Bb3! A3! . C4! Bb3! A3! . A4!_:4 .:4",
        ]),
        BPM,
        SWING,
        1.25,
    );
    s.play("Third", third)
        .bus(Synth)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.03)
        .mix(-1.0, 0.0, 0.0, 0.0)
        .duck("Whip", -30.0, 4.0, 0.08)
        .through(|x, _| held(x, [-17.0, NO, -16.0]))
        .pat("A", &["0:128"])
        .auto(inst(sampler::CUTOFF), &turns("0:2200 127:5000"))
        .auto(chan(strip::VOLUME), &turns("0:0.5"))
        .pat("B", &["16:128"])
        .auto(inst(sampler::CUTOFF), &turns("0:5000 127:16000"))
        // The high box sings with it now.
        .auto(chan(strip::VOLUME), &turns("0:-1"));

    // The chainsaw as an instrument: first a riff of its own, and in the last eight bars it says the name with the low box.
    voice::saw_riff(&mut s, "Saw riff")
        .mix(-7.0, 0.0, 0.0, 0.0)
        // The low box has the lows.
        .fx(Filter, &[("type", 2.0), ("cutoff", 160.0), ("resonance", 0.0)])
        .through(|x, _| held(x, DRY))
        .pat(
            "A",
            &[&bars(&[
                "A1!:4 . . A1:2 . . A1:2 C2!:2 Bb1:2",
                "A1!:4 .:12",
                "A1!:4 . . A1:2 . . A1:2 C2!:2 Bb1:2",
                "A1!:4 . . A1:2 .:8",
                "A1!:4 . . A1:2 . . A1:2 C2!:2 Bb1:2",
                "A1!:4 .:12",
                "A1!:4 . . A1:2 . . A1:2 C2!:2 D2!:2",
                "E2!:4 . . C2!:2 . Bb1!:3 .:4",
            ])],
        )
        .auto(inst(sampler::CUTOFF), &turns("0:900 64:1800 120:3500"))
        .pat(
            "B",
            &[&bars(&[
                "A1!:6 . . A1!:2 .:6",
                "A1!:6 .:4 A1!:2 . G1!:3",
                "F1!:6 . . F1!:2 .:6",
                "F1!:6 .:4 Bb1!:2 . A1!:3",
                "G1!:6 . . G1!:2 .:6",
                "G1!:6 .:4 E2!:2 . D2!:3",
                "C2!:3 Bb1!:3 A1!:2 C2!:3 Bb1!:3 A1!:2",
                "C2! Bb1! A1! . C2! Bb1! A1! . A1!:4 .:4",
            ])],
        )
        .auto(inst(sampler::CUTOFF), &turns("0:1200 120:5000"))
        // It carries, it does not lead.
        .auto(chan(strip::VOLUME), &turns("0:-11"));

    // Pads --------------------------------------------------------------------------------------------------------------

    // The motif over eight bars: six beats for every note that had three sixteenths.
    syn::pad_dark(&mut s, "Pad")
        .mix(-11.0, 0.0, 0.0, 0.0)
        .pat("A", &["A2,E3,A3:24 A2,E3,A3:24 C3,G3,C4:16 Bb2,F3,Bb3:24 A2,E3,A3:24 Eb3n,A3,Eb4n:16"])
        .auto(inst(sampler::CUTOFF), &turns("0:500 64:1100 127:2600"));
    syn::choir(&mut s, "Choir")
        .mix(-14.0, 0.0, 0.0, 0.0)
        .cave(-4.0)
        .pat("A", &["A3:24 A3:24 C4:16 Bb3:24 A3:24 Eb4n:16"])
        .auto(inst(sampler::CUTOFF), &turns("0:1800 127:6000"));
    s.play("Boil", metal::boil(BPM))
        .bus(Effects)
        .mix(-17.0, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, DRY))
        .pat("A", &["C4:32"])
        .pat("B", &["C4:32"])
        .auto(chan(strip::VOLUME), &turns("0:-13"));

    // The robot. It speaks three times ------------------------------------------------------------------------------------

    s.play("Robot", call(false)).bus(Voice).mix(-1.0, 0.0, 0.0, 0.0).pat("A", &[".:112 .:10 C4!:6"]);
    s.play("Robot and saw", call(true)).bus(Voice).mix(0.0, 0.0, 0.0, 0.0).pat("A", &[".:112 .:10 C4!:6"]);
    s.play("Robot, heat", voice::say("more_heat", &[45.0, 52.0, 57.0]))
        .bus(Voice)
        .mix(1.0, 0.0, 0.0, 0.0)
        .pat("A", &[".:112 .:8 C4!:8"]);

    // Fills and effects -------------------------------------------------------------------------------------------------

    // The drummer by hand, half a bar each and never twice the same: mostly toms, a few snares, and air between them.
    let fills = [
        // Bar 4: he looks up.
        "T4/-8 T5.05/-13 L6/-5",
        // Bar 12.
        "S0.97/-14 S3.04/-9 T4/-4 L6.03/-3 F7/-2",
        // Bar 16: a flam into the high box.
        "S0/-3 T1.9/-4 T3.05/-8 L4/-2 S5.72/-9 S6/-1",
        // Bar 24: down the stairs.
        "S0/-1 T2/-2 T3/-7 L4.05/-2 L5/-8 F5.95/0",
        // Bar 32: below the saw.
        "F0/-2 F3/-5 F6/-1",
        // Bar 40.
        "T0/-3 S0.98/-13 T2.05/-4 S4/-1 L5.5/-5 L7/-2",
        // Bar 48: a gallop against a wall.
        "S0/-1 S1/-11 S1.95/-5 T3/-2 F4/0",
        // Bar 56: two blows into half a word, and somebody pulls the plug.
        "S0/0 F3/-1",
        // Bar 88.
        "S0/-2 T2.95/-3 T4.02/-7 L5/-1 S6.05/-8 S7/-3",
        // Bar 96: alone, between two silences.
        "F4/-1 S5/-9 S6/0",
        // Bar 104: home.
        "S0/-1 T1.02/-6 T1.97/-2 S3/-9 L4/-2 L5.05/-7 F5.95/0",
    ];
    // They lie on one record that has room for sixteen. A piece of it is a beat.
    let half = moves::seconds(2.0, BPM);
    let record = fills.iter().enumerate().fold(Sound::silence(16.0 * half), |s, (i, f)| {
        let one = drummer::worn(drummer::fill(&strokes(f), 8.0, BPM, 21 + i as u64), 0.3).high_pass(75.0).peak_to(0.0);
        let one = one.eq(2600.0, 0.8, 3.0).peak_to(0.0).drive(Shape::Tanh, 3.0).peak_to(-1.0);
        s.add(&one.cut(0.0, half).fade_out(0.03), i as f64 * half, 0.0)
    });
    s.play("Fills", record.cut(0.0, 16.0 * half))
        .bus(Drums)
        .set(inst(sampler::MODE), 1.0)
        .set(inst(sampler::POLY), 0.0)
        .set(inst(sampler::RELEASE), 0.02)
        .mix(1.0, 0.0, 0.0, 0.0)
        .through(|x, _| held(x, [-11.0, NO, -20.0]))
        .pat("A", &[".:56 0:8 .:64"])
        .pat("B", &[".:56 2:8 .:56 4:8"])
        .pat("C", &[".:120 6:8"])
        .pat("D", &[".:120 8:8"])
        .pat("E", &[".:120 10:8"])
        .pat("F", &[".:120 12:8"])
        .pat("G", &[".:120 14:8"])
        .pat("H", &[".:120 16:8"])
        .pat("I", &[".:120 18:8"])
        .pat("J", &[".:120 20:8"]);
    s.play("Crash", crash())
        .bus(Effects)
        .mix(-4.0, 0.0, 0.0, 0.0)
        .duck("Robot", -30.0, 3.0, 0.2)
        .pat("A", &["C4! .:127"])
        .pat("B", &["C4! .:63 C4v64 .:63"]);
    s.play("Bite", bite()).bus(Effects).mix(-5.0, 0.0, 0.0, 0.0).cave(-14.0).pat("A", &["C4! .:127"]);
    s.play("Tub", tub()).bus(Effects).mix(-8.0, 0.0, 0.0, 0.0).pat("A", &["C4! .:127"]).pat("B", &["C4v70 .:127"]);

    // What is heard once lies on a tape: the beat where it begins, its level, the sound.
    let tape = |parts: &[(f64, f64, Sound)]| {
        parts.iter().fold(Sound::silence(0.1), |s, (beat, by, x)| s.add(x, moves::seconds(*beat, BPM), *by))
    };
    // What rises stops dead: before every drop there is a breath of silence.
    let up = |beats: f64, s: Sound| s.cut(0.0, moves::seconds(beats, BPM)).fade_out(0.012);
    let rev = |beats: f64| voice::saw_rev(beats, BPM, ROOT);
    s.play("Tape, grease", tape(&[(24.0, 0.0, up(7.5, rev(7.5)))]))
        .bus(Effects)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:128"]);
    let groove =
        drummer::play(&["K x... x... x... x...", "C .... x... .... x...", "H ..x. ..x. ..x. ..x."], BPM, SWING, 0.0, 3);
    let plug = tape(&[
        (0.0, 0.0, kicks::boom(ROOT)),
        (0.0, -4.0, moves::stop(groove, 3.0, BPM)),
        (1.0, -2.0, drain()),
        (0.0, -12.0, moves::horn(ROOT, 8.0, BPM)),
        // In the next room a motor dies.
        (17.0, -7.0, voice::saw_die(3.0).low_pass(2200.0).space(&CAVE, -4.0)),
    ]);
    s.play("Tape, plug", plug).bus(Effects).mix(-5.0, 0.0, 0.0, 0.0).pat("A", &["C4:128"]);
    s.play("Tape, boil", tape(&[(22.0, 0.0, up(8.0, rev(8.0)))]))
        .bus(Effects)
        .mix(-10.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:128"]);
    s.play("Tape, home", tape(&[(28.0, 0.0, up(3.75, rev(3.75)))]))
        .bus(Effects)
        .mix(-6.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4:128"]);
    s.play("Blast", moves::blast(ROOT, 2).high_pass(170.0))
        .bus(Effects)
        .mix(-7.0, 0.0, 0.0, 0.0)
        .pat("A", &["C4! .:127"]);

    s.desk.strip(Kick).gain = -0.5;
    s.desk.strip(Drums).glue = 2.0;
    s.desk.strip(Bass).duck = 4.0;
    s.desk.strip(Bass).gain = -3.0;
    s.desk.strip(Effects).glue = 0.0;
    s.desk.sum.lows = -1.0;
    s.desk.sum.clip = 3.0;

    //                        kicks drums      boxes climax pads  robot fills  effects
    //                        kck   clp        low   third  pad   rob   fil    grs
    //                        |hrd  |whp       |high |saw   |chr  |saw  |crs   |plg
    //                        ||dor ||hat      ||    ||     ||boi ||hea ||bit  ||boi
    //                        |||   |||drm     ||    ||     |||   |||   |||tub |||hom
    //                        |||   ||||siz    ||    ||     |||   |||   ||||   ||||bla
    //                        |||   |||||wat   ||    ||     |||   |||   ||||   |||||
    //                        |||   ||||||pan  ||    ||     |||   |||   ||||   |||||
    s.scene("Tub", /*      */ "E--   A-A-B-B    A-    --     --A   A--   AA--   -----");
    s.scene("Low", /*      */ "C--   BCB-A--    B-    --     ---   ---   BA-A   ----A");
    s.scene("High", /*     */ "D--   CCB-A--    CA    --     ---   ---   CA--   -----");
    s.scene("Grease", /*   */ "B--   C-C-CAA    D-    --     ---   ---   D---   A----");
    s.scene("Talk", /*     */ "-A-   BAB-A--    EB    --     ---   ---   EAA-   -----");
    s.scene("Faster", /*   */ "-B-   CBBAB--    FC    --     ---   ---   FA--   -----");
    s.scene("Saw", /*      */ "-B-   CBCAB--    G-    -A     ---   ---   GAA-   -----");
    s.scene("Plug", /*     */ "---   D----BB    -D    --     AAB   ---   ---B   -A---");
    s.scene("Boil", /*     */ "--A   E-F--C-    H-    --     --B   -A-   ----   --A--");
    s.scene("Three", /*    */ "-B-   CBG-B--    IF    --     ---   --A   -AAA   ----A");
    s.scene("Heat", /*     */ "-A-   BADAA--    JG    A-     ---   ---   HAA-   -----");
    s.scene("Open", /*     */ "-C-   FDEAB--    KH    BB     ---   ---   IAA-   -----");
    s.scene("Over", /*     */ "C--   B-B-A--    L-    --     --A   ---   JA-B   ---A-");
    s.song(&[
        (Intro, "Tub", 8),
        (Drop, "Low", 8),
        (Drop, "High", 8),
        (Main, "Grease", 8),
        (Drop, "Talk", 8),
        (Drop, "Faster", 8),
        (Main, "Saw", 8),
        (Breakdown, "Plug", 8),
        (Build, "Boil", 8),
        (Drop, "Three", 8),
        (Drop, "Heat", 8),
        (Drop, "Open", 8),
        (Main, "Over", 8),
    ]);
    s
}
