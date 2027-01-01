//! What every front end shares: the fight and the run in progress (`session`), what the player may
//! see (`view`), the save (`save`), clicks turned into actions (`intent`), sounds to play (`cue`), icons (`icon`) and the patch notes (`changelog`).
//! No UI library and no game rule: every choice comes from `legal_actions()` or `run::Run`.

pub mod analytics;
pub mod changelog;
pub mod credits;
pub mod cue;
pub mod destination;
pub mod icon;
pub mod intent;
pub mod nav;

pub mod save;
pub mod scene;
pub mod session;
pub mod text;
pub mod tint;
pub mod view;

/// The engine types a front end names: plain ids and values. What is read from a fight or a run
/// comes as a view (`view`).
pub use duel_core::content::{BiomeLights, RelicDef};
pub use duel_core::content::{Focus, HelpLine};
pub use duel_core::game::{LinkMark, Phase, Place, Spot, Window};
pub use duel_core::run::challenge::Stamp;
pub use duel_core::run::{Map, NodeKind, NodeRef, Unlock};
pub use duel_core::{CardId, Content, Lang, Outcome, Rarity, Setup, Who, Zone};

pub use cue::Cue;
pub use destination::Destination;
pub use duel_core::run::Stat;
pub use icon::Icon;
pub use intent::{Intent, Item, Selection, Verb};
pub use save::{AnalyticsConsent, Settings, Store, TextSize};
pub use session::{Answers, BookLocation, Header, MIRROR_THREADED, Screen, Session, Speed, told};
pub use text::Voice;
