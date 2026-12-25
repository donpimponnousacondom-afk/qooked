//! The songs, one file each.
use crate::notation::Score;

pub struct Song {
    /// Name of the file: `assets/qooked/music/<id>.ogg`.
    pub id: &'static str,
    pub title: &'static str,
    pub make: fn() -> Score,
}

#[allow(unused_imports)]
mod prelude {
    pub(crate) use crate::desk::Bus::*;
    pub(crate) use crate::dsp::{Biquad, Osc, Rng, Shape, Sound, Squash, Svf, amp, db, fall, glide, hz, rise};
    pub use crate::notation::{Part, Score, inst, lane, lanes::*, spread, strip as chan};
    pub(crate) use crate::palette;
    pub(crate) use crate::sound;
    pub(crate) use crate::space::{CAVE, PLATE, ROOM};
    pub use pf_model::{ArpMode, EffectKind::*, InstrumentKind, STEP, Scale, SectionKind::*, Target};
    pub use pf_model::{drum, fm, granular, modulation, sampler, strip, synth, voice, wavetable};
}

mod acid_bath;
mod cast_iron;
mod flambe;
mod overcooked;
mod preheat;
mod pressure_cooker;
mod rocket_jump;
mod ultra_trailer;
mod ultraqooked;
mod well_done;

pub const SONGS: &[Song] = &[
    Song { id: "acid_bath", title: "Acid Bath", make: acid_bath::song },
    Song { id: "cast_iron", title: "Cast Iron", make: cast_iron::song },
    Song { id: "flambe", title: "Flambé", make: flambe::song },
    Song { id: "overcooked", title: "Overcooked", make: overcooked::song },
    Song { id: "preheat", title: "Preheat", make: preheat::song },
    Song { id: "pressure_cooker", title: "Pressure Cooker", make: pressure_cooker::song },
    Song { id: "rocket_jump", title: "Rocket Jump", make: rocket_jump::song },
    Song { id: "ultra_trailer", title: "ULTRAQOOKED (trailer)", make: ultra_trailer::song },
    Song { id: "ultraqooked", title: "ULTRAQOOKED", make: ultraqooked::song },
    Song { id: "well_done", title: "Well Done", make: well_done::song },
];
