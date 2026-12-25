//! Basses. Each function adds a finished track: synthesizer, dirt, overdrive, equalizer, chorus, echo and rooms. The
//! composer gives it patterns and a fader.
//!
//! All of them are written in the octave from C2 to C3 and sound an octave deeper as well, so a line can move from one to
//! the other, and at the same fader all are about equally loud. The fader (`mix`) comes behind the overdrive. The LEVEL of
//! the instrument is what goes into it: automate that for more or less dirt. Forces make the groove, from `v45` (a ghost,
//! dark and quiet) to `!` (bites): use them all. A `~` glides from the note before, `'` is a short note.
use super::List;
use crate::dsp::{Biquad, Rng, SR, Shape, Sound, Squash, Svf, amp, chain, envelope};
use crate::notation::{Part, Score, inst};
use pf_model::modulation::{self, source};
use pf_model::synth;
use std::f64::consts::TAU;

/// Basses are tracks and not sounds, so there is nothing here for `qooked-music sounds`.
pub const LIST: List = &[];

// What they have in common --------------------------------------------------------------------------------------------

/// Turns many knobs at once.
fn dial<'a>(p: Part<'a>, knobs: &[(usize, f32)]) -> Part<'a> {
    knobs.iter().fold(p, |p, (i, v)| p.set(inst(*i), *v))
}

/// Splits a sound at `hz`. Both parts together are the whole again.
fn split(x: &Sound, hz: f64) -> [Sound; 2] {
    [false, true].map(|high| {
        let mut f = [[Biquad::pass(hz, high); 2]; 2];
        x.clone().map(|_, v| [chain(&mut f[0], v[0]), chain(&mut f[1], v[1])])
    })
}

/// What valves, tape and bad cables do and a computer does not: the level trembles, on each side in its own way. An
/// overdrive after it makes dirt of that. 0.1 is an old machine, 0.4 a broken one.
fn grit(x: &Sound, by: f64) -> Sound {
    let mut r = Rng::new(9);
    let mut f = [[Biquad::pass(50.0, true), Biquad::pass(1400.0, false)]; 2];
    x.clone().map(|_, v| [0, 1].map(|c| v[c] * (1.0 + by * 7.0 * chain(&mut f[c], r.white()))))
}

/// A little grit and more belly, for the overdrive to chew on.
fn warm(x: &Sound) -> Sound {
    grit(x, 0.12).eq(240.0, 0.7, 3.0)
}

/// Overdrive in two bands, by `belly` and `top` dB. Below 450 Hz it is a warm valve that makes everything thick. Above,
/// `s` tears it, with the lows still in it: they push a resonance around, so that it growls instead of whistling.
/// `more` is how much louder this upper band is.
fn burn(x: &Sound, belly: f64, top: f64, s: Shape, more: f64) -> Sound {
    let [thick, _] = split(&x.clone().drive(Shape::Tube, belly), 450.0);
    let [_, torn] = split(&x.clone().highs(900.0, 6.0).drive(s, top), 450.0);
    thick.add(&torn, 0.0, more)
}

/// The weight of a bass: everything below `hz` from the clean sound, in the middle and steady, everything above it from
/// the dirty one. `by` lifts the clean part.
fn on(clean: &Sound, hz: f64, by: f64, dirty: &Sound) -> Sound {
    let [low, _] = split(&clean.clone().mono(), hz);
    let [_, high] = split(dirty, hz);
    high.add(&low.gain(by).drive(Shape::Tanh, 0.0), 0.0, 0.0)
}

