//! Kicks. `note` is the pitch of the tail as a MIDI number: 28 is E1 with 41 Hz, 33 is A1 with 55 Hz. Take the root of
//! the song. The tail is on its note 100 ms after the beginning, and at its tempo a kick is over before the next beat;
//! only `electro` and `boom` are longer. All but `boom` are mono.
use super::List;
use crate::dsp::{Biquad, Osc, Rng, SR, Shape, Sound, Squash, Svf, amp, fall, glide, hz, rise, shape};
use crate::space::{CAVE, Room};
use std::f64::consts::{PI, TAU};

pub const LIST: List = &[
    ("club", || club(29.0)),
    ("warehouse", || warehouse(29.0)),
    ("rumble", || rumble(29.0, 134.0)),
    ("roller", || roller(29.0, 134.0)),
    ("hard", || hard(29.0)),
    ("gabber", || gabber(33.0)),
    ("gabber_short", || gabber_short(33.0)),
    ("industrial", || industrial(31.0)),
    ("electro", || electro(28.0)),
    ("boom", || boom(28.0)),
];

// What kicks are made of --------------------------------------------------------------------------------------------

/// The body: a drum skin that falls onto the note in two steps, first the click and then the punch.
#[derive(Clone, Copy)]
struct Fall {
    /// Where the click begins, in Hz. It is gone after 3 ms.
    click: f64,
    /// Where the punch begins, in octaves above the note, and after how many seconds a third of that is left. With
    /// `bend` above 1 it stays up there for a moment before it falls: more knock.
    punch: f64,
    speed: f64,
    bend: f64,
    /// How much there is of the other tones of a skin, which are gone after a tenth of a second. 0 is a pure sine.
    skin: f64,
    /// Seconds at full level, and from there to -60 dB.
    hold: f64,
    tail: f64,
}

impl Fall {
    fn level(self, t: f64) -> f64 {
        fall((t - self.hold).max(0.0), self.tail)
    }
    /// The skin at full level all the time.
    fn skin(self, note: f64, seconds: f64) -> Sound {
        let mut turns = 0.0;
        Sound::new(seconds, |t| {
            let tone = |ratio: f64| (TAU * ratio * turns).sin();
            let skin = 0.5 * tone(1.593) * fall(t, 0.12)
                + 0.35 * tone(2.135) * fall(t, 0.09)
                + 0.25 * tone(2.917) * fall(t, 0.06);
            let y = tone(1.0) + self.skin * skin;
            let f = hz(note + 12.0 * self.punch * (-(t / self.speed).powf(self.bend)).exp());
            turns += (f + self.click * (-t / 0.0008).exp()) / SR;
            y
        })
        .peak_to(0.0)
    }
    /// It dies away by itself. For a distortion, which hears less and less of it.
    fn clean(self, note: f64, seconds: f64) -> Sound {
        self.skin(note, seconds).map(|t, x| x.map(|v| v * self.level(t)))
    }
    /// It dies away behind a valve that gets it `drive` dB too loud and a low-pass that closes from 9 kHz to `dark` Hz.
    fn warm(self, note: f64, seconds: f64, drive: f64, dark: f64) -> Sound {
        let s = self.skin(note, seconds).drive(Shape::Tube, drive).peak_to(0.0).drive(Shape::Tanh, 5.0);
        let mut f = Svf::default();
        s.map(|t, x| [f.run(x[0], dark * (9000.0 / dark).powf((-t / 0.03).exp()), 0.7)[0] * self.level(t); 2])
            .peak_to(0.0)
    }
}

/// The beater: short tones that do not belong together, between `low` and `high` Hz, struck with a grain of noise. The
/// lowest is gone after `seconds`, higher ones sooner.
fn beater(low: f64, high: f64, seconds: f64, seed: u64) -> Sound {
    let mut r = Rng::new(seed);
    let mut all: Vec<(Osc, f64, f64, f64)> = (0..10)
        .map(|i| {
            let f = low * (high / low).powf((i as f64 + r.unit()) / 10.0);
            (Osc::default(), f, seconds * (low / f).sqrt(), 0.5 + 0.5 * r.unit())
        })
        .collect();
    let tones =
        Sound::new(seconds * 1.3, |t| all.iter_mut().map(|(o, f, s, a)| o.sine(*f, 0.0) * *a * fall(t, *s)).sum());
    let noise = Sound::new(seconds * 1.3, |t| r.white() * fall(t, seconds * 0.7)).high_pass(low).low_pass(high);
    with(tones, noise, -5.0)
}

