//! The upgrades of the Unique cards (docs/design/game-design.md, "Unique upgrades").

use super::Content;
use crate::card::CardId;

impl Content {
    /// The upgrades of `card`, in file order; none for a card that isn't Unique or is an upgrade itself.
    pub fn upgrades_of(&self, card: CardId) -> Vec<CardId> {
        let base = Some(&self.cards.get(card).id);
        (0..self.cards.cards.len())
            .filter(|&id| self.cards.get(id).upgrade_of.as_ref() == base)
            .collect()
    }
}