/// Overdrive makes everything equally loud and bright. This gives back a `share` of the dynamics that the clean sound
/// had, and closes a filter as every note falls. A loud note is open up to `hz`.
fn breathe(dirty: Sound, clean: &Sound, share: f64, hz: f64) -> Sound {
    let loud = envelope(&clean.0, false);
    let (mut e, mut i, mut f) = (-60.0, 0, [Svf::default(); 2]);
    dirty.map(|_, v| {
        // It looks 5 ms ahead, or the attack would be lost.
        let l = loud.get(i + 240).map_or(-60.0, |l| *l as f64).max(-60.0);
        i += 1;
        e += (l - e) * if l > e { 0.004 } else { 0.0012 };
        let over = (e + 6.0).clamp(-40.0, 4.0);
        let (g, open) = (amp(over * share), hz * 2f64.powf(over / 12.0));
        [0, 1].map(|c| f[c].run(v[c], open, 0.8)[0] * g)
    })
}

/// Two slow copies that come a few milliseconds late, one on each side, for everything above `hz`: a chorus of the old
/// kind, that is heard on a single loudspeaker as well.
fn chorus(x: Sound, hz: f64, by: f64) -> Sound {
    let copy = x.clone().mono().high_pass(hz).0;
    let read = |at: f64| {
        let i = at.floor();
        let v = |i: f64| copy.get(i as usize).filter(|_| i >= 0.0).map_or(0.0, |f| f[0] as f64);
        v(i) + (v(i + 1.0) - v(i)) * (at - i)
    };
    x.map(|t, v| {
        let late = |ms: f64, sway: f64, hz: f64| read((t - (ms + sway * (TAU * hz * t).sin()) / 1000.0) * SR) * by;
        let (a, b) = (late(7.0, 2.6, 0.61), late(12.0, 3.4, 0.43));
        [v[0] + a - 0.3 * b, v[1] + b - 0.3 * a]
    })
}

/// Echoes in time of what lies between 500 Hz and 3.5 kHz, left and right in turn: the bass itself stays dry.
fn echo(x: Sound, seconds: f64, count: u32, drop: f64) -> Sound {
    let [_, high] = split(&x, 500.0);
    let from = high.low_pass(3500.0);
    (1..=count).fold(x, |s, i| {
        let side = if i % 2 == 1 { 0.7 } else { -0.7 };
        s.add(&from.clone().pan(side), seconds * i as f64, -drop * i as f64)
    })
}

/// Holds back what hurts the ears: between 2.3 and 5.5 kHz nothing gets much louder than `line` dB.
fn tame(x: Sound, line: f64) -> Sound {
    let [low, rest] = split(&x, 2300.0);
    let [sharp, high] = split(&rest, 5500.0);
    let held = sharp.squash(Squash { threshold: line, ratio: 6.0, attack: 0.001, release: 0.04 });
    low.add(&held, 0.0, 0.0).add(&high, 0.0, 0.0)
}

/// Lets the attack through and holds what follows.
fn punch(x: Sound) -> Sound {
    x.squash(Squash { threshold: -9.0, ratio: 2.0, attack: 0.018, release: 0.07 })
}

// The basses ----------------------------------------------------------------------------------------------------------

/// The squelching line of a small silver box, through an overdriven valve and an echo.
/// Move CUTOFF from 200 (closed, only a throb) over 16 bars to 2500 (wide open), RESONANCE 0.45 to 0.75, F_DECAY 0.3
/// (clicks) to 2 (howls). An accent opens the filter and lets it fall faster. Best from C2 to G3.
pub fn acid<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Acid Saw"),
        &[
            (synth::LEVEL, -5.0),
            (synth::SUB, 0.5),
            (synth::CUTOFF, 300.0),
            (synth::RESONANCE, 0.62),
            (synth::FILTER_ENV, 0.42),
            (synth::F_DECAY, 0.8),
            (synth::F_SUSTAIN, 0.0),
            (synth::KEY_TRACK, 0.2),
            (synth::FILTER_DRIVE, 0.7),
            (synth::A_DECAY, 1.2),
            (synth::A_SUSTAIN, 0.3),
            (synth::A_RELEASE, 0.04),
            (synth::ACCENT, 1.0),
            (synth::VELOCITY, 0.75),
            (synth::GLIDE, 0.065),
        ],
    )
    .route(0, source::ACCENT, synth::F_DECAY, -0.14, false)
    .route(1, source::RANDOM, synth::CUTOFF, 0.03, true)
    .through(acid_amp)
    .room(-8.0)
    .plate(-12.0)
}