/// Lays `other` beside `s`, both at full level first, `level` dB louder.
fn with(s: Sound, other: Sound, level: f64) -> Sound {
    s.peak_to(0.0).add(&other.peak_to(0.0), 0.0, level).peak_to(0.0)
}

/// What a distortion that hears only `low` to `high` Hz makes of `s`: the crunch, for laying it beside the clean sound.
fn crunch(s: &Sound, low: f64, high: f64, gain: f64) -> Sound {
    s.clone().high_pass(low).low_pass(high).peak_to(0.0).drive(Shape::Tube, gain).high_pass(low).low_pass(high * 1.5)
}

/// Dirt as on a worn tape: noise that is only there while the sound is, `level` dB beside it.
fn worn(s: Sound, level: f64, seed: u64) -> Sound {
    let mut r = Rng::new(seed);
    let mut f = Biquad::pass(2500.0, false);
    let by = amp(level + 12.0);
    s.map(|_, x| {
        let dirt = 1.0 + by * f.run(r.white());
        x.map(|v| v * dirt)
    })
}

/// The room by itself, crushed as by a microphone in the corner and a hot compressor: `low` to `high` Hz, shut after
/// `seconds`.
fn corner(s: &Sound, r: &Room, low: f64, high: f64, seconds: f64) -> Sound {
    let far = s.clone().only_space(r).mono().high_pass(low).low_pass(high).peak_to(0.0).drive(Shape::Tube, 16.0);
    far.map(|t, x| x.map(|v| v * (1.0 - rise(t - seconds * 0.3, seconds * 0.7)))).low_pass(high * 1.3)
}

/// A hot compressor: the blow gets through, then it holds the body down and lets go: the tail and the room come up.
fn press(s: Sound, by: f64) -> Sound {
    s.peak_to(0.0).squash(Squash { threshold: -by, ratio: 3.0, attack: 0.006, release: 0.07 }).peak_to(0.0)
}

/// Gives a sound its blow back after a clipper made it flat: `rest` of its level is left when `blow` seconds are over,
/// and after `hold` seconds it dies away, by 60 dB in `tail`.
fn strike(s: Sound, rest: f64, blow: f64, hold: f64, tail: f64) -> Sound {
    s.map(|t, x| {
        let level = rest + (1.0 - rest) * (-(t / blow).powi(2)).exp();
        x.map(|v| v * level * fall((t - hold).max(0.0), tail))
    })
}

/// A hill of `by` dB that wanders through the sound: `at` gives its place in Hz for every moment.
fn wander(s: Sound, q: f64, by: f64, mut at: impl FnMut(f64) -> f64) -> Sound {
    let mut f = Svf::default();
    let hill = amp(by) - 1.0;
    s.map(|t, x| [x[0] + hill * f.run(x[0], at(t), q)[1]; 2]).peak_to(0.0)
}

impl Sound {
    /// The last stage: `gain` dB into the clipper, and out in `out` seconds. No filter but the one against an offset
    /// may come after it, or the flat tops would tilt. What lies below 150 Hz is the same on both sides.
    fn finished(self, by: Shape, gain: f64, out: f64) -> Self {
        let mut f = [Biquad::pass(5.0, true), Biquad::pass(150.0, true)];
        Self(shape(&self.peak_to(0.0).0, by, amp(gain), false))
            .map(|_, x| {
                let (m, d) = (f[0].run((x[0] + x[1]) / 2.0), f[1].run((x[0] - x[1]) / 2.0));
                [m + d, m - d]
            })
            .fade_in(0.0003)
            .fade_out(out)
            .peak_to(-1.0)
    }
}

/// Concrete, close, gone after a sixteenth.
const BOX: Room =
    Room { gap: 0.012, bloom: 0.004, decay: [0.2, 0.3, 0.28, 0.16], low: 260.0, high: 7000.0, early: (9, 0.022) };
