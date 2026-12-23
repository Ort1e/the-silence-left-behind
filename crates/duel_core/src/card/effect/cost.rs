//! What an effect costs.

use crate::card::Filter;
use duel_core_macros::Catalogue;
use serde::{Deserialize, Serialize};

/// Tied to an effect: paid when it is declared, before it resolves (even if it is then negated). The effect
/// can't be used if its cost can't be paid. The player picks the cards of every cost but a mill
/// (`game/effects/cost_pick.rs`); the enemy takes them in a fixed order (`Game::cost_pick`).
#[derive(Debug, Clone, Serialize, Deserialize, Catalogue)]
pub enum Cost {
    /// Banish this many matching cards from your graveyard.
    Banish { count: u8, filter: Filter },
    /// Shuffle this many matching banished cards into your deck.
    ShuffleBanished { count: u8, filter: Filter },
    /// Discard this many matching cards from your hand (the player picks them). A piloted side sends them from its pool.
    Discard { count: u8, filter: Filter },
    /// Send this many matching monsters you control to the graveyard.
    Tribute { count: u8, filter: Filter },
    /// Send this many cards from the top of your deck to the graveyard (relics can lower it). A piloted side: cards of its pool at random.
    Mill { count: u8 },
    /// Pay this much life; only while some is left after it. Not damage.
    Life(i32),
    /// Banish this many matching monsters you control.
    BanishField { count: u8, filter: Filter },
    /// Detach this many Effigy materials from the monster with the effect (to the graveyard); only while it has them.
    Detach { count: u8 },
}

impl Cost {
    /// The cards it can be paid with; `None` if it takes any (a mill) or none (life).
    pub fn filter(&self) -> Option<&Filter> {
        match self {
            Cost::Banish { filter, .. }
            | Cost::ShuffleBanished { filter, .. }
            | Cost::Discard { filter, .. }
            | Cost::Tribute { filter, .. }
            | Cost::BanishField { filter, .. } => Some(filter),
            Cost::Mill { .. } | Cost::Life(_) | Cost::Detach { .. } => None,
        }
    }
}
