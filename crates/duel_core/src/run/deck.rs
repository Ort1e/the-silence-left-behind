//! The cards of a run: the starter's, plus those taken, minus those removed.

use super::Run;
use crate::card::CardId;
use crate::content::Content;

impl Run {
    /// Every card of the run: the starter's (Vestiges included) and the cards taken, minus the removed ones.
    pub fn deck(&self, c: &Content) -> Vec<CardId> {
        let starter = c.archetype(&self.archetype).map(|a| &a.starter);
        let mut out: Vec<CardId> = starter
            .into_iter()
            .flat_map(|s| [c.expand(&s.main), c.expand(&s.extra)].concat())
            .collect();
        out.extend(self.cards.iter().filter_map(|id| c.cards.find(id)));
        for id in self.removed.iter().filter_map(|id| c.cards.find(id)) {
            if let Some(i) = out.iter().position(|&x| x == id) {
                out.remove(i);
            }
        }
        out
    }

    /// Cards in the Vestiges.
    pub(super) fn vestiges_len(&self, c: &Content) -> usize {
        let deck = self.deck(c);
        let extra = deck.iter().filter(|&&id| c.cards.get(id).kind.is_vestige());
        extra.count()
    }
}
