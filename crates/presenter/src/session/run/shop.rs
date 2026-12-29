//! The Reminder's screen: pick something on the shelves and buy it, pay to remove a card, leave.
//! A shelf is a slot: the cards first, then the relic, the piece of gear and the pieces of the bag to sell.

use super::super::{Screen, Session};
use duel_core::CardId;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::{Refusal, RunState, ShopStock};

/// What a slot of the Reminder holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shelved {
    Card(usize),
    Relic,
    Gear,
    /// A piece of the bag, to sell.
    Spare(String),
}

impl Session {
    /// What `slot` holds, if anything.
    pub fn shelved(&self, slot: usize) -> Option<Shelved> {
        let (run, stock) = (self.flow.run()?, self.shop()?);
        let Some(mut rest) = slot.checked_sub(stock.cards.len()) else {
            return Some(Shelved::Card(slot));
        };
        for (there, what) in [
            (stock.relic.is_some(), Shelved::Relic),
            (stock.gear.is_some(), Shelved::Gear),
        ] {
            if there {
                if rest == 0 {
                    return Some(what);
                }
                rest -= 1;
            }
        }
        run.gear.bag.get(rest).cloned().map(Shelved::Spare)
    }

    fn shop(&self) -> Option<&ShopStock> {
        match &self.flow.run()?.state {
            RunState::Shop(stock) => Some(stock),
            _ => None,
        }
    }

    /// Picks or unpicks what is on this slot.
    pub fn pick_shelf(&mut self, slot: usize) {
        match self.flow.picked().first() == Some(&slot) {
            true => self.flow.clear_picked(),
            false => self.flow.pick_upgrade(slot),
        }
    }

    /// What buying the slot costs; `None` for a piece to sell.
    pub(crate) fn shelf_price(&self, slot: usize) -> Option<u32> {
        let stock = self.shop()?;
        match self.shelved(slot)? {
            Shelved::Card(i) => Some(stock.cards.get(i)?.price),
            Shelved::Relic => Some(stock.relic.as_ref()?.1),
            Shelved::Gear => Some(stock.gear.as_ref()?.1),
            Shelved::Spare(_) => None,
        }
    }

    /// Why the slot can't be bought; `None` if it can, or if nothing is to be paid for it.
    pub fn shelf_refusal(&self, slot: usize) -> Option<Refusal> {
        let (run, stock) = (self.flow.run()?, self.shop()?);
        if let Some(Shelved::Card(i)) = self.shelved(slot) {
            return run.shelf_refusal(&self.content, stock.cards.get(i)?);
        }
        let price = self.shelf_price(slot)?;
        (run.shards < price).then_some(Refusal::Shards)
    }

    /// Is something picked that can be bought or sold?
    pub fn can_buy(&self) -> bool {
        let Some(&slot) = self.flow.picked().first() else {
            return false;
        };
        self.shelved(slot).is_some() && self.shelf_refusal(slot).is_none()
    }

    /// Buys or sells what is picked.
    pub fn buy(&mut self) {
        let Some(&slot) = self.flow.picked().first() else {
            return;
        };
        match self.shelved(slot) {
            Some(Shelved::Card(i)) => self.buy_slot(i),
            Some(Shelved::Relic) => self.buy_relic(),
            Some(Shelved::Gear) => self.buy_gear(),
            Some(Shelved::Spare(id)) => self.purchase(Choice::SellGear(id)),
            None => {}
        }
    }

    pub(in crate::session) fn buy_slot(&mut self, slot: usize) {
        self.purchase(Choice::BuyCard(slot));
    }

    pub(in crate::session) fn buy_relic(&mut self) {
        self.purchase(Choice::BuyRelic);
    }

    pub(in crate::session) fn buy_gear(&mut self) {
        self.purchase(Choice::BuyGear);
    }

    fn purchase(&mut self, choice: Choice) {
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        match choice.apply(&self.content, run) {
            Ok(_) => {
                self.flow.clear_picked();
                self.trace(TrailStep::Do(choice));
                self.see_run();
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Can the card removal be paid, with a card to remove?
    pub fn can_open_removal(&self) -> bool {
        let Some(run) = self.flow.run() else {
            return false;
        };
        self.shop().is_some()
            && !self.flow.removing()
            && run.shards >= run.removal_price(&self.content)
            && run.removable(&self.content).into_iter().next().is_some()
    }

    pub(in crate::session) fn can_remove_for_shards(&self, card: CardId) -> bool {
        self.flow
            .run()
            .is_some_and(|r| r.removable(&self.content).into_iter().any(|c| c == card))
    }

    /// Has the bag something to sell, or is it on screen?
    pub fn can_open_bag(&self) -> bool {
        let bag = self.flow.run().is_some_and(|r| !r.gear.bag.is_empty());
        self.shop().is_some() && !self.flow.removing() && (bag || self.flow.selling())
    }

    /// Shows the pieces of the bag to sell, or the shelves again.
    pub fn toggle_bag(&mut self) {
        if self.can_open_bag() {
            let selling = self.flow.selling();
            self.flow.set_selling(!selling);
        }
    }

    /// Shows the deck, to pick the card to remove.
    pub fn open_removal(&mut self) {
        if self.can_open_removal() {
            self.flow.forget_picks();
            self.flow.set_removing(true);
        }
    }

    pub fn leave_shop(&mut self) {
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        match run.leave_reminder() {
            Ok(()) => {
                self.flow.forget_picks();
                self.trace(TrailStep::Do(Choice::LeaveReminder));
                self.screen = Screen::Map;
                self.keep_run();
            }
            Err(e) => self.error = Some(e),
        }
    }
}
