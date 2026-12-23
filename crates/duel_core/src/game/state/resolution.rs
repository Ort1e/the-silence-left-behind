//! What a resolving effect carries from one step to the next, and what an open prompt keeps to resume it.

use crate::card::{Action, CardId};
use crate::game::{Target, Who};

/// An effect being resolved: whose it is (`who`), its card (`None` for a power), its `target`, the
/// zone of its monster (`None` if it isn't on the field), and its actions still to resolve (`rest`).
#[derive(Debug, Clone)]
pub struct Resolution {
    pub who: Who,
    pub card: Option<CardId>,
    pub target: Option<Target>,
    pub zone: Option<usize>,
    pub rest: Vec<Action>,
}

impl Resolution {
    /// `who`'s effect of `card`, with no actions yet.
    pub fn new(
        who: Who,
        card: Option<CardId>,
        target: Option<Target>,
        zone: Option<usize>,
    ) -> Self {
        Self {
            who,
            card,
            target,
            zone,
            rest: Vec::new(),
        }
    }

    /// The same effect with `rest` as its actions left.
    pub fn then(self, rest: Vec<Action>) -> Self {
        Self { rest, ..self }
    }

    /// The same effect aimed at `target` (one action's pick), with no actions left.
    pub(crate) fn aimed(&self, target: Option<Target>) -> Self {
        Self {
            target,
            rest: Vec::new(),
            ..*self
        }
    }
}
