//! Removing a card from the run's deck, or copying one (docs/design/biome-deep-forest.md, "Events").

use super::Run;
use crate::card::{CardId, Rarity};
use crate::content::Content;

impl Run {
    /// The cards that can be removed: all of the deck (Vestiges included) but the Unique ones (key card, event cards; a curse is Unique and can go), each once.
    pub fn removable(&self, c: &Content) -> Vec<CardId> {
        let mut out = self.deck(c);
        out.retain(|&id| {
            let d = c.cards.get(id);
            d.rarity != Rarity::Unique || d.curse
        });
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The cards an event can copy: the deck's, each once, but the Unique ones (curses included), and the Vestiges only
    /// while there is room for one more.
    pub fn copyable(&self, c: &Content) -> Vec<CardId> {
        let room = self.vestiges_len(c) < c.rules.deck.vestiges_max;
        let mut out = self.deck(c);
        out.retain(|&id| {
            let d = c.cards.get(id);
            d.rarity != Rarity::Unique && (room || !d.kind.is_vestige())
        });
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Removes one copy of `card` for the rest of the run: a taken one first, else a starter one.
    pub(crate) fn remove_card(&mut self, c: &Content, card: CardId) -> Result<(), String> {
        if !self.removable(c).contains(&card) {
            return Err(format!("card {card} can't be removed"));
        }
        let id = &c.cards.get(card).id;
        match self.cards.iter().position(|x| x == id) {
            Some(i) => {
                self.cards.remove(i);
            }
            None => self.removed.push(id.clone()),
        }
        Ok(())
    }
}
