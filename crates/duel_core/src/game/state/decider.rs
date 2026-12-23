//! Who makes a side's choices while it plays a card or pays a cost.

use crate::game::{Game, Who};

/// The decision source of a side, chosen once at the top of a play or pay path; the code below asks it instead of
/// testing `piloted` again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game) enum Decider {
    /// A person: a cost with a choice opens a `Prompt`, the enemy's monsters may negate the spell.
    Prompt,
    /// The pool AI (the enemy, or the player side in a versus fight): it pays from its pool, and a person facing it
    /// gets a window to answer.
    Pilot,
}

impl Game {
    /// `w`'s decision source.
    pub(in crate::game) fn decider(&self, w: Who) -> Decider {
        if self.piloted(w) {
            Decider::Pilot
        } else {
            Decider::Prompt
        }
    }
}
