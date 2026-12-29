//! The traveler's gear (docs/design/traveler.md, "Gear"): the pieces worn and the bag, found on bosses and at the
//! Reminder. What they add to the stats: `stats.rs`.

use super::{NodeKind, NodeRef, Run, RunState};
use super::{Pieces, record};
use crate::card::Rarity;
use crate::content::{Content, GearDef, Slot};
use serde::{Deserialize, Serialize};

/// What a run holds of pieces, by id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gear {
    /// At most one in each slot.
    pub worn: Vec<String>,
    /// The spares, in the order found.
    pub bag: Vec<String>,
    /// What the last elite beaten left, told with its reward.
    #[serde(default)]
    pub spoils: Option<Spoils>,
    /// The binder's pieces when the run began, each as tempered as it stays for this run.
    pub tempered: Pieces,
    /// The first pieces on offer: one is taken, or none, before the run goes anywhere.
    pub offer: Vec<String>,
    /// The piece the run started with: never sold.
    pub first: Option<String>,
    /// What the run adds to the binder: the pieces seen, with the tempering they earned.
    pub found: Pieces,
}

/// What beating an elite gives.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Spoils {
    /// Its piece.
    Piece(String),
    /// Shards, the run having its piece already.
    Shards(u32),
}

impl Gear {
    pub fn owns(&self, id: &str) -> bool {
        self.worn.iter().chain(&self.bag).any(|x| x == id)
    }

    /// The piece worn in `slot`.
    pub fn in_slot<'a>(&self, c: &'a Content, slot: Slot) -> Option<&'a GearDef> {
        let mut worn = self.worn.iter().filter_map(|id| c.piece(id));
        worn.find(|g| g.slot == slot)
    }
}

/// The price of a piece of `rarity` in a `(common, uncommon, rare)` list.
fn of_rarity(prices: (u32, u32, u32), rarity: Rarity) -> u32 {
    match rarity {
        Rarity::Common => prices.0,
        Rarity::Uncommon => prices.1,
        _ => prices.2,
    }
}

impl Run {
    /// The pieces of this traveler the run doesn't have, the signature ones aside: what a boss or the Reminder can
    /// show.
    pub(crate) fn missing_gear(&self, c: &Content) -> Vec<String> {
        let found = c.gear.iter().filter(|g| {
            g.signature_of.is_none() && c.finds(&self.archetype, g) && !self.gear.owns(&g.id)
        });
        found.map(|g| g.id.clone()).collect()
    }

    /// The signature piece the enemy of `node` wears: an elite's or a boss's.
    pub fn enemy_gear(&self, c: &Content, node: NodeRef) -> Vec<String> {
        let worn = self
            .map
            .node(node)
            .filter(|n| matches!(n.kind, NodeKind::Elite | NodeKind::Boss))
            .and_then(|n| c.signature(&self.archetype, &n.enemy));
        worn.map(|g| g.id.clone()).into_iter().collect()
    }

    /// The fight won was an elite's: its piece, or shards if the run has it.
    pub(super) fn take_spoils(&mut self, c: &Content) {
        let Some(at) = self.at() else {
            return;
        };
        if self.map.node(at).is_none_or(|n| n.kind != NodeKind::Elite) {
            return;
        }
        let Some(id) = self.enemy_gear(c, at).pop() else {
            return;
        };
        record(&mut self.gear.found, &id, 0);
        let spoils = if self.gear.owns(&id) {
            let shards = c.rules.gear.elite_shards;
            self.shards += shards;
            Spoils::Shards(shards)
        } else {
            self.gain_gear(c, &id);
            Spoils::Piece(id)
        };
        self.gear.spoils = Some(spoils);
    }

    /// A found piece: worn if its slot is empty (and the life allows it), else in the bag.
    pub(crate) fn gain_gear(&mut self, c: &Content, id: &str) {
        let empty = c
            .piece(id)
            .is_some_and(|g| self.gear.in_slot(c, g.slot).is_none());
        let worn = [self.gear.worn.clone(), vec![id.to_owned()]].concat();
        if !empty || self.dress(c, worn).is_err() {
            self.gear.bag.push(id.to_owned());
        }
    }

    /// Changes what is worn: maximum and current life move together. Refused if no life would be left.
    fn dress(&mut self, c: &Content, worn: Vec<String>) -> Result<(), String> {
        let before = self.max_life(c);
        let old = std::mem::replace(&mut self.gear.worn, worn);
        let life = self.start_life + self.max_life(c) - before;
        if life <= 0 {
            self.gear.worn = old;
            return Err("there wouldn't be any life left".to_owned());
        }
        self.start_life = life;
        Ok(())
    }

