//! The cards and relics the player has seen face up, for the collection (`Progress.seen`). Kept in the save
//! with its next write: never one write per card.

use super::Session;
use duel_core::game::{Spot, Who};
use duel_core::run::unlock::every_unlock;
use duel_core::run::{EventStep, Run, RunState};
use duel_core::{CardId, Content, GameEvent};

/// The card this event shows face up to the player, on either side.
pub(super) fn shown(e: &GameEvent) -> Vec<CardId> {
    match e {
        // The player knows their own cards wherever they go, set ones too, but not the deck's order.
        GameEvent::Moved { card, to, .. } if to.who == Who::Player => match to.spot {
            Spot::Deck | Spot::Outside => vec![],
            _ => vec![*card],
        },
        GameEvent::Moved {
            card,
            to,
            face_down: false,
            ..
        } => match to.spot {
            Spot::Monster(_)
            | Spot::SpellTrap(_)
            | Spot::Field
            | Spot::Graveyard(_)
            | Spot::Banished(_)
            | Spot::Played
            | Spot::Attached { .. } => vec![*card],
            _ => vec![],
        },
        GameEvent::TurnedUp { card, .. } => vec![*card],
        GameEvent::Activated { card, .. } => card.iter().copied().collect(),
        GameEvent::Attack {
            attacker, defender, ..
        } => std::iter::once(*attacker).chain(*defender).collect(),
        _ => vec![],
    }
}

/// What the run shows now: its deck, its relics, and what it offers.
fn shown_by(c: &Content, run: &Run) -> Vec<String> {
    let mut cards = run.deck(c);
    match &run.state {
        RunState::Reward(offer) | RunState::Upgrade(offer) => cards.extend(offer),
        RunState::Event(e) => {
            if let EventStep::Staple(offer)
            | EventStep::Rare(offer)
            | EventStep::SwapOffer { cards: offer, .. } = &e.step
            {
                cards.extend(offer);
            }
        }
        _ => {}
    }
    let mut ids: Vec<String> = cards.iter().map(|&x| c.cards.get(x).id.clone()).collect();
    ids.extend(run.relics.iter().cloned());
    if let RunState::Chest(Some(relic)) = &run.state {
        ids.push(relic.clone());
    }
    ids
}

impl Session {
    /// The cards of every starter deck: seen from the start, never written.
    pub fn starter_card(&self, id: &str) -> bool {
        let mut decks = self.content.archetypes.iter().map(|a| &a.starter);
        decks.any(|s| s.main.iter().chain(&s.extra).any(|(x, _)| x == id))
    }

    /// The starter relic of a class: owned from the first fight, so known from the start.
    pub fn starter_relic(&self, id: &str) -> bool {
        self.content
            .archetypes
            .iter()
            .any(|a| a.starter_relic == id)
    }

    /// Has the player seen this card (or relic) face up?
    pub fn seen(&self, id: &str) -> bool {
        self.starter_card(id)
            || self.starter_relic(id)
            || self.keeper.save.progress.seen.contains(id)
    }

    /// Dev builds: every card and relic seen, every flavor revealed, every power and Doctrine unlocked. Saved.
    pub fn unlock_everything(&mut self) {
        let c = &self.content;
        let cards = c
            .cards
            .cards
            .iter()
            .filter(|d| !d.draft)
            .map(|d| d.id.clone());
        let cards: Vec<String> = cards.collect();
        let relics = c.archetypes.iter().flat_map(|a| &a.relics).chain(&c.relics);
        let relics: Vec<String> = relics.map(|r| r.id.clone()).collect();
        let mut unlocks = self.keeper.save.progress.unlocked.clone();
        for a in &c.archetypes {
            for u in every_unlock(c, &a.id) {
                if !unlocks.contains(&u) {
                    unlocks.push(u);
                }
            }
        }
        let progress = &mut self.keeper.save.progress;
        progress.seen.extend(cards.iter().chain(&relics).cloned());
        for a in &c.archetypes {
            let binder = progress.binders.entry(a.id.clone()).or_default();
            binder.level = c.rules.ranks.levels;
            for piece in c.gear.iter().filter(|g| c.finds(&a.id, g)) {
                binder.pieces.entry(piece.id.clone()).or_default();
            }
        }
        progress.revealed.extend(cards);
        progress.unlocked = unlocks;
        self.keeper.write();
    }

    /// After each step of the run: what it shows is seen, its binder keeps what it recorded, and what it changed goes in the journal.
    pub(super) fn see_run(&mut self) {
        let Some(run) = self.flow.run() else { return };
        // The bot's run, watched, shows nothing to the collection.
        if !self.mirror.detached() && !run.cheated {
            let ids = shown_by(&self.content, run);
            let progress = &mut self.keeper.save.progress;
            progress.see(ids);
            let binder = progress.binders.entry(run.archetype.clone()).or_default();
            let had = binder.pieces.clone();
            if binder.keep(&self.content, run) {
                let new = binder.pieces.keys().filter(|id| !had.contains_key(*id));
                let new: Vec<String> = new.cloned().collect();
                let gear = &mut progress.fresh.gear;
                gear.entry(run.archetype.clone()).or_default().extend(new);
            }
        }
        self.note_run();
    }

    /// A save from before the collection: a revealed text was seen, and so was the saved run's deck.
    pub(super) fn see_saved(&mut self, saved: Option<&Run>) {
        let progress = &mut self.keeper.save.progress;
        progress.seen.extend(progress.revealed.iter().cloned());
        if let Some(run) = saved {
            progress.seen.extend(shown_by(&self.content, run));
        }
    }
}