/// What `acid` goes through, for a song that wants one more knob behind the overdrive.
pub fn acid_amp(x: Sound, step: f64) -> Sound {
    let fire = burn(&x, 14.0, 24.0, Shape::Tube, 0.0).eq(150.0, 0.8, 2.0).eq(1700.0, 0.8, 3.0);
    let fire = tame(fire.low_pass(7500.0), -23.0);
    let all = on(&x, 130.0, 1.0, &breathe(fire, &x, 0.6, 6000.0));
    echo(chorus(all, 400.0, 0.25), 3.0 * step, 4, 7.0).gain(-3.0)
}

/// Its angry sister for the climax: saw and square, more resonance than is good for it, clipped flat, in a big hall.
/// Move CUTOFF from 400 to 3000, F_DECAY 0.3 to 2, LFO_DEPTH 0 to 0.3 for a siren. Best from F2 to C4.
pub fn acid_scream<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Acid Scream"),
        &[
            (synth::LEVEL, -3.0),
            (synth::OSC_MIX, 0.45),
            (synth::OSC2_SEMI, -12.0),
            (synth::OSC2_FINE, 5.0),
            (synth::SUB, 0.5),
            (synth::CUTOFF, 600.0),
            (synth::RESONANCE, 0.68),
            (synth::FILTER_ENV, 0.42),
            (synth::F_DECAY, 1.0),
            (synth::FILTER_DRIVE, 0.8),
            (synth::A_SUSTAIN, 0.6),
            (synth::A_RELEASE, 0.04),
            (synth::ACCENT, 1.0),
            (synth::VELOCITY, 0.7),
            (synth::GLIDE, 0.06),
        ],
    )
    .route(0, source::ACCENT, synth::F_DECAY, -0.1, false)
    .route(1, source::RANDOM, synth::CUTOFF, 0.03, true)
    .through(scream_amp)
    .plate(-9.0)
    .cave(-12.0)
}

/// What `acid_scream` goes through.
pub fn scream_amp(x: Sound, step: f64) -> Sound {
    let fire = burn(&x, 18.0, 26.0, Shape::Clip, -4.0).eq(5000.0, 0.8, -3.0).low_pass(6000.0);
    let all = on(&x, 130.0, 3.0, &breathe(tame(fire, -22.0), &x, 0.5, 6000.0));
    echo(chorus(all, 400.0, 0.4), 3.0 * step, 5, 6.0).gain(-4.0)
}