    fn on_map(&self) -> Result<(), String> {
        if self.state != RunState::Map {
            return Err("gear is changed between fights".to_owned());
        }
        Ok(())
    }

    /// Wears a piece of the bag; the one of its slot goes to the bag, in its place.
    pub fn wear(&mut self, c: &Content, id: &str) -> Result<(), String> {
        self.on_map()?;
        let Some(at) = self.gear.bag.iter().position(|x| x == id) else {
            return Err(format!("'{id}' isn't in the bag"));
        };
        let slot = c.piece(id).ok_or(format!("unknown piece '{id}'"))?.slot;
        let old = self.gear.in_slot(c, slot).map(|g| g.id.clone());
        let mut worn = self.gear.worn.clone();
        worn.retain(|x| old.as_ref() != Some(x));
        worn.push(id.to_owned());
        self.dress(c, worn)?;
        self.gear.bag.remove(at);
        if let Some(old) = old {
            self.gear.bag.insert(at, old);
        }
        Ok(())
    }

    /// Puts a worn piece in the bag.
    pub fn take_off(&mut self, c: &Content, id: &str) -> Result<(), String> {
        self.on_map()?;
        if !self.gear.worn.iter().any(|x| x == id) {
            return Err(format!("'{id}' isn't worn"));
        }
        let mut worn = self.gear.worn.clone();
        worn.retain(|x| x != id);
        self.dress(c, worn)?;
        self.gear.bag.push(id.to_owned());
        Ok(())
    }

    /// What the Reminder asks for a piece.
    pub(super) fn gear_price(&self, c: &Content, id: &str) -> u32 {
        let rarity = c.piece(id).map_or(Rarity::Common, |g| g.rarity);
        self.reminder_price(c, of_rarity(c.rules.gear.price, rarity))
    }

    /// What the Reminder pays for a piece of the bag.
    pub fn sell_price(&self, c: &Content, id: &str) -> u32 {
        let rarity = c.piece(id).map_or(Rarity::Common, |g| g.rarity);
        of_rarity(c.rules.gear.sell, rarity)
    }

    /// Sells a piece of the bag, at an open Reminder. The shards aren't raised by Memory.
    pub fn sell_gear(&mut self, c: &Content, id: &str) -> Result<(), String> {
        if !matches!(self.state, RunState::Shop(_)) {
            return Err("no Reminder open".to_owned());
        }
        let Some(at) = self.gear.bag.iter().position(|x| x == id) else {
            return Err(format!("'{id}' isn't in the bag"));
        };
        if self.gear.first.as_deref() == Some(id) {
            return Err("the piece you set out with isn't for sale".to_owned());
        }
        let price = self.sell_price(c, id);
        self.gear.bag.remove(at);
        self.shards += price;
        Ok(())
    }

    /// What comes after the boss's upgrade: a choice of pieces, or the next biome. The last boss offers none, as
    /// nothing is left to wear it in.
    pub(super) fn gear_offer(&mut self, c: &Content) -> Result<RunState, String> {
        let mut left = self.missing_gear(c);
        let mut offer = Vec::new();
        if !c.last_biome(self.biome) {
            // The boss's own piece is among them.
            let worn = self.at().map_or_else(Vec::new, |at| self.enemy_gear(c, at));
            offer.extend(worn.into_iter().filter(|id| !self.gear.owns(id)));
            while offer.len() < c.rules.gear.boss_offered && !left.is_empty() {
                offer.push(left.swap_remove(self.rng.below(left.len())));
            }
        }
        for id in &offer {
            record(&mut self.gear.found, id, 0);
        }
        if offer.is_empty() {
            return self.after_boss(c);
        }
        Ok(RunState::Gear(offer))
    }

    /// Takes the piece in `slot` of the offer (`None`: none): the run's first one, or a boss's, then the next biome.
    pub fn take_gear(&mut self, c: &Content, slot: Option<usize>) -> Result<(), String> {
        if self.state == RunState::Map && !self.gear.offer.is_empty() {
            return self.take_first(c, slot);
        }
        let RunState::Gear(offer) = &self.state else {
            return Err("no gear offered".to_owned());
        };
        let id = match slot {
            Some(i) => Some(offer.get(i).ok_or("no such piece")?.clone()),
            None => None,
        };
        if let Some(id) = id {
            self.gain_gear(c, &id);
        }
        self.state = self.after_boss(c)?;
        Ok(())
    }
}
