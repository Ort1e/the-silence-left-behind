//! The Reminder, a shop (docs/design/game-design.md, "Memory shards & the Reminder"): cards, a relic and a
//! card removal for memory shards. The shelves are drawn from the node's own rng, so a resumed save shows the same ones.

use super::chest::relics_to_find;
use super::record;
use super::reward::reward_pool;
use super::{NodeKind, NodeRef, Run, RunState};
use crate::card::{CardId, Rarity};
use crate::content::Content;

/// A card for sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    pub card: CardId,
    /// In memory shards.
    pub price: u32,
    /// A generic staple, not a card of the class.
    pub neutral: bool,
}

/// What the Reminder still sells (an item bought leaves its shelf).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShopStock {
    /// The class cards, then the neutral ones.
    pub cards: Vec<Shelf>,
    /// A relic id and its price; `None` if none was left or it was bought.
    pub relic: Option<(String, u32)>,
    /// A piece of gear and its price; `None` if the run has them all or it was bought.
    pub gear: Option<(String, u32)>,
}

/// Why something on sale can't be bought now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Shards,
    VestigesFull,
}

impl Run {
    /// Goes to the Reminder `node` and draws its stock. Then buy, remove, and `leave_reminder`.
    pub fn open_reminder(&mut self, c: &Content, node: NodeRef) -> Result<(), String> {
        if !self.choices().contains(&node) {
            return Err(format!("node {node:?} can't be reached from here"));
        }
        if self.map.node(node).map(|n| n.kind) != Some(NodeKind::Reminder) {
            return Err(format!("node {node:?} isn't a Reminder"));
        }
        self.scope(node);
        let stock = self.draw_stock(c)?;
        self.go_to(node);
        self.state = RunState::Shop(stock);
        Ok(())
    }

    fn draw_stock(&mut self, c: &Content) -> Result<ShopStock, String> {
        let rules = &c.rules.shop;
        let a = c
            .archetype(&self.archetype)
            .ok_or(format!("unknown archetype '{}'", self.archetype))?;
        let vestiges = self.vestiges_len(c);
        let class = reward_pool(c, &self.archetype, vestiges);
        let mut neutral = c.staples();
        neutral.retain(|&id| !c.cards.get(id).curse);
        let mut cards: Vec<Shelf> = Vec::new();
        for (mut pool, count, is_neutral) in [
            (class, rules.class_cards, false),
            (neutral, rules.neutral_cards, true),
        ] {
            self.rng.shuffle(&mut pool);
            cards.extend(pool.into_iter().take(count).map(|card| Shelf {
                card,
                price: self.reminder_price(c, card_price(c, card)),
                neutral: is_neutral,
            }));
        }
        let price = self.reminder_price(c, rules.relic_price);
        let relic = self.pick_relic(&relics_to_find(c, a)).map(|id| (id, price));
        let mut pieces = self.missing_gear(c);
        self.rng.shuffle(&mut pieces);
        let gear = pieces.pop().map(|id| {
            record(&mut self.gear.found, &id, 0);
            let price = self.gear_price(c, &id);
            (id, price)
        });
        Ok(ShopStock { cards, relic, gear })
    }

    /// What removing a card costs now: the first price, plus the rise for each card removed already.
    pub fn removal_price(&self, c: &Content) -> u32 {
        if self.free_removal(c) {
            return 0;
        }
        let (first, rise) = c.rules.shop.removal_price;
        self.reminder_price(c, first + rise * self.removals_paid)
    }

    fn pay(&mut self, price: u32) -> Result<(), String> {
        if self.shards < price {
            return Err(format!("{price} shards needed, {} held", self.shards));
        }
        self.shards -= price;
        Ok(())
    }

    fn stock(&self) -> Result<&ShopStock, String> {
        match &self.state {
            RunState::Shop(s) => Ok(s),
            _ => Err("no Reminder open".to_owned()),
        }
    }

    /// Buys the card on shelf `i` (`ShopStock::cards`): it joins the deck.
    pub fn buy_card(&mut self, c: &Content, i: usize) -> Result<(), String> {
        let shelf = self.stock()?.cards.get(i).ok_or("no such shelf")?.clone();
        match self.shelf_refusal(c, &shelf) {
            Some(Refusal::VestigesFull) => return Err("the Vestiges are full".to_owned()),
            Some(Refusal::Shards) | None => self.pay(shelf.price)?,
        }
        self.gain_card(c, shelf.card);
        if let RunState::Shop(s) = &mut self.state {
            s.cards.remove(i);
        }
        Ok(())
    }

    /// What stands in the way of buying `shelf`.
    pub fn shelf_refusal(&self, c: &Content, shelf: &Shelf) -> Option<Refusal> {
        let vestige = c.cards.get(shelf.card).kind.is_vestige();
        if vestige && self.vestiges_len(c) >= c.rules.deck.vestiges_max {
            return Some(Refusal::VestigesFull);
        }
        (self.shards < shelf.price).then_some(Refusal::Shards)
    }

    /// Buys the piece of gear on sale.
    pub fn buy_gear(&mut self, c: &Content) -> Result<(), String> {
        let (id, price) = self.stock()?.gear.clone().ok_or("no gear on sale")?;
        self.pay(price)?;
        self.gain_gear(c, &id);
        if let RunState::Shop(s) = &mut self.state {
            s.gear = None;
        }
        Ok(())
    }

    /// Buys the relic on sale.
    pub fn buy_relic(&mut self) -> Result<(), String> {
        let (id, price) = self.stock()?.relic.clone().ok_or("no relic on sale")?;
        self.pay(price)?;
        self.relics.push(id);
        if let RunState::Shop(s) = &mut self.state {
            s.relic = None;
        }
        Ok(())
    }

    /// Pays `removal_price` to remove `card` (one of `removable`) from the deck for the rest of the run.
    pub fn buy_removal(&mut self, c: &Content, card: CardId) -> Result<(), String> {
        self.stock()?;
        if !self.removable(c).contains(&card) {
            return Err(format!("card {card} can't be removed"));
        }
        let free = self.free_removal(c);
        let price = self.removal_price(c);
        self.pay(price)?;
        self.remove_card(c, card)?;
        // A free one doesn't raise the next price.
        if free {
            self.use_free_removal();
        } else {
            self.removals_paid += 1;
        }
        Ok(())
    }

    /// Leaves the Reminder: back to the map.
    pub fn leave_reminder(&mut self) -> Result<(), String> {
        self.stock()?;
        self.state = RunState::Map;
        Ok(())
    }
}

/// A card's price from its rarity (a Unique card, never on sale, counts as Rare).
fn card_price(c: &Content, card: CardId) -> u32 {
    let (common, uncommon, rare) = c.rules.shop.card_price;
    match c.cards.get(card).rarity {
        Rarity::Common => common,
        Rarity::Uncommon => uncommon,
        Rarity::Rare | Rarity::Unique => rare,
    }
}