/// An empty factory: the slap of its walls, then half a second of iron and concrete.
const FACTORY: Room =
    Room { gap: 0.008, bloom: 0.006, decay: [0.4, 0.6, 0.5, 0.3], low: 200.0, high: 5000.0, early: (14, 0.035) };
/// A dark hall behind the kick.
const HALL: Room =
    Room { gap: 0.012, bloom: 0.02, decay: [0.5, 0.6, 0.45, 0.2], low: 190.0, high: 2400.0, early: (6, 0.04) };

// The kicks ---------------------------------------------------------------------------------------------------------

/// The round kick of an old machine, which is inside all the others: the body behind a warm valve, wood in the chest, a
/// beater between `low` and `high` Hz, a box around them, one compressor and one more valve over all.
fn machine(skin: Fall, note: f64, seconds: f64, low: f64, high: f64) -> Sound {
    let s = with(skin.warm(note, seconds, 15.0, 380.0), beater(low, high, 0.016, 9), -4.0);
    let s = with(s, beater(190.0, 700.0, 0.03, 2), -7.0);
    let hot = crunch(&s, 90.0, 400.0, 10.0);
    let s = with(s, hot, -7.0);
    let far = corner(&s, &BOX, 300.0, 3000.0, 0.14);
    press(with(s, far, -18.0).cut(0.0, seconds), 3.0).drive(Shape::Tube, 6.0).eq(290.0, 0.9, -3.0).peak_to(0.0)
}

/// Electro and broken beats: round and clean, with punch and a long tail.
pub fn electro(note: f64) -> Sound {
    let skin = Fall { click: 3600.0, punch: 1.9, speed: 0.021, bend: 1.3, skin: 0.25, hold: 0.12, tail: 1.25 };
    machine(skin, note, 0.75, 900.0, 4200.0).finished(Shape::Tanh, 4.0, 0.15)
}

/// Driving techno and acid, 132 to 142 BPM: heavy and round, with a crisp front that cuts through gunfire.
pub fn club(note: f64) -> Sound {
    let skin = Fall { click: 4600.0, punch: 2.1, speed: 0.024, bend: 1.4, skin: 0.4, hold: 0.12, tail: 0.75 };
    let s = machine(skin, note, 0.42, 900.0, 4200.0);
    let hot = crunch(&s, 150.0, 1800.0, 18.0);
    with(worn(s, -26.0, 2), hot, -15.0).lows(62.0, 2.5).finished(Shape::Clip, 5.0, 0.06)
}

/// The skin of `warehouse`, struck with felt. The rumble is made of it too.
const FELT: Fall = Fall { click: 1800.0, punch: 1.8, speed: 0.023, bend: 1.35, skin: 0.4, hold: 0.12, tail: 0.8 };

/// Hypnotic techno, 126 to 136 BPM: deeper and darker, with a front of felt and wood. Goes with `rumble`.
pub fn warehouse(note: f64) -> Sound {
    let s = machine(FELT, note, 0.43, 500.0, 1700.0);
    let far = corner(&s, &HALL, 180.0, 900.0, 0.4);
    let hot = crunch(&s, 80.0, 500.0, 16.0);
    let s = with(with(worn(s, -24.0, 3), hot, -12.0), far, -16.0).cut(0.0, 0.43);
    s.low_pass(3800.0).lows(58.0, 1.5).finished(Shape::Tanh, 5.0, 0.08)
}

