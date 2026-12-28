//! What the front end reads: the events and the log of the fight (their words are in `describe`).

mod events;
mod log;

pub(in crate::game) use events::Recorder;
pub use events::{GameEvent, LinkMark, Place, Spot};
pub(crate) use log::{Back, Deed, Fate, LogEntry, Note, Noted, Public, RelicDid, Shortage};
