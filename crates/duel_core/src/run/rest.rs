//! Rest sites (docs/design/biome-deep-forest.md, "Campfire"): no fight, starting life back or a card swapped.

use super::{Gain, NodeKind, NodeRef, Run, RunState};
use crate::card::CardId;
use crate::content::Content;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestStep {
    /// `Run::rest` or `Run::prepare`.
    Choose,
    /// Pick a card of the deck to swap (`Run::swappable`): `Run::rest_card`, or `Run::rest_back`.
    Swap,
    /// The cards offered in place of `out`: `Run::rest_swap` takes one, or `Run::rest_back`.
    Offer { out: CardId, cards: Vec<CardId> },
    /// Over, with what it gave: `Run::leave_rest`.
    Done(Gain),
}

impl Run {
    /// Goes to the rest site `node`. Then `rest` or `prepare`.
    pub fn open_rest(&mut self, node: NodeRef) -> Result<(), String> {
        if !self.choices().contains(&node) {
            return Err(format!("node {node:?} can't be reached from here"));
        }
        if self.map.node(node).map(|n| n.kind) != Some(NodeKind::Rest) {
            return Err(format!("node {node:?} isn't a rest site"));
        }
        self.scope(node);
        self.go_to(node);
        self.state = RunState::Rest(RestStep::Choose);
        Ok(())
    }

    /// The starting life that resting gives: `rules.life.rest_percent` of the maximum, never above it.
    pub fn rest_heal(&self, c: &Content) -> i32 {
        let max = c.rules.player_life_points;
        let lost = (max - self.start_life).max(0);
        (max * c.rules.life.rest_percent as i32 / 100).min(lost)
    }

    /// Takes the life. Then `leave_rest`.
    pub fn rest(&mut self, c: &Content) -> Result<(), String> {
        self.at_rest(&RestStep::Choose)?;
        let healed = self.rest_heal(c);
        self.start_life += healed;
        self.state = RunState::Rest(RestStep::Done(Gain::Life(healed)));
        Ok(())
    }

    /// Takes the card swap. Then `rest_card`, or `rest_back`.
    pub fn prepare(&mut self, c: &Content) -> Result<(), String> {
        self.at_rest(&RestStep::Choose)?;
        if self.swappable(c).is_empty() {
            return Err("no card can be swapped".to_owned());
        }
        self.state = RunState::Rest(RestStep::Swap);
        Ok(())
    }

    /// Picks `card` to give up: the offer to take one from is drawn now. Then `rest_swap`, or `rest_back`.
    pub fn rest_card(&mut self, c: &Content, card: CardId) -> Result<(), String> {
        self.at_rest(&RestStep::Swap)?;
        if !self.swappable(c).contains(&card) {
            return Err(format!("card {card} can't be swapped"));
        }
        let cards = self.swap_offer(c, card);
        self.state = RunState::Rest(RestStep::Offer { out: card, cards });
        Ok(())
    }

    /// Swaps the card for the one in `slot` of the offer. Then `leave_rest`.
    pub fn rest_swap(&mut self, c: &Content, slot: usize) -> Result<(), String> {
        let RunState::Rest(RestStep::Offer { out, cards }) = &self.state else {
            return Err("no swap on offer".to_owned());
        };
        let (from, to) = (
            *out,
            *cards.get(slot).ok_or(format!("no card in slot {slot}"))?,
        );
        self.remove_card(c, from)?;
        self.cards.push(c.cards.get(to).id.clone());
        self.state = RunState::Rest(RestStep::Done(Gain::Swapped { from, to }));
        Ok(())
    }

    /// Back: from the offer to the card list, from the card list to the choice.
    pub fn rest_back(&mut self) -> Result<(), String> {
        let next = match &self.state {
            RunState::Rest(RestStep::Offer { .. }) => RestStep::Swap,
            RunState::Rest(RestStep::Swap) => RestStep::Choose,
            RunState::Rest(now) => return Err(format!("the rest site is at {now:?}")),
            _ => return Err("no rest site open".to_owned()),
        };
        self.state = RunState::Rest(next);
        Ok(())
    }

    /// Closes the rest screen: back to the map.
    pub fn leave_rest(&mut self) -> Result<(), String> {
        if !matches!(self.state, RunState::Rest(RestStep::Done(_))) {
            return Err("the rest site isn't over".to_owned());
        }
        self.state = RunState::Map;
        Ok(())
    }

    fn at_rest(&self, step: &RestStep) -> Result<(), String> {
        match &self.state {
            RunState::Rest(now) if now == step => Ok(()),
            RunState::Rest(now) => Err(format!("the rest site is at {now:?}")),
            _ => Err("no rest site open".to_owned()),
        }
    }
}