/// The gritty sixteenth pulse of industrial music: saw and square an octave apart through a filter and a mixer that are
/// both driven too hard. Short notes (`F2'`), an accent on the off-beat now and then.
/// Move CUTOFF from 200 (stomps) to 1400 (barks), F_DECAY 0.15 to 0.6. Best from D2 to C3, its octave for the answers.
pub fn ebm<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Iron Ostinato"),
        &[
            (synth::LEVEL, -3.0),
            (synth::OSC1_WAVE, 0.0),
            (synth::OSC2_WAVE, 1.0),
            (synth::PULSE_WIDTH, 0.42),
            (synth::OSC2_SEMI, -12.0),
            (synth::OSC2_FINE, 8.0),
            (synth::OSC_MIX, 0.5),
            (synth::SUB, 0.6),
            (synth::NOISE, 0.05),
            (synth::CUTOFF, 420.0),
            (synth::RESONANCE, 0.4),
            (synth::FILTER_ENV, 0.42),
            (synth::F_DECAY, 0.3),
            (synth::F_SUSTAIN, 0.05),
            (synth::FILTER_DRIVE, 0.85),
            (synth::LFO_RATE, 0.21),
            (synth::LFO_DEPTH, 0.12),
            (synth::A_DECAY, 0.6),
            (synth::A_SUSTAIN, 0.35),
            (synth::A_RELEASE, 0.07),
            (synth::ACCENT, 1.0),
            (synth::VELOCITY, 0.8),
            (synth::MOD + modulation::ENV_DECAY, 0.05),
        ],
    )
    .route(0, source::ENV, synth::TUNE, 0.1, false)
    .route(1, source::RANDOM, synth::CUTOFF, 0.05, true)
    .route(2, source::RANDOM, synth::PULSE_WIDTH, 0.15, true)
    .route(3, source::ACCENT, synth::F_DECAY, 0.06, false)
    .route(4, source::ACCENT, synth::FILTER_ENV, 0.05, false)
    .through(|x, _| {
        let fire = burn(&warm(&x), 18.0, 25.0, Shape::Clip, 0.0).eq(180.0, 0.8, 2.0).eq(360.0, 1.0, -2.0);
        let fire = tame(fire.eq(1500.0, 0.7, 2.0).low_pass(7500.0), -23.0);
        let all = on(&x, 110.0, 4.0, &breathe(fire, &x, 0.55, 5500.0));
        punch(chorus(all, 400.0, 0.2)).gain(-1.0)
    })
    .room(-5.0)
    .plate(-13.0)
}

/// Detuned saws that grind against each other behind a filter that opens and closes every two bars, over a tone below
/// that never moves. Long notes.
/// Move CUTOFF from 250 (a threat) to 3000 (a wall), OSC2_FINE from 6 (slow) to 25 (seasick). Best from D2 to C3.
pub fn reese<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Wide Reese"),
        &[
            (synth::LEVEL, -6.0),
            (synth::OSC_MIX, 0.5),
            (synth::OSC2_FINE, 17.0),
            (synth::UNISON, 3.0),
            (synth::SPREAD, 0.4),
            (synth::SUB, 0.9),
            (synth::CUTOFF, 1400.0),
            (synth::RESONANCE, 0.2),
            (synth::FILTER_ENV, 0.0),
            (synth::FILTER_DRIVE, 0.4),
            (synth::A_ATTACK, 0.006),
            (synth::A_SUSTAIN, 1.0),
            (synth::A_RELEASE, 0.08),
            (synth::WIDTH, 1.0),
            (synth::GLIDE, 0.09),
        ],
    )
    .through(|x, step| {
        // The floor: all that lies below 68 Hz is the sub of the synthesizer. The octave above is made from it, so both
        // stay in step whatever the saws do.
        let [sub, _] = split(&x.clone().mono(), 68.0);
        let floor = sub.map(|_, v| v.map(|v| 1.5 * v + 3.0 * v * v)).drive(Shape::Tanh, 0.0).low_pass(190.0);
        // The saws: a valve, the filter, a hole in the sound that wanders against it once in a bar, a second valve.
        let [_, saws] = split(&x, 125.0);
        let mut f = [[Svf::default(); 2]; 2];
        let saws = grit(&saws, 0.25).gain(8.0).drive(Shape::Tube, 14.0).map(|t, v| {
            [0, 1].map(|c| {
                let sway = 0.5 - 0.5 * (TAU * t / (32.0 * step) - 0.5 * c as f64).cos();
                let hole = 700.0 * 2f64.powf(1.6 * (TAU * t / (16.0 * step) + 0.9 * c as f64).sin());
                let y = f[c][0].run(v[c], 500.0 * 2f64.powf(2.6 * sway), 1.6)[0];
                y - 0.95 * f[c][1].run(y, hole, 1.1)[1]
            })
        });
        let saws = saws.gain(3.0).drive(Shape::Tube, 9.0).highs(1500.0, 5.0).low_pass(6000.0);
        floor.add(&chorus(saws, 300.0, 0.4), 0.0, -3.0).gain(-5.0)
    })
    .room(-10.0)
    .plate(-8.0)
}

