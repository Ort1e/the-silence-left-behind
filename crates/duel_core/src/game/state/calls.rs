//! What one call of the engine carries to another, bundled.

use crate::card::{CardId, Cost, Trigger};
use crate::game::{CostPick, PlayerAction, Prompt, Target, Who};

/// A declared attack: `who`'s monster in `zone`, on the monster in `target` (`None`: directly).
#[derive(Clone, Copy)]
pub(crate) struct Assault {
    pub who: Who,
    pub zone: usize,
    pub target: Option<usize>,
}

/// A set trap to activate: `who`'s in `zone`, answering `trigger`, with the attacked or summoned monster
/// (`target`) and your pick (`choice`).
#[derive(Clone, Copy)]
pub(crate) struct TrapCall {
    pub who: Who,
    pub zone: usize,
    pub trigger: Trigger,
    pub target: Option<usize>,
    pub choice: Option<Target>,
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