/// What remains of `warehouse` in a huge dark hall: one bar, seamless when it is repeated every bar.
pub fn rumble(note: f64, bpm: f64) -> Sound {
    let step = 15.0 / bpm;
    let beat = 4.0 * step;
    // The tone goes on where the tail of the kick is, wave on wave. The filters hold it up by 3.4 ms: it leaves early.
    let tone = Fall { hold: beat, ..FELT }.warm(note, beat, 9.0, 400.0).cut(0.0034, beat);
    // The hall blurs three echoes of every kick. The third bar is what repeats for ever.
    let kick = FELT.warm(note, 0.43, 12.0, 400.0);
    let mut hits = Sound::silence(12.0 * beat);
    for i in 0..48 {
        let last = i % 16 > 12;
        hits = hits.add(&kick, i as f64 * step, [0.0, -8.0, if last { -1.0 } else { -4.0 }, -6.0][i % 4]);
    }
    let hall = Room { gap: 0.02, bloom: 0.04, decay: [0.9, 0.9, 0.7, 0.3], low: 60.0, high: 900.0, early: (0, 0.0) };
    let hall = hits.only_space(&hall).cut(8.0 * beat, 4.0 * beat).mono().high_pass(110.0).low_pass(500.0);
    (0..4)
        .fold(hall.peak_to(0.0), |s, i| s.add(&tone, i as f64 * beat, 0.0))
        .peak_to(0.0)
        .drive(Shape::Tube, 20.0)
        .eq(100.0, 1.0, -5.0)
        .eq(160.0, 1.2, -3.0)
        .low_pass(200.0)
        .map(|t, x| {
            // Down for the kick, and back when it lets go. It rolls in sixteenths, and the third one pulls.
            let p = t % beat;
            let k = p / step;
            let open = rise(p - 0.9 * step, 0.6 * step) * rise(beat - p, 0.012);
            let roll = (0.76 - 0.24 * (TAU * (k - 0.05)).cos()) * (0.84 + 0.16 * (PI * (k - 2.5)).cos());
            x.map(|v| v * open * roll)
        })
        .cut(0.0, 4.0 * beat)
        .peak_to(-1.0)
}

/// `warehouse` with its rumble in one piece, glued together by one compressor and one valve: a beat long at `bpm`, for
/// four to the bar. Leave the low end to it.
pub fn roller(note: f64, bpm: f64) -> Sound {
    let beat = 60.0 / bpm;
    let s = warehouse(note).add(&rumble(note, bpm).cut(0.0, beat), 0.0, -5.0).cut(0.0, beat);
    s.peak_to(0.0)
        .squash(Squash { threshold: -8.0, ratio: 3.0, attack: 0.012, release: 0.05 })
        .peak_to(0.0)
        .drive(Shape::Tube, 5.0)
        .eq(210.0, 1.2, -4.0)
        .finished(Shape::Tanh, 4.0, 0.045)
}

/// What distortion makes of a kick above its sub: a first stage, the answer of a room, and a clipper that eats both.
fn roar(clean: &Sound, r: &Room, chest: f64) -> Sound {
    let s = clean.clone().eq(chest, 0.9, 6.0).eq(330.0, 1.0, -4.0).peak_to(0.0).drive(Shape::Tube, 22.0);
    let s = s.high_pass(110.0).highs(500.0, 6.0);
    let far = s.clone().only_space(r).mono().high_pass(180.0).low_pass(3500.0);
    with(s, far, -3.0).cut(0.0, clean.seconds()).drive(Shape::Clip, 14.0).high_pass(200.0).peak_to(0.0)
}

/// Hard techno, 145 to 150 BPM: clipped, with a crunch in the middle and a tail that fills the beat.
pub fn hard(note: f64) -> Sound {
    let skin = Fall { click: 4600.0, punch: 2.3, speed: 0.024, bend: 1.4, skin: 0.5, hold: 0.13, tail: 0.95 };
    let s = machine(skin, note, 0.395, 800.0, 3600.0);
    let clean = with(skin.clean(note, 0.395), beater(800.0, 2200.0, 0.034, 4), -3.0);
    let dirt = roar(&clean, &FACTORY, 170.0).eq(280.0, 1.0, -3.5).eq(3200.0, 0.8, -3.0).low_pass(5500.0);
    let dirt = strike(worn(dirt, -20.0, 4), 0.6, 0.045, 0.1, 1.0);
    with(s, dirt, -4.0).drive(Shape::Tube, 5.0).lows(60.0, 2.5).finished(Shape::Clip, 5.0, 0.05)
}

/// A pipe of steel, close and dark. The distortion of hardcore eats its echo.
const PIPE: Room =
    Room { gap: 0.003, bloom: 0.006, decay: [0.3, 0.4, 0.3, 0.15], low: 170.0, high: 5000.0, early: (10, 0.02) };

