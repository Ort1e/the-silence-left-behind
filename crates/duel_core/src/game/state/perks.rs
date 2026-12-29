//! The passive bonuses a side fights with, and which of their limited uses are spent. Their hooks are in
//! `effects/relics/`.

use crate::content::RelicDef;

#[derive(Debug, Clone, Default)]
pub struct Perks {
    /// The fight has begun: what a relic does to the board before it (`StartBanished`) sets nothing off.
    pub(in crate::game) live: bool,
    /// What the side has: the player's relics, and the pieces and sets that act in a fight.
    pub(crate) owned: Vec<RelicDef>,
    /// Ids whose once-per-fight effect was used.
    pub(in crate::game) used: Vec<String>,
    /// Ids whose once-per-turn effect was used since either turn began.
    pub(in crate::game) used_this_turn: Vec<String>,
}
