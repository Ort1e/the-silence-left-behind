//! The parts of `Game` that own their state: the board, the queue of what is waiting, the record.

use super::{Chain, CostPick, HeldAttack, Occasion, Pending, Prompt, QueuedStep, Side, Window};
use std::collections::VecDeque;

/// The two sides of the fight.
#[derive(Clone)]
pub(crate) struct Board {
    pub(crate) player: Side,
    pub(crate) enemy: Side,
}

/// What waits for the fight to go on: picked costs, triggers, steps, the open prompt and response window.
#[derive(Clone, Default)]
pub(crate) struct Queue {
    /// The cards you picked to pay the cost of the action being performed (`Prompt::Cost`), in order.
    pub(in crate::game) prepaid: Option<VecDeque<CostPick>>,
    /// The chain being built or resolved, if any.
    pub(crate) chain: Option<Chain>,
    /// Both sides' triggers waiting for the chain to end, in the order they happened.
    pub(in crate::game) triggers: Vec<Pending>,
    /// What happened since the chain started and can be answered in the next one.
    pub(in crate::game) occasions: Vec<Occasion>,
    pub(in crate::game) steps: VecDeque<QueuedStep>,
    /// The open player decision (a trigger to use or not, a deck pick), if any.
    pub(crate) prompt: Option<Prompt>,
    /// The declared attack, until its answers are given.
    pub(in crate::game) attack: Option<HeldAttack>,
    /// What you are asked to answer now, if anything: the chain waits.
    pub(crate) window: Option<Window>,
}