/// Three stages of distortion with equalizers between them, over a sub that goes around them all.
fn redline(note: f64, seconds: f64, tail: f64) -> Sound {
    let skin = Fall { click: 4000.0, punch: 2.8, speed: 0.024, bend: 1.4, skin: 0.4, hold: 0.09, tail };
    let low = machine(skin, note, seconds, 800.0, 3000.0);
    let clean = with(skin.clean(note, seconds), beater(600.0, 3000.0, 0.026, 7), -3.0);
    let s = roar(&clean, &PIPE, 230.0);
    // The tok: the second distortion hears a hill that falls with the punch.
    let s =
        wander(s, 2.0, 11.0, |t| glide(t, 2400.0, 800.0, 0.04)).drive(Shape::Clip, 12.0).high_pass(200.0).peak_to(0.0);
    // The growl: behind the last one a hill opens and closes again like a mouth.
    let mouth = |t: f64| glide(t - 0.04, 400.0, 950.0, 0.07) * glide(t - 0.11, 1.0, 0.42, seconds - 0.11);
    let s = wander(s.drive(Shape::Tube, 10.0), 3.0, 9.0, mouth).eq(320.0, 0.9, -3.0).low_pass(5500.0);
    let s = strike(worn(s, -18.0, 5), 0.6, 0.035, 0.12, 1.4 * tail);
    with(low, s, 0.0).drive(Shape::Tube, 4.0).lows(62.0, 2.0).finished(Shape::Clip, 5.0, 0.03)
}

/// Hardcore, 165 to 172 BPM: a hard tok, then a dirty tail that sings its note until the next beat.
pub fn gabber(note: f64) -> Sound {
    redline(note, 0.338, 1.3)
}

/// The same with a tail half as long, for rolls and for bars in which the bass sings.
pub fn gabber_short(note: f64) -> Sound {
    redline(note, 0.245, 0.65)
}

/// What rings when `s` strikes a plate of steel. The lowest tone is `low` Hz and gone after `seconds`, others sooner.
fn steel(s: &Sound, low: f64, seconds: f64) -> Sound {
    let mut tones = vec![];
    for (m, n) in (1..=9).flat_map(|m| (1..=9).map(move |n| (m as f64, n as f64))) {
        let f = low * (m * m + 1.618 * n * n) / 2.618;
        if f < 9000.0 {
            // How much of each depends on where the hammer falls.
            let level = (PI * m * 0.31).sin() * (PI * n * 0.23).sin() * (f / low).sqrt();
            let ring = seconds / (1.0 + f / 2200.0);
            tones.push((Biquad::band(f, PI * f * ring / 6.9), level));
        }
    }
    s.clone().map(|_, x| [tones.iter_mut().map(|(f, a)| f.run(x[0]) * *a).sum(); 2]).peak_to(0.0)
}

/// Industrial, up to 150 BPM: short and tight, a knock of steel in an empty factory. So short a kick may sing higher:
/// the fifth of the song, up to 38, gives it more chest.
pub fn industrial(note: f64) -> Sound {
    let skin = Fall { click: 4200.0, punch: 2.2, speed: 0.024, bend: 1.4, skin: 0.5, hold: 0.11, tail: 0.6 };
    // The valves push so short a tail up by some cents, so it starts out lower.
    let note = note - 0.04;
    let s = machine(skin, note, 0.38, 800.0, 4000.0);
    // The kick itself makes the plate ring, and one distortion takes both.
    let blow = with(skin.clean(note, 0.38), beater(350.0, 5000.0, 0.02, 12), -3.0);
    let ring = steel(&blow, 125.0, 0.2);
    let dirt =
        roar(&with(blow, ring, -2.0), &FACTORY, 200.0).eq(420.0, 1.0, -3.0).eq(2000.0, 0.8, -4.0).low_pass(5500.0);
    let s = with(s, strike(dirt, 0.35, 0.06, 0.06, 0.6), -6.0);
    s.drive(Shape::Tube, 7.0).lows(64.0, 2.5).finished(Shape::Clip, 5.0, 0.08)
}