/// The bent rave bass and stab of 1991: pulses and saws in two octaves, never quite in tune, sliding into every note.
/// Glide (`~`) from note to note, end a phrase with a fall (`F2:4_12`). Move CUTOFF from 800 (behind a door) to 6000 (in
/// your face), GLIDE from 0.05 to 0.3. Best from C2 to C3, as a stab up to C4.
pub fn hoover<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Low Hoover"),
        &[
            (synth::LEVEL, -4.0),
            (synth::OSC1_WAVE, 1.0),
            (synth::OSC2_WAVE, 0.0),
            (synth::OSC2_SEMI, -12.0),
            (synth::OSC2_FINE, 11.0),
            (synth::OSC_MIX, 0.55),
            (synth::PWM, 1.0),
            (synth::LFO_RATE, 4.6),
            (synth::UNISON, 5.0),
            (synth::SPREAD, 0.65),
            (synth::SUB, 0.5),
            (synth::CUTOFF, 5000.0),
            (synth::RESONANCE, 0.1),
            (synth::FILTER_ENV, 0.1),
            (synth::FILTER_DRIVE, 0.4),
            (synth::A_ATTACK, 0.004),
            (synth::A_SUSTAIN, 0.95),
            (synth::A_RELEASE, 0.12),
            (synth::GLIDE, 0.13),
            (synth::WIDTH, 1.0),
            (synth::MOD + modulation::ENV_DECAY, 0.25),
        ],
    )
    .route(0, source::ENV, synth::TUNE, -0.1, false)
    .through(|x, _| {
        let fire = burn(&warm(&x), 17.0, 20.0, Shape::Tube, -1.0).eq(260.0, 0.8, 3.0).eq(750.0, 0.8, 2.0);
        let fire = fire.eq(2600.0, 0.8, -2.0).low_pass(6000.0).width(1.4);
        punch(on(&x, 100.0, 1.0, &chorus(fire, 200.0, 0.6))).gain(-2.0)
    })
    .plate(-5.0)
    .cave(-9.0)
}

/// A rubber band on a machine: a pulse and its octave that jump down into every note, with teeth. For electro and breaks.
/// Move CUTOFF from 250 to 1500 with `lock`, step by step, RESONANCE 0.3 to 0.7. Best from C2 to C3.
pub fn electro<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Robot Funk"),
        &[
            (synth::LEVEL, -3.0),
            (synth::OSC1_WAVE, 1.0),
            (synth::PULSE_WIDTH, 0.35),
            (synth::OSC2_WAVE, 0.0),
            (synth::OSC2_SEMI, -12.0),
            (synth::OSC2_FINE, 7.0),
            (synth::OSC_MIX, 0.5),
            (synth::SUB, 0.8),
            (synth::CUTOFF, 340.0),
            (synth::RESONANCE, 0.45),
            (synth::FILTER_ENV, 0.42),
            (synth::F_DECAY, 0.44),
            (synth::F_SUSTAIN, 0.05),
            (synth::FILTER_DRIVE, 0.6),
            (synth::A_DECAY, 1.0),
            (synth::A_SUSTAIN, 0.4),
            (synth::A_RELEASE, 0.09),
            (synth::ACCENT, 1.0),
            (synth::VELOCITY, 0.75),
            (synth::GLIDE, 0.055),
            (synth::MOD + modulation::ENV_DECAY, 0.07),
        ],
    )
    .route(0, source::ENV, synth::TUNE, 0.12, false)
    .route(1, source::RANDOM, synth::CUTOFF, 0.04, true)
    .route(2, source::ACCENT, synth::F_DECAY, 0.06, false)
    .through(|x, step| {
        let fire = burn(&warm(&x), 16.0, 20.0, Shape::Tube, -1.0).eq(1700.0, 0.7, 2.5).eq(2900.0, 1.0, -2.0);
        let all = on(&x, 130.0, 3.0, &breathe(tame(fire.low_pass(7000.0), -20.0), &x, 0.5, 5500.0));
        echo(chorus(all, 250.0, 0.4), 3.0 * step, 3, 9.0).gain(-1.0)
    })
    .room(-6.0)
    .plate(-14.0)
}

