//! Game rules with no drawing or sound, stepped at a fixed rate.
pub mod ai;
pub mod car;
pub mod race;
pub mod shape;
pub mod track;

pub use car::{Car, CarState, Event, Input, Item, Tune};
pub use race::{Difficulty, Phase, Race};
pub use track::Track;

pub const DT: f32 = 1.0 / 120.0;
