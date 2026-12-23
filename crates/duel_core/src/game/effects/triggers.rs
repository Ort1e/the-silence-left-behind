//! Trigger effects and turn-start burns.

use crate::card::{Action, CardId, Effect, Trigger};
use crate::game::{Decider, Game, GameEvent, QueuedStep, Resolution, Source, Spot, Who};
use crate::game::{LogEntry, Note};

impl Game {
    /// Resolves the `t` effects of `r`'s card (its actions become `r.rest`), unless the opponent answers them first.
    pub(in crate::game) fn resolve_trigger(&mut self, t: Trigger, r: Resolution) {
        let (w, zone) = (r.who, r.zone);
        let Some(c) = r.card else { return };
        if self.spent(w, c) {
            return;
        }
        let effects: Vec<Effect> = self
            .card(c)
            .effects
            .iter()
            .filter(|e| e.trigger == t && self.life_allows(w, e))
            .cloned()
            .collect();
        if effects.is_empty() {
            return;
        }
        if effects.iter().any(|e| e.once_per_fight) {
            self.side_mut(w).used_once_per_fight.push(c);
        }
        // The enemy's set traps answer your monster's effect at once, before it resolves (not a spell, a trap or a
        // power). Example: Ironwheel negates it (`triggers/a_trap_answers_the_trigger_not_the_summon`).
        if self.piloted(w.other())
            && self.card(c).kind.is_monster()
            && matches!(
                t,
                Trigger::OnSummon
                    | Trigger::OnEmerge
                    | Trigger::OnAllySummoned
                    | Trigger::OnAllyDestroyed
                    | Trigger::OnBanished
                    | Trigger::BanishFromGraveyard
                    | Trigger::Ignition
                    | Trigger::Quick
            )
        {
            let (negated, _) = self.trap_response(w.other(), Trigger::WhenEnemyMonsterEffect, zone);
            if negated {
                self.emit(GameEvent::Negated { card: c, by: None });
                self.note(LogEntry::About {
                    card: c,
                    note: Note::EffectNegated,
                });
                return;
            }
            // Then their Quick effect, aimed at the monster; if it leaves, its effect no longer happens.
            if self.quick_response(w.other(), zone) && zone.is_some() && !self.still_at(w, c, zone)
            {
                self.note(LogEntry::NoLongerHappens);
                return;
            }
        }
        let actions: Vec<Action> = effects.into_iter().map(|e| e.action).collect();
        self.resolve_actions(r.then(actions));
    }

    /// A trigger of a piloted monster. It waits in the queue during its side's turn, so the opponent can answer it; else it
    /// resolves at once, like an enemy trap.
    pub(in crate::game) fn pool_trigger(
        &mut self,
        w: Who,
        card: CardId,
        trigger: Trigger,
        zone: usize,
    ) {
        if !self.card(card).effects.iter().any(|e| e.trigger == trigger)
            || self.spent(w, card)
            || self.only_wasted(w, card, trigger)
            || !self.effect_payable(w, card, trigger)
        {
            return;
        }
        if self.ai(w).active {
            self.queue.steps.push_front(QueuedStep::Effect {
                who: w,
                card,
                trigger,
                zone: Some(zone),
            });
        } else {
            self.emit_activated(w, card, Spot::Monster(zone));
            let r = Resolution::new(w, Some(card), None, None);
            self.pay_effect_cost(Decider::Pilot, trigger, &r);
            self.resolve_pool_effect(w, card, trigger, Some(zone));
        }
    }

    /// `OnAllySummoned` or `OnAllyDestroyed`: the other face-up monsters of `w` than the one that was in `zone`, each once per turn.
    pub(in crate::game) fn ally_triggers(&mut self, w: Who, zone: usize, trigger: Trigger) {
        for z in (0..self.rules.zones).filter(|&z| z != zone) {
            let Some(m) = self.side(w).monsters[z].as_ref().filter(|m| !m.face_down) else {
                continue;
            };
            let c = m.card;
            let has = self.card(c).effects.iter().any(|e| e.trigger == trigger);
            if !has || self.side(w).used_once_per_turn.contains(&c) || self.outcome.is_some() {
                continue;
            }
            if self.only_wasted(w, c, trigger) || !self.effect_payable(w, c, trigger) {
                continue;
            }
            self.side_mut(w).used_once_per_turn.push(c);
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

    /// Start of a piloted `w`'s turn: each face-up card of `w` with an `AtTurnStart` effect resolves it, once a card.
    pub(in crate::game) fn turn_start_effects(&mut self, w: Who) {
        if !self.piloted(w) {
            return;
        }
        let t = Trigger::AtTurnStart;

        let mut cards: Vec<(CardId, Option<usize>)> = Vec::new();
        for (src, e) in self.active_effects(w) {
            let zone = match src {
                Source::Monster(z, _) => Some(z),
                _ => None,
            };
            if e.trigger == t && !cards.iter().any(|&(c, _)| c == src.card()) {
                cards.push((src.card(), zone));
            }
        }
        for (c, zone) in cards {
            if self.outcome.is_none() {
                self.resolve_trigger(t, Resolution::new(w, Some(c), None, zone));
            }
        }
    }
}