/// Pure weight, an octave below what is written, for the same notes as any other bass (turn that one's SUB to 0 then).
/// Warm enough that small speakers know which note it is. C2 to C3, best from E2 to A2.
pub fn sub<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Deep Sine"),
        &[
            (synth::LEVEL, 0.0),
            (synth::TUNE, -12.0),
            (synth::OSC2_WAVE, 2.0),
            (synth::OSC2_FINE, 0.0),
            (synth::OSC_MIX, 0.4),
            (synth::CUTOFF, 1200.0),
            (synth::FILTER_ENV, 0.0),
            (synth::FILTER_DRIVE, 0.0),
            (synth::A_ATTACK, 0.003),
            (synth::A_DECAY, 0.8),
            (synth::A_SUSTAIN, 0.75),
            (synth::A_RELEASE, 0.06),
            (synth::VELOCITY, 0.5),
            (synth::GLIDE, 0.07),
            (synth::MOD + modulation::ENV_DECAY, 0.06),
        ],
    )
    .route(0, source::ENV, synth::TUNE, 0.12, false)
    .through(|x, _| {
        // The octave above comes from the wave itself, the third tone from the valve.
        let warm = x.clone().mono().map(|_, v| v.map(|v| 1.2 * v - 4.0 * v * v)).drive(Shape::Tube, 10.0);
        breathe(warm.eq(150.0, 0.6, 4.0).low_pass(800.0), &x, 0.3, 1000.0).gain(-1.5)
    })
}

/// The off-beat bass of driving techno: a blow of saw and sub that is over when the next kick comes. Write it between the
/// kicks, the off-beat strongest (`. F2v60' F2! F2v80'`). Move CUTOFF from 150 (a push) to 1200 (a bark), F_DECAY 0.1
/// to 0.4. Best from D2 to A2.
pub fn drive<'a>(s: &'a mut Score, name: &str) -> Part<'a> {
    dial(
        s.bass(name, "Pluck Bass"),
        &[
            (synth::LEVEL, -7.0),
            (synth::OSC2_WAVE, 1.0),
            (synth::OSC2_SEMI, -12.0),
            (synth::OSC2_FINE, 4.0),
            (synth::OSC_MIX, 0.4),
            (synth::SUB, 0.5),
            (synth::CUTOFF, 280.0),
            (synth::RESONANCE, 0.25),
            (synth::FILTER_ENV, 0.42),
            (synth::F_DECAY, 0.26),
            (synth::F_SUSTAIN, 0.0),
            (synth::FILTER_DRIVE, 0.6),
            (synth::LFO_RATE, 0.14),
            (synth::LFO_DEPTH, 0.14),
            (synth::A_DECAY, 0.65),
            (synth::A_SUSTAIN, 0.0),
            (synth::A_RELEASE, 0.07),
            (synth::ACCENT, 1.0),
            (synth::VELOCITY, 0.7),
            (synth::MOD + modulation::ENV_DECAY, 0.05),
        ],
    )
    .route(0, source::ENV, synth::TUNE, 0.16, false)
    .route(1, source::RANDOM, synth::CUTOFF, 0.04, true)
    .through(|x, _| {
        let fire = grit(&x, 0.25).eq(220.0, 0.7, 5.0).drive(Shape::Tube, 18.0).eq(500.0, 0.6, 3.0).low_pass(4500.0);
        let low = x.clone().eq(100.0, 0.9, 4.0);
        let all = on(&low, 110.0, 3.0, &breathe(fire, &x, 0.45, 3000.0));
        punch(chorus(all, 300.0, 0.25)).gain(2.0)
    })
    .room(-5.0)
    .cave(-18.0)
}
