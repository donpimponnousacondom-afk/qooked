//! The sounds that the songs are made of. Each file is one family. A function gives either a `Sound`, for `Score::kit` and
//! `Score::play`, or adds a whole instrument to a score and gives its `Part`, ready for patterns.
use crate::dsp::Sound;

/// Sounds with the settings they are listened to with: `qooked-music sounds` writes them all.
pub type List = &'static [(&'static str, fn() -> Sound)];

pub mod bass;
pub mod breaks;
pub mod drummer;
pub mod drums;
pub mod kicks;
pub mod kitchen;
pub mod metal;
pub mod moves;
pub mod riff;
pub mod synth;
pub mod voice;

pub const ALL: &[(&str, List)] = &[
    ("bass", bass::LIST),
    ("breaks", breaks::LIST),
    ("drummer", drummer::LIST),
    ("drums", drums::LIST),
    ("kicks", kicks::LIST),
    ("kitchen", kitchen::LIST),
    ("metal", metal::LIST),
    ("moves", moves::LIST),
    ("riff", riff::LIST),
    ("synth", synth::LIST),
    ("voice", voice::LIST),
];
