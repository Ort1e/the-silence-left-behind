//! The boss reward: an upgrade of a Unique card (docs/design/game-design.md, "Unique upgrades").

use super::{Run, RunState};
use crate::card::CardId;
use crate::content::Content;

/// How many upgrades the boss offers.
const OFFERED: usize = 2;

impl Run {
    /// Every upgrade the deck can get: those of its Unique cards. An upgraded card isn't one of them any more.
    pub fn upgrades(&self, c: &Content) -> Vec<CardId> {
        let mut deck = self.deck(c);
        deck.sort_unstable();
        deck.dedup();
        let mut out: Vec<CardId> = deck.iter().flat_map(|&id| c.upgrades_of(id)).collect();
        out.retain(|&id| !c.cards.get(id).draft);
        out
    }

    /// The state after a boss: the offer, or what comes after the boss (`after_boss`) if there is nothing to upgrade.
    pub(super) fn upgrade_offer(&mut self, c: &Content) -> Result<RunState, String> {
        let mut left = self.upgrades(c);
        let mut offer = Vec::new();
        while offer.len() < OFFERED && !left.is_empty() {
            offer.push(left.swap_remove(self.rng.below(left.len())));
        }
        if offer.is_empty() {
            return self.after_boss(c);
        }
        Ok(RunState::Upgrade(offer))
    }

    /// Takes the upgrade in `slot` of the offer: it replaces its card, then the next biome, or the run is won.
    pub fn upgrade(&mut self, c: &Content, slot: usize) -> Result<(), String> {
        let RunState::Upgrade(offer) = &self.state else {
            return Err("no upgrade to take".to_owned());
        };
        let Some(&card) = offer.get(slot) else {
            return Err(format!("no upgrade {slot} in the offer"));
        };
        let new = c.cards.get(card);
        let Some(base) = &new.upgrade_of else {
            return Err(format!("{} isn't an upgrade", new.id));
        };
        match self.cards.iter_mut().find(|x| *x == base) {
            Some(taken) => taken.clone_from(&new.id),
            None => {
                self.removed.push(base.clone());
                self.cards.push(new.id.clone());
            }
        }
        self.state = self.after_boss(c)?;
        Ok(())
    }
}
