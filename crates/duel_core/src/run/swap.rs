//! The card swap of a rest site and of an event (docs/design/biome-deep-forest.md, "Campfire"): a card of the deck for one of the
//! same rarity and kind (main deck or Vestiges).

use super::Run;
use super::reward::reward_pool;
use crate::card::{CardId, Rarity};
use crate::content::Content;
use crate::rng::{Rng, mix};

/// The cards `card` can be swapped for, sorted: the class's cards and the staples of its rarity and deck (main or
/// extra) of the Doctrine `archetype`, `card` itself left out.
fn swap_candidates(c: &Content, archetype: &str, card: CardId) -> Vec<CardId> {
    let given = c.cards.get(card);
    // A curse is given up for a Common card (it has no rarity of its own to match).
    let rarity = if given.curse {
        Rarity::Common
    } else {
        given.rarity
    };
    // No Vestiges limit: a Vestige takes the place of another.
    let mut out = reward_pool(c, archetype, 0);
    out.extend(c.staples());
    out.retain(|&id| {
        let d = c.cards.get(id);
        id != card && d.rarity == rarity && d.kind.is_vestige() == given.kind.is_vestige()
    });
    out.sort_unstable();
    out.dedup();
    out
}

impl Run {
    /// The cards that `card` can be swapped for: the pool its offer is drawn from.
    pub(crate) fn swap_options(&self, c: &Content, card: CardId) -> Vec<CardId> {
        swap_candidates(c, &self.archetype, card)
    }

    /// The cards of the deck that can be swapped: the removable ones that have another card to take their place.
    pub fn swappable(&self, c: &Content) -> Vec<CardId> {
        let mut out = self.removable(c);
        out.retain(|&id| !swap_candidates(c, &self.archetype, id).is_empty());
        out
    }

    /// The cards offered in place of `card`: `reward.swap_offered` of its candidates, drawn from the
    /// node's seed and `card` so backing out and picking the same card again gives the same offer.
    pub(super) fn swap_offer(&self, c: &Content, card: CardId) -> Vec<CardId> {
        let mut cards = swap_candidates(c, &self.archetype, card);
        let node = self.at().unwrap_or((0, 0));
        let mut rng = self.rng_at(node);
        let mut seeded = Rng::new(mix(rng.next_u64() ^ mix(card as u64 + 1)));
        seeded.shuffle(&mut cards);
        cards.truncate(c.rules.reward.swap_offered);
        cards
    }
}
