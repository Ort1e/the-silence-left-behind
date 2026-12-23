//! The fight's state: data types, names, piles, stats, counters, life.

mod action;
mod active;
mod calls;
mod counters;
mod decider;
mod imagine;
mod life;
mod names;
mod piles;
mod prompt;
mod resolution;
mod stats;
mod types;

pub use action::*;
pub(in crate::game) use active::Source;
pub(crate) use calls::{Assault, Paying, TrapCall};
pub(in crate::game) use decider::Decider;
pub(in crate::game) use piles::{Exit, Pile};
pub use prompt::*;
pub use resolution::Resolution;
pub use types::*;
