//! What one call of the engine carries to another, bundled.

use crate::card::{CardId, Cost};
use crate::game::{CostPick, PlayerAction, Prompt, Who};

/// A declared attack: `who`'s monster in `zone`, on the monster in `target` (`None`: directly).
#[derive(Clone, Copy)]
pub(crate) struct Assault {
    pub who: Who,
    pub zone: usize,
    pub target: Option<usize>,
}

/// A declared attack that waits for its answers, and what they made of it: `negated`: it doesn't happen; `protected`:
/// no damage and no destruction for its target.
#[derive(Clone, Copy)]
pub(crate) struct HeldAttack {
    pub attack: Assault,
    pub negated: bool,
    pub protected: bool,
}

/// A cost being picked: `card`'s `cost`, then `action` is performed. `picked`: so far; `before`: the prompt
/// open when it started.
pub(crate) struct Paying {
    pub card: CardId,
    pub cost: Cost,
    pub action: PlayerAction,
    pub before: Option<Box<Prompt>>,
    pub picked: Vec<CostPick>,
}
