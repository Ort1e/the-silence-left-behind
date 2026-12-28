//! Reward and upgrade screens, the deck.

use super::super::{Screen, Session};
use crate::view::deck_key;
use duel_core::CardId;
use duel_core::RunState;
use duel_core::mirror::{Choice, TrailStep};

impl Session {
    /// Reward screen: picks or unpicks an offer slot (at most `rules.reward.picks`).
    pub fn toggle_reward(&mut self, slot: usize) {
        let max = self.reward_picks();
        self.flow.toggle_picked(slot, max);
    }

    /// The run's deck, sorted (`deck_key`), and how many copies of each card.
    pub fn run_deck(&self) -> Vec<(CardId, usize)> {
        let Some(run) = self.flow.run() else {
            return vec![];
        };
        let mut cards = run.deck(&self.content);
        cards.sort_by_key(|&c| deck_key(&self.content.cards, c));
        let mut out: Vec<(CardId, usize)> = Vec::new();
        for c in cards {
            match out.last_mut() {
                Some((same, n)) if *same == c => *n += 1,
                _ => out.push((c, 1)),
            }
        }
        out
    }

    /// How many cards the reward screen can take: `rules.reward.picks`, or fewer if the offer is short.
    pub fn reward_picks(&self) -> usize {
        let offered = match self.flow.run().map(|r| &r.state) {
            Some(RunState::Reward(offer)) => offer.len(),
            _ => 0,
        };
        let run = self.flow.run();
        run.map_or(0, |r| r.reward_picks(&self.content))
            .min(offered)
    }

    pub fn take_rewards(&mut self) {
        let offer_snapshot = self.flow.run().and_then(|r| match &r.state {
            RunState::Reward(offer) => Some((
                r.run_floors_cleared(),
                offer
                    .iter()
                    .map(|&id| self.content.cards.get(id).id.clone())
                    .collect::<Vec<_>>(),
            )),
            _ => None,
        });
        match self.flow.take_reward(&self.content) {
            Some(Ok(taken)) => {
                if let Some((floor, offered)) = offer_snapshot {
                    let picked = taken
                        .iter()
                        .filter_map(|&i| offered.get(i).cloned())
                        .collect();
                    self.record_analytics_offer(floor, offered, picked);
                }
                self.trace(TrailStep::Do(Choice::Take(taken)));
                self.error = None;
                self.bout.end_game();
                self.screen = Screen::Map;
                self.see_run();
                self.keep_run();
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
    }

    /// Takes the upgrade picked: then the next biome, or the run is won.
    pub fn take_upgrade(&mut self) {
        match self.flow.take_upgrade(&self.content) {
            Some(Ok(slot)) => {
                self.trace(TrailStep::Do(Choice::Upgrade(slot)));
                self.error = None;
                self.show_run();
            }
            Some(Err(e)) => self.error = Some(e),
            None => {}
        }
    }
}
