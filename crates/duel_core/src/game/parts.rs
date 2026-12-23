//! The parts of `Game` that own their state: the board, the queue of what is waiting, the record.

use super::{CostPick, Pending, Prompt, QueuedStep, Side, Window};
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
    /// Your triggers waiting for the current resolution to end.
    pub(in crate::game) triggers: VecDeque<Pending>,
    pub(in crate::game) steps: VecDeque<QueuedStep>,
    /// The open player decision (a trigger to use or not, a deck pick), if any.
    pub(crate) prompt: Option<Prompt>,
    /// The open response window, if any.
    pub(crate) window: Option<Window>,
}
