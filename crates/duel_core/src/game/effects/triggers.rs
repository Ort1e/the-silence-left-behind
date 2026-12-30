//! Trigger effects and turn-start burns.

use crate::card::{Action, CardId, Trigger};
use crate::game::{Game, Resolution, Source, Who};
use crate::game::{LogEntry, Note};

impl Game {
    /// Resolves the `t` effects of `r`'s card (its actions become `r.rest`).
    pub(in crate::game) fn resolve_trigger(&mut self, t: Trigger, r: Resolution) {
        let Some(c) = r.card else { return };
        let effects = self.card(c).effects.iter();
        let actions: Vec<Action> = effects
            .filter(|e| e.trigger == t && self.life_allows(r.who, e))
            .map(|e| e.action.clone())
            .collect();
        if !actions.is_empty() {
            self.resolve_actions(r.then(actions));
        }
    }

    /// A trigger of a piloted monster waits for the chain to end, if it would do something.
    pub(in crate::game) fn pool_trigger(&mut self, w: Who, card: CardId, t: Trigger, zone: usize) {
        if !self.spent(w, card) && !self.only_wasted(w, card, t) && self.effect_payable(w, card, t)
        {
            self.queue_trigger(w, card, t, Some(zone));
        }
    }

    /// `OnAllySummoned` or `OnAllyDestroyed`: the other face-up monsters of `w` than the one that was in `zone`, each once per turn.
    pub(in crate::game) fn ally_triggers(&mut self, w: Who, zone: usize, trigger: Trigger) {
        for z in (0..self.rules.zones).filter(|&z| z != zone) {
            let Some(m) = self.side(w).monsters[z].as_ref().filter(|m| m.acts()) else {
                continue;
            };
            let c = m.card;
            let has = self.card(c).effects.iter().any(|e| e.trigger == trigger);
            if !has || self.limit_reached(w, c, |e| e.trigger == trigger) || self.outcome.is_some()
            {
                continue;
            }
            if self.only_wasted(w, c, trigger) || !self.effect_payable(w, c, trigger) {
                continue;
            }
            self.mark_used(w, c, |e| e.trigger == trigger);
            self.pool_trigger(w, c, trigger, z);
        }
    }

    /// Start of `w`'s turn: each face-up card of `w` with `BurnEachTurn` deals its damage.
    pub(in crate::game) fn turn_start_burns(&mut self, w: Who) {
        let burns: Vec<(CardId, i32)> = self
            .active_effects(w)
            .filter_map(|(src, e)| match e.action {
                Action::BurnEachTurn(v) => Some((src.card(), v)),
                _ => None,
            })
            .collect();
        for (c, v) in burns {
            if self.outcome.is_none() {
                crate::used::applied(&self.reg, c, &Action::BurnEachTurn(v));
                self.note(LogEntry::About {
                    card: c,
                    note: Note::Burns,
                });
                self.damage(w.other(), v);
            }
        }
    }

    /// The face-up cards of `w` with an effect of trigger `t`, each name once, with its zone (a monster's only).
    pub(super) fn cards_in_force_with(&self, w: Who, t: Trigger) -> Vec<(CardId, Option<usize>)> {
        let mut found: Vec<(CardId, Option<usize>)> = Vec::new();
        for (src, e) in self.active_effects(w) {
            let zone = match src {
                Source::Monster(z, _) => Some(z),
                _ => None,
            };
            if e.trigger == t && !found.iter().any(|&(c, _)| c == src.card()) {
                found.push((src.card(), zone));
            }
        }
        found
    }

    /// Start of a piloted `w`'s turn: each face-up card of `w` with an `AtTurnStart` effect: it waits for a chain, once a card.
    pub(in crate::game) fn turn_start_effects(&mut self, w: Who) {
        if !self.piloted(w) {
            return;
        }
        let t = Trigger::AtTurnStart;
        for (c, zone) in self.cards_in_force_with(w, t) {
            if self.outcome.is_none() {
                self.queue_trigger(w, c, t, zone);
            }
        }
    }
}
