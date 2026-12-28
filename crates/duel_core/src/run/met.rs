//! The cards met in a run, and whose flavor text the boss reveals (docs/lore/narrative.md, "Flavor text").
//! Cards of a Doctrine are left out: a class's texts come in the order of its `story`, met or not.

use super::Run;
use crate::Lang;
use crate::card::CardId;
use crate::content::Content;
use crate::game::{GameEvent, Spot, Who};
use crate::rng::{Rng, mix};
use std::collections::BTreeSet;

/// Added to the run's seed: the draw shares nothing with the map, the fights and the rewards.
const DRAW: u64 = 0xF1A7_0000;

/// No class owns it, nor an enemy that manifests a Doctrine.
fn of_no_doctrine(c: &Content, card: CardId) -> bool {
    let Some(source) = c.card_source.get(&card) else {
        return false;
    };
    match source.strip_prefix("enemies/") {
        Some(id) => c.enemy(id).is_some_and(|e| !e.doctrine),
        None => !source.starts_with("archetypes/"),
    }
}

/// The card this event shows to the player, on the enemy's side.
fn shown(e: &GameEvent) -> Option<CardId> {
    match e {
        GameEvent::Moved {
            card,
            to,
            face_down: false,
            ..
        } if to.who == Who::Enemy => match to.spot {
            Spot::Monster(_)
            | Spot::SpellTrap(_)
            | Spot::Field
            | Spot::Graveyard(_)
            | Spot::Banished(_) => Some(*card),
            _ => None,
        },
        GameEvent::TurnedUp {
            who: Who::Enemy,
            card,
            ..
        } => Some(*card),
        GameEvent::Activated {
            who: Who::Enemy,
            card,
            ..
        } => *card,
        _ => None,
    }
}

impl Run {
    /// The player saw this in a fight of the run.
    pub fn meet(&mut self, c: &Content, e: &GameEvent) {
        if let Some(card) = shown(e).filter(|&card| of_no_doctrine(c, card)) {
            self.met.insert(c.cards.get(card).id.clone());
        }
    }

    /// The cards whose flavor text the won run reveals, not `revealed` yet: the next of the class's story, then some
    /// of those met. The same run always gives the same.
    pub fn reveal(&self, c: &Content, revealed: &BTreeSet<String>) -> Vec<CardId> {
        let mut out = self.next_of_story(c, revealed);
        out.extend(self.draw_met(c, revealed));
        out
    }

    /// The next `rules.flavor.class_reveals` texts of the class's `story`.
    fn next_of_story(&self, c: &Content, revealed: &BTreeSet<String>) -> Vec<CardId> {
        let story = c.archetype(&self.archetype).map_or(&[][..], |a| &a.story);
        story
            .iter()
            .filter(|id| !revealed.contains(*id))
            .filter_map(|id| c.cards.find(id))
            .filter(|&card| c.card_flavor(Lang::En, card).is_some())
            .take(c.rules.flavor.class_reveals)
            .collect()
    }

    /// `rules.flavor.boss_reveals` at random among the cards met or taken that belong to no Doctrine.
    fn draw_met(&self, c: &Content, revealed: &BTreeSet<String>) -> Vec<CardId> {
        let taken = self.cards.iter().chain(&self.removed);
        let ids: BTreeSet<&String> = self.met.iter().chain(taken).collect();
        let mut left: Vec<CardId> = ids
            .into_iter()
            .filter(|id| !revealed.contains(*id))
            .filter_map(|id| c.cards.find(id))
            .filter(|&card| of_no_doctrine(c, card) && c.card_flavor(Lang::En, card).is_some())
            .collect();
        let mut rng = Rng::new(mix(mix(self.seed.wrapping_add(DRAW))));
        let mut out = Vec::new();
        while out.len() < c.rules.flavor.boss_reveals && !left.is_empty() {
            out.push(left.remove(rng.below(left.len())));
        }
        out
    }
}
