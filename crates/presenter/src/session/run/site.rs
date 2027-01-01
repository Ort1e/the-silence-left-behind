//! Rest, event and chest screens.

use super::super::Session;
use duel_core::CardId;
use duel_core::run::{Choice, TrailStep};
use duel_core::run::{EventStep, RestStep, Run};

impl Session {
    /// Rest screen: back to the map.
    pub fn leave_rest(&mut self) {
        let _ = self.act(TrailStep::Do(Choice::LeaveRest));
    }

    /// Event screen: takes the choice `i` (it can end the run).
    pub fn choose_event(&mut self, i: usize) {
        self.flow.clear_card_pick();
        self.note_choice(i);
        let _ = self.act(TrailStep::Do(Choice::EventChoice(i)));
    }

    /// Rest screen: takes the life.
    pub fn rest(&mut self) {
        let _ = self.act(TrailStep::Do(Choice::Rest));
    }

    /// Rest screen: goes on to the card swap.
    pub fn prepare(&mut self) {
        self.flow.clear_card_pick();
        let _ = self.act(TrailStep::Do(Choice::Prepare));
    }

    /// Event, rest and Reminder screens: can this card be removed, or taken?
    pub fn card_offers(&self, card: CardId) -> bool {
        if self.flow.removing() {
            return self.can_remove_for_shards(card);
        }
        if let Some(RestStep::Offer { cards, .. }) = self.flow.rest_step() {
            return cards.contains(&card);
        }
        if let Some(EventStep::SwapOffer { cards, .. }) = self.flow.event_step() {
            return cards.contains(&card);
        }
        let swap = matches!(self.flow.rest_step(), Some(RestStep::Swap))
            || self.flow.event_step() == Some(&EventStep::Swap);
        if swap || self.flow.event_step() == Some(&EventStep::Remove) {
            let run = self.flow.run();
            let can = |r: &Run| match swap {
                true => r.swappable(&self.content),
                false => r.removable(&self.content),
            };
            return run.is_some_and(|r| can(r).contains(&card));
        }
        if self.flow.event_step() == Some(&EventStep::Copy) {
            let run = self.flow.run();
            return run.is_some_and(|r| r.copyable(&self.content).contains(&card));
        }
        matches!(self.flow.event_step(), Some(EventStep::Staple(offer) | EventStep::Rare(offer)) if offer.contains(&card))
    }

    /// Event and rest screens: picks or unpicks the card to remove or to take.
    pub fn pick_card(&mut self, card: CardId) {
        let picked = self.flow.card_pick() == Some(card);
        let pick = (!picked && self.card_offers(card)).then_some(card);
        self.flow.set_card_pick(pick);
    }

    /// Event and rest screens: removes or takes the picked card.
    pub fn take_card(&mut self) {
        let Some(choice) = self.flow.card_choice() else {
            return;
        };
        self.flow.clear_card_pick();
        self.flow.set_removing(false);
        let _ = self.act(TrailStep::Do(choice));
    }

    /// Event and rest screens: back from the card removal or swap (the offer to the list, the list to the choices).
    pub fn card_back(&mut self) {
        self.flow.clear_card_pick();
        // Nor did a look at the bag.
        if self.flow.selling() {
            self.flow.set_selling(false);
            return;
        }
        // Looking for a card to remove at the Reminder changed nothing in the run.
        if self.flow.removing() {
            self.flow.set_removing(false);
            return;
        }
        let _ = self.act(TrailStep::Back);
    }

    /// Event screen: back to the map, or to the card reward it gave.
    pub fn leave_event(&mut self) {
        let _ = self.act(TrailStep::Do(Choice::LeaveEvent));
    }

    /// Chest screen: keep the relic offered, back to the map.
    pub fn take_chest_relic(&mut self) {
        let _ = self.act(TrailStep::Do(Choice::TakeRelic));
    }

    /// Chest screen: refuse the relic offered (if any), back to the map.
    pub fn leave_chest(&mut self) {
        let _ = self.act(TrailStep::Do(Choice::LeaveChest));
    }
}
