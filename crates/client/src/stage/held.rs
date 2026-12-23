//! A card being played that ends on the board stays drawn where it was until it gets there: it flies
//! there directly, without a stop on the played spot.

use super::{EventView, Spots, Stage};
use presenter::{CardId, Spot};

/// Is `e` the step of `card` to the played spot, and does `rest` put it on the board?
pub fn passes_through<'a>(
    e: &EventView,
    rest: impl IntoIterator<Item = &'a EventView>,
) -> Option<CardId> {
    let EventView::Moved {
        card: Some(card),
        to,
        ..
    } = e
    else {
        return None;
    };
    if to.spot != Spot::Played {
        return None;
    }
    let next = rest.into_iter().find_map(|e| match e {
        EventView::Moved {
            card: Some(c),
            from,
            to,
            ..
        } if c == card && from.spot == Spot::Played => Some(to.spot),
        _ => None,
    })?;
    matches!(
        next,
        Spot::Monster(_) | Spot::SpellTrap(_) | Spot::Field | Spot::Attached { .. }
    )
    .then_some(*card)
}

impl<L: Spots> Stage<L> {
    /// Keeps `card`, just moved to the played spot, where it was drawn.
    pub fn hold(&mut self, card: CardId) {
        let both = self.player.played.iter().chain(&self.enemy.played);
        let ids = both.filter(|c| c.view.card == Some(card)).map(|c| c.id);
        self.held.extend(ids.collect::<Vec<_>>());
    }

    pub fn is_held(&self, id: u32) -> bool {
        self.held.contains(&id)
    }
}
