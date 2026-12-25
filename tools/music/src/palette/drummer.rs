//! A drummer at a recorded kit (`samples/cc0/`). He reads the notation of the drum machines but plays like somebody with two
//! hands: no stroke is like the one before, some come a few milliseconds late, soft ones are dull, and the hat is shut by the
//! next stroke on it. `worn` makes an old record of what he plays: a sampler can cut it into sixteenths and play them in any
//! order, see the slices in `notation.rs`.
use super::List;
use crate::dsp::{Rng, Shape, Sound, Squash, amp, rise};
use crate::sound::take;
use crate::space::{ROOM, Room};

pub const LIST: List = &[
    ("groove", || {
        let lines = ["K X..x ..x. ..x. .... | X..x ..x. .x.. ..x.", "S .... X..g .g.. X..g | .... X..g .g.g X.gg"];
        worn(play(&[lines[0], lines[1], "H x.o. x.o. x.o. x.o.", "O .... .... .... ..x."], 150.0, 0.5, 1.0, 1), 0.6)
    }),
    ("whip", whip),
    ("claps", claps),
];

/// The recordings of a lane, its level in dB, and how many semitones it is tuned.
fn kit(lane: char, soft: bool) -> (&'static [&'static str], f64, f64) {
    match lane {
        'K' => (&["kick_a", "kick_b"], 0.0, 0.0),
        // Tuned down until it has a chest: as it was recorded it sings at 295 Hz.
        'S' if soft => (&["ghost_a", "ghost_b", "ghost_c"], -5.0, -5.0),
        'S' => (&["snare_a", "snare_b", "snare_c"], 0.0, -6.0),
        'H' => (&["hat_a", "hat_b", "hat_c", "hat_d"], -11.0, -1.0),
        'O' => (&["open_a", "open_b"], -12.0, -1.0),
        'R' => (&["ride"], -9.0, 0.0),
        'Y' => (&["crash_a", "crash_b"], -6.0, 0.0),
        'Z' => (&["china"], -6.0, 0.0),
        'A' => (&["stack"], -7.0, 0.0),
        'C' => (&["clap_a", "clap_b", "clap_c"], -4.0, 0.0),
        'T' => (&["tom"], -2.0, 5.0),
        'L' => (&["tom"], -2.0, 0.0),
        'B' => (&["anvil"], -6.0, 0.0),
        _ => panic!("the drummer has no `{lane}`"),
    }
}

