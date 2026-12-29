//! The card at work stays on the played spot until it is done: a spell is there already, and a card that acts from
//! elsewhere (a trap, a field spell, a monster's effect, a card of a pile) is shown there by a copy.

use super::{Card, Effect, EventView, Spots, Stage, Table};
use presenter::{CardId, LinkMark, Place, Spot, Who};

impl<L: Spots> Stage<L> {
    /// `card`, at `p`, is activated.
    pub(super) fn activated(&mut self, g: Table, card: CardId, p: Place) -> Vec<Effect<L>> {
        let s = self.side_mut(p.who);
        let shown = match p.spot {
            Spot::Monster(z) => s.monsters.get_mut(z).and_then(Option::as_mut),
            Spot::SpellTrap(z) => s.spell_traps.get_mut(z).and_then(Option::as_mut),
            Spot::Field => s.field_spell.as_mut(),
            Spot::Played => s.played.last_mut(),
            _ => None,
        };
        let pulse = shown.map(|c| {
            if c.view.face_down {
                // An activated trap turns up.
                c.view = g.card_view(card);
            }
            Effect::Pulse { id: c.id }
        });
        if p.spot != Spot::Played {
            self.feature(g, p.who, card);
        }
        pulse.into_iter().collect()
    }

    /// A numbered chain: the link that resolves is the one on show.
    pub(super) fn resolving_link(&mut self, g: Table, link: &LinkMark) {
        match (link.card, link.spot) {
            (Some(card), Some(spot)) if spot != Spot::Played => self.feature(g, link.who, card),
            // A spell is itself on the played spot, and a power has no card.
            _ => self.unfeature(),
        }
    }

    fn feature(&mut self, g: Table, who: Who, card: CardId) {
        if self.featured_card() == Some(card) {
            return;
        }
        self.unfeature();
        self.next_id += 1;
        let id = self.next_id;
        let view = g.card_view(card);
        // It appears there: the card itself didn't move.
        let born = self.spots.played_rect(who);
        self.side_mut(who).played.push(Card { id, view, born });
        self.copy = Some((who, id));
    }

    /// The copy leaves the played spot.
    pub(super) fn unfeature(&mut self) {
        if let Some((who, id)) = self.copy.take() {
            self.side_mut(who).played.retain(|c| c.id != id);
        }
    }

    /// Is a copy on the played spot?
    pub fn has_copy(&self) -> bool {
        self.copy.is_some()
    }

    fn featured_card(&self) -> Option<CardId> {
        let (who, id) = self.copy?;
        let played = &self.side(who).played;
        played.iter().find(|c| c.id == id)?.view.card
    }

    /// The cards to read on the played spots (not those only flying by, `held.rs`).
    pub fn on_show(&self) -> Vec<u32> {
        let both = self.player.played.iter().chain(&self.enemy.played);
        both.map(|c| c.id).filter(|&id| !self.is_held(id)).collect()
    }

    /// The card at work: the copy, else the newest on the played spots.
    pub fn at_work(&self) -> Option<(Who, usize)> {
        let id = match self.copy {
            Some((_, id)) => id,
            None => self.on_show().into_iter().max()?,
        };
        [Who::Player, Who::Enemy].into_iter().find_map(|who| {
            let played = &self.side(who).played;
            Some((who, played.iter().position(|c| c.id == id)?))
        })
    }

    /// Would `e` take a card off a played spot?
    pub fn takes_off_show(&self, e: &EventView) -> bool {
        let replaced = |card| self.copy.is_some() && self.featured_card() != card;
        match e {
            EventView::Moved {
                card: Some(card),
                from,
                ..
            } if from.spot == Spot::Played => {
                let both = self.player.played.iter().chain(&self.enemy.played);
                let mut there = both.filter(|c| c.view.card == Some(*card));
                there.any(|c| !self.is_held(c.id))
            }
            EventView::Activated { card: Some(c), .. } => replaced(Some(*c)),
            EventView::Chain {
                links,
                resolving: true,
            } => links.last().is_some_and(|l| replaced(l.card)),
            _ => false,
        }
    }
}
