//! Rules engine for The Silence Left Behind. No UI and no game-engine dependency:
//! a CLI, the game window (`client` crate), the dev tools (`devtools` crate) or tests can all drive it.

pub mod bot;
pub mod card;
pub mod content;
pub mod describe;
mod files;
pub mod game;
pub mod lang;
pub mod record;
pub mod rng;
pub mod run;
pub mod scenario;
mod setup;
pub mod used;
pub mod util;

// The paths the other crates use most.
pub use bot::{Limits, choose, play_out};
pub use card::{CardDef, CardId, Kind, Rarity, Registry};
pub use content::{Content, EnemyDef};
pub use game::{
    CostPick, Game, GameEvent, Outcome, PlayerAction, PlayerSetup, Prompt, Target, Who, Zone,
};
pub use lang::Lang;
pub use run::challenge::RunResult;
pub use run::{RunState, mirror};
pub use setup::{Setup, fight, fight_with, starting_power, versus};

#[cfg(any(test, feature = "test-support"))]
pub mod test_support;

#[cfg(test)]
mod tests;