/// Lines such as `"S .... X..g"`: a lane, then a character per sixteenth. `X` an accent, `x` a stroke, `o` a soft one, `g`
/// a ghost, `2` to `8` as many strokes in one sixteenth, louder each time. The kit is tuned `tune` semitones higher. What rings
/// on at the end goes to the beginning, so the piece can be repeated and cut.
/// Every second sixteenth is late: `swing` 0.5 is straight, 0.54 rolls.
pub fn play(lines: &[&str], bpm: f64, swing: f64, tune: f64, seed: u64) -> Sound {
    let step = 15.0 / bpm;
    let mut rng = Rng::new(seed * 131 + 7);
    // Every stroke: when, on which lane, how hard.
    let mut all: Vec<(f64, char, f64)> = vec![];
    let mut steps = 0;
    for line in lines {
        let (lane, row) = line.split_at(1);
        let lane = lane.chars().next().unwrap_or(' ');
        let row: Vec<char> = row.chars().filter(|c| !" |".contains(*c)).collect();
        steps = steps.max(row.len());
        for (i, c) in row.iter().enumerate() {
            let at = i as f64;
            match c {
                'X' => all.push((at, lane, 0.0)),
                'x' => all.push((at, lane, -3.0)),
                'o' => all.push((at, lane, -8.0)),
                'g' => all.push((at, lane, -13.0)),
                '2'..='8' => {
                    let n = *c as u32 - '0' as u32;
                    all.extend((0..n).map(|k| (at + k as f64 / n as f64, lane, -7.0 + 5.0 * k as f64 / n as f64)));
                }
                _ => {}
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Short lines repeat only if the caller writes them out: he hears what he reads.
    let seconds = steps as f64 * step;
    let mut out = Sound::silence(seconds);
    let mut last = 0;
    for (i, (at, lane, force)) in all.iter().enumerate() {
        let (takes, level, own) = kit(*lane, *force < -10.0);
        // Never the same take twice in a row.
        last = (last + 1 + (rng.unit() * (takes.len().max(2) - 1) as f64) as usize) % takes.len();
        let weak = at.fract() != 0.0 || !(*at as u32).is_multiple_of(2);
        let late = match lane {
            // An accent is where it should be, or it would fight with the machines.
            _ if *force == 0.0 => 0.0,
            'K' => 0.001 * rng.unit(),
            'S' => 0.001 + 0.004 * rng.unit(),
            _ => 0.001 + if weak { 0.006 } else { 0.003 } * rng.unit(),
        };
        let hit = take(takes[last]).speed(2f64.powf((tune + own + 0.25 * rng.white()) / 12.0));
        // A soft stroke is a dull one.
        let hit = if *force < -5.0 { hit.highs(5000.0, *force * 0.4) } else { hit };
        // The next stroke on the hat shuts it.
        let shut = all[i + 1..].iter().find(|n| "HO".contains(*lane) && "HO".contains(n.1)).map(|n| (n.0 - at) * step);
        let hit = match shut {
            Some(t) => hit.map(|x, v| v.map(|v| v * (1.0 - rise(x - t, 0.012)))).cut(0.0, t + 0.02),
            None => hit,
        };
        let late = late + if at.fract() == 0.0 && weak { (2.0 * swing - 1.0) * step } else { 0.0 };
        out = out.add(&hit, at * step + late, level + force + 1.2 * rng.white());
    }
    let ring = out.clone().cut(seconds, 9.0);
    out.cut(0.0, seconds).add(&ring, 0.0, 0.0).cut(0.0, seconds)
}

/// A fill, stroke by stroke: the place in sixteenths (3.1 is a little late), the lane, how hard in dB. Nobody plays a fill on
/// a grid, and no two of its strokes are alike: every one has a drum, a force and a pitch of its own, and soft ones are dull.
pub fn fill(all: &[(f64, char, f64)], steps: f64, bpm: f64, seed: u64) -> Sound {
    let step = 15.0 / bpm;
    let mut rng = Rng::new(seed * 733 + 3);
    let mut last = 0;
    let s = all.iter().fold(Sound::silence(steps * step + 0.5), |s, (at, lane, force)| {
        // The floor tom is the only tom there is, lower.
        let (lane, deep) = if *lane == 'F' { ('L', -5.0) } else { (*lane, 0.0) };
        let (takes, level, own) = kit(lane, *force < -10.0);
        last = (last + 1 + (rng.unit() * (takes.len().max(2) - 1) as f64) as usize) % takes.len();
        let hit = take(takes[last]).speed(2f64.powf((own + deep + 0.5 * rng.white()) / 12.0));
        let hit = if *force < -3.0 { hit.highs(3500.0, 0.7 * force) } else { hit };
        let hit = hit.pan(match lane {
            'T' => -0.35,
            'L' => 0.35 + 0.05 * deep,
            _ => 0.0,
        });
        s.add(&hit, at * step, level + force + 0.6 * rng.white())
    });
    s.cut(0.0, steps * step + 0.5)
}

/// The room in which the kit stood: concrete, with the microphone in the far corner.
const CELLAR: Room =
    Room { gap: 0.006, bloom: 0.012, decay: [0.5, 0.75, 0.7, 0.45], low: 130.0, high: 9000.0, early: (12, 0.03) };

/// The kit in its room, pressed on tape and sampled: `dirt` 0 is clean, 1 is a record that was played for years.
pub fn worn(dry: Sound, dirt: f64) -> Sound {
    let seconds = dry.seconds();
    let far = dry.clone().only_space(&CELLAR).cut(0.0, seconds).peak_to(0.0);
    let far = far.squash(Squash { threshold: -26.0, ratio: 8.0, attack: 0.002, release: 0.05 }).peak_to(0.0);
    let s = dry.peak_to(0.0).add(&far, 0.0, -9.0).peak_to(0.0);
    let s = s.squash(Squash { threshold: -17.0, ratio: 4.0, attack: 0.006, release: 0.045 }).peak_to(0.0);
    let s = s.drive(Shape::Tube, 4.0 + 7.0 * dirt).crush(16.0 - 4.0 * dirt, 48_000.0 - 14_000.0 * dirt);
    s.eq(420.0, 0.9, -3.0).eq(3400.0, 0.8, -1.0).highs(8000.0, 2.0).peak_to(-1.0)
}

/// The snare for the two and the four: a rimshot on a deep drum, tuned until it hits the chest at 200 Hz, the crack of the
/// same drum as it was, a few hands, and the tiles of 1983 behind it, shut by a gate.
pub fn whip() -> Sound {
    let drum = take("snare_a").speed(0.68).add(&take("snare_c").speed(0.72), 0.0, -4.0).high_pass(110.0).peak_to(0.0);
    let drum = drum.eq(200.0, 1.2, 2.0).eq(420.0, 0.9, -4.0).peak_to(0.0).drive(Shape::Clip, 8.0).peak_to(0.0);
    let crack = take("snare_b").add(&take("snare_c"), 0.0, -2.0).high_pass(1300.0).peak_to(0.0);
    let hands = take("clap_a").add(&take("clap_c"), 0.007, -3.0).high_pass(900.0).peak_to(0.0);
    let tiles = super::drums::snare_electro().high_pass(500.0).peak_to(0.0);
    let s = drum.add(&crack, 0.0, -4.5).add(&hands, 0.0, -10.0).add(&tiles, 0.0, -9.0).peak_to(0.0);
    let s = s.drive(Shape::Clip, 5.0);
    s.map(|t, x| x.map(|v| v * (1.0 - rise(t - 0.17, 0.1)))).cut(0.0, 0.3).peak_to(-1.0)
}

/// Six pairs of hands that nearly meet, wide.
pub fn claps() -> Sound {
    let names = ["clap_a", "clap_b", "clap_c", "clap_b", "clap_a", "clap_c"];
    let mut rng = Rng::new(3);
    let s = names.iter().enumerate().fold(Sound::silence(0.4), |s, (i, n)| {
        let side = if i % 2 == 0 { 0.7 } else { -0.7 };
        let late = [0.0, 0.004, 0.012, 0.017, 0.024, 0.026][i];
        s.add(&take(n).speed(0.94 + 0.16 * rng.unit()).pan(side * rng.unit()), late, -2.0 * rng.unit())
    });
    s.high_pass(450.0)
        .peak_to(0.0)
        .drive(Shape::Tube, 8.0)
        .space(&ROOM, -9.0)
        .cut(0.0, 0.32)
        .fade_out(0.12)
        .peak_to(-1.0)
}

/// Snares that run from eighths over sixteenths to thirty-seconds, softly at first: a roll that is played, not repeated.
pub fn roll(beats: u32, bpm: f64) -> Sound {
    let bars = beats.div_ceil(4) as usize;
    let part = |i: usize| i as f64 / (beats * 4) as f64;
    let row: String = (0..beats as usize * 4)
        .map(|i| match part(i) {
            x if x < 0.4 => {
                if i % 2 == 0 {
                    'x'
                } else {
                    '.'
                }
            }
            x if x < 0.75 => {
                if i % 4 == 0 {
                    'X'
                } else {
                    'x'
                }
            }
            _ => '2',
        })
        .collect();
    let hands: String = (0..beats as usize * 4).map(|i| if i % 4 == 0 { 'x' } else { '.' }).collect();
    let s = play(&[&format!("S {row}"), &format!("C {hands}")], bpm, 0.5, 2.0, bars as u64);
    let all = s.seconds();
    s.map(|t, x| x.map(|v| v * amp(-15.0 + 15.0 * t / all)))
        .high_pass(170.0)
        .space(&ROOM, -6.0)
        .cut(0.0, all)
        .peak_to(-1.0)
}
