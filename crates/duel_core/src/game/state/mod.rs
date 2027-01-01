//! The fight's state: data types, names, piles, stats, counters, life.

mod action;
mod active;
mod calls;
mod counters;
mod decider;
mod imagine;
mod life;
mod limits;
mod modifiers;
mod names;
mod perks;
mod piles;
mod prompt;
mod resolution;
mod stats;
mod types;

pub use action::*;
pub(in crate::game) use active::Source;
pub(crate) use calls::{Assault, HeldAttack, Paying};
pub(in crate::game) use decider::Decider;
pub use modifiers::{Cause, Influence};
pub use perks::Perks;
pub(in crate::game) use piles::Exit;
pub use piles::Pile;
pub use prompt::*;
pub use resolution::Resolution;
pub use types::*;