/// The first beat after a break: a blow, and a drop into the sub that takes two seconds to die. In stereo, for `play`.
pub fn boom(note: f64) -> Sound {
    let skin = Fall { click: 4600.0, punch: 2.6, speed: 0.031, bend: 1.5, skin: 0.4, hold: 0.4, tail: 2.7 };
    let s = with(skin.warm(note, 2.4, 14.0, 300.0), beater(420.0, 2400.0, 0.03, 3), -5.0);
    let s = with(s, beater(1500.0, 5000.0, 0.012, 4), -7.0);
    let hot = crunch(&s, 120.0, 1500.0, 14.0);
    let s = with(s, hot, -6.0).drive(Shape::Tube, 6.0).eq(180.0, 1.0, -3.0);
    // The dust: noise that sinks with it.
    let mut r = Rng::new(21);
    let mut low = [Svf::default(); 2];
    let dust = Sound::stereo(1.2, |t| {
        let f = glide(t, 1600.0, 150.0, 0.5);
        std::array::from_fn(|c| low[c].run(r.white(), f, 0.8)[0] * fall(t, 1.0) * rise(t, 0.03))
    });
    let dust = dust.drive(Shape::Tanh, 12.0).high_pass(180.0).peak_to(0.0);
    let far = Room { gap: 0.045, high: 1800.0, low: 240.0, ..CAVE };
    let far = club(note).add(&dust, 0.0, -6.0).high_pass(220.0).only_space(&far).highs(1200.0, -5.0);
    with(with(s, dust, -14.0), far, -8.0).cut(0.0, 2.4).finished(Shape::Tanh, 4.0, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::{db, frames};

    /// How far the tone between two moments is from `note`, in cents: by how much it runs ahead of a sine there.
    fn cents(s: &Sound, note: f64, from: f64, to: f64) -> f64 {
        let f0 = hz(note);
        let turns = |at: f64| {
            let n = frames(3.0 / f0);
            let (mut re, mut im) = (0.0, 0.0);
            for (i, x) in s.0[frames(at)..].iter().take(n).enumerate() {
                let y = (x[0] + x[1]) as f64 * (0.5 - 0.5 * (TAU * i as f64 / n as f64).cos());
                let (sin, cos) = (TAU * f0 * (at + i as f64 / SR)).sin_cos();
                (re, im) = (re + y * cos, im - y * sin);
            }
            im.atan2(re) / TAU
        };
        let ahead = turns(to) - turns(from);
        1200.0 * (1.0 + (ahead - ahead.round()) / (to - from) / f0).log2()
    }

    #[test]
    fn kicks_are_in_tune_loud_and_over_in_time() {
        type Kick = (&'static str, fn(f64) -> Sound, f64);
        let all: [Kick; 8] = [
            ("club", club, 142.0),
            ("warehouse", warehouse, 136.0),
            ("hard", hard, 150.0),
            ("gabber", gabber, 172.0),
            ("gabber_short", gabber_short, 240.0),
            ("industrial", industrial, 150.0),
            ("electro", electro, 0.0),
            ("boom", boom, 0.0),
        ];
        for (name, kick, bpm) in all {
            for note in [26.0, 29.0, 33.0] {
                let s = kick(note);
                let c = cents(&s, note, 0.1, 0.16);
                assert!(c.abs() < 10.0, "{name} on {note}: {c:.1} cents");
                assert!((db(s.peak()) + 1.0).abs() < 0.01 && s.0.last().is_some_and(|x| x[0].abs() < 1e-4), "{name}");
                assert!(bpm == 0.0 || s.seconds() <= 60.0 / bpm, "{name} is too long for {bpm} BPM");
                let offset = s.0.iter().map(|x| x[0] as f64).sum::<f64>() / s.0.len() as f64;
                assert!(offset.abs() < 0.002, "{name} on {note}: offset {offset}");
            }
        }
    }

    #[test]
    fn rumble_and_roller_fill_their_time() {
        for bpm in [128.0, 134.0, 142.0] {
            let s = rumble(29.0, bpm);
            assert_eq!(s.0.len(), frames(240.0 / bpm));
            assert!(s.0[0][0].abs() < 1e-3 && s.0.last().is_some_and(|x| x[0].abs() < 1e-3));
            assert_eq!(roller(29.0, bpm).0.len(), frames(60.0 / bpm));
        }
    }
}
