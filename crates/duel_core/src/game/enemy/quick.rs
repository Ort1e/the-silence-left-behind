//! A piloted side's Quick effects: in its main phase, and in answer in the other side's turn, by itself like its traps.

use crate::card::{Action, CardId, Effect, Trigger};
use crate::game::{Decider, Game, QueuedStep, Resolution, Spot, Target, Who, Zone};
use crate::game::{Deed, LogEntry};

impl Game {
    /// The zone and card of `w`'s first face-up monster, in zone order, whose Quick effect it would use now.
    fn quick_monster(&self, w: Who) -> Option<(usize, CardId)> {
        (0..self.rules.zones).find_map(|z| {
            let m = self.side(w).monsters[z].as_ref().filter(|m| !m.face_down)?;
            self.quick_usable(w, m.card).then_some((z, m.card))
        })
    }

    /// Not spent, not used this turn if once per turn, its cost payable, not wasted, and each of its actions that hits
    /// a card has one to hit.
    fn quick_usable(&self, w: Who, c: CardId) -> bool {
        let quick: Vec<&Effect> = self
            .card(c)
            .effects
            .iter()
            .filter(|e| e.trigger == Trigger::Quick)
            .collect();
        let spent_today = &self.side(w).used_once_per_turn;
        let shared_used = || {
            spent_today.iter().any(|&u| {
                self.card(u)
                    .effects
                    .iter()
                    .any(|x| x.trigger == Trigger::Quick && x.shared_answer)
            })
        };
        let used = |e: &&Effect| {
            e.once_per_turn && (spent_today.contains(&c) || (e.shared_answer && shared_used()))
        };
        !quick.is_empty()
            && !quick.iter().any(used)
            && !self.spent(w, c)
            && self.effect_payable(w, c, Trigger::Quick)
            && !self.only_wasted(w, c, Trigger::Quick)
            && quick.iter().all(|e| match &e.action {
                Action::DestroyCards { zones, .. }
                | Action::BanishCards { zones }
                | Action::ReturnToHand { zones } => !self.hits(w, None, *zones, 1).is_empty(),
                _ => true,
            })
    }

    /// The card of `w`'s banished cards whose `BanishedQuick` effect it would use now.
    fn banished_quick(&self, w: Who) -> Option<CardId> {
        self.side(w)
            .banished
            .iter()
            .copied()
            .find(|&c| self.banished_quick_usable(w, c))
    }

    /// Not spent, not used this turn if once per turn, its cost payable, not wasted: the usability of a field Quick
    /// effect, for a `BanishedQuick` effect of a card in the banished cards (no shared answer, no targeted action).
    fn banished_quick_usable(&self, w: Who, c: CardId) -> bool {
        let quick: Vec<&Effect> = self
            .card(c)
            .effects
            .iter()
            .filter(|e| e.trigger == Trigger::BanishedQuick)
            .collect();
        let spent_today = &self.side(w).used_once_per_turn;
        !quick.is_empty()
            && !self.banished_effect_locked(w, c, Trigger::BanishedQuick)
            && !quick
                .iter()
                .any(|e| e.once_per_turn && spent_today.contains(&c))
            && !self.spent(w, c)
            && self.effect_payable(w, c, Trigger::BanishedQuick)
            && !self.only_wasted(w, c, Trigger::BanishedQuick)
    }

    /// Notes the turn's use of a once-per-turn effect of `t`.
    fn mark_quick_used(&mut self, w: Who, c: CardId, t: Trigger) {
        let once = self.card(c).effects.iter();
        if once.filter(|e| e.trigger == t).any(|e| e.once_per_turn) {
            self.side_mut(w).used_once_per_turn.push(c);
        }
    }

    /// In the other side's turn, a piloted side answers an attack, a monster effect or a special summon by itself with
    /// its first usable Quick effect (after its traps), aimed at the opponent's monster in `about` when it can hit it.
    /// No window opens on it. True if one was used.
    pub(in crate::game) fn quick_response(&mut self, w: Who, about: Option<usize>) -> bool {
        if self.outcome.is_some() || self.ai(w).active {
            return false;
        }
        if let Some((z, c)) = self.quick_monster(w) {
            self.mark_quick_used(w, c, Trigger::Quick);
            self.focus = Some((w, Zone::Monster(z)));
            self.emit_activated(w, c, Spot::Monster(z));
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::ActivateEffect,
                card: c,
            });
            let aim = about.map(Target::EnemyMonster);
            let r = Resolution::new(w, Some(c), aim, Some(z));
            self.pay_effect_cost(Decider::Pilot, Trigger::Quick, &r);
            self.resolve_trigger(Trigger::Quick, r);
            return true;
        }
        // A card of the banished cards answers too (`BanishedQuick`: the Pit's herald comes back and Accords).
        let Some(c) = self.banished_quick(w) else {
            return false;
        };
        self.mark_quick_used(w, c, Trigger::BanishedQuick);
        if let Some(spot) = self.spot_of(w, c, None) {
            self.emit_activated(w, c, spot);
        }
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::ActivateEffect,
            card: c,
        });
        let aim = about.map(Target::EnemyMonster);
        let r = Resolution::new(w, Some(c), aim, None);
        self.pay_effect_cost(Decider::Pilot, Trigger::BanishedQuick, &r);
        self.resolve_trigger(Trigger::BanishedQuick, r);
        true
    }

    /// In its main phase, before the attacks: a usable Quick effect waits in the queue like its other monster effects,
    /// so the opponent can answer it.
    pub(in crate::game) fn pool_quick(&mut self, w: Who) {
        if let Some((z, c)) = self.quick_monster(w) {
            self.mark_quick_used(w, c, Trigger::Quick);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::ActivateEffect,
                card: c,
            });
            self.queue.steps.push_front(QueuedStep::Effect {
                who: w,
                card: c,
                trigger: Trigger::Quick,
                zone: Some(z),
            });
            return;
        }
        // A card of the banished cards (`BanishedQuick`) waits in the queue the same way, so the opponent can answer.
        let Some(c) = self.banished_quick(w) else {
            return;
        };
        self.mark_quick_used(w, c, Trigger::BanishedQuick);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::ActivateEffect,
            card: c,
        });
        self.queue.steps.push_front(QueuedStep::Effect {
            who: w,
            card: c,
            trigger: Trigger::BanishedQuick,
            zone: None,
        });
    }
}
