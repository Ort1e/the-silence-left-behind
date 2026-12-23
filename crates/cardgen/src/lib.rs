//! Card builder: composes a card's picture from its data, its art and its frame, and fits its name.
//! No Bevy, no rules: shared by the client and devtools.

mod cache;
pub mod compose;
pub mod image;
pub mod layout;
pub mod name;
mod spec;
mod text;

pub use compose::{CardSpec, compose};
pub use spec::{kind_tint, level_of};
