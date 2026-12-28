//! A piloted side's Quick effects: in its main phase, and as answers (`answer.rs`).

use crate::card::{Action, CardId, Effect, Trigger};
use crate::game::{Answered, Game, Resolution, Target, Who, Zone};
use crate::game::{Deed, LogEntry};

impl Game {
    /// The zone and card of `w`'s first face-up monster, in zone order, whose Quick effect it would use now.
    fn quick_monster(&self, w: Who) -> Option<(usize, CardId)> {
        (0..self.rules.zones).find_map(|z| {
            let m = self.side(w).monsters[z].as_ref().filter(|m| m.acts())?;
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

    /// `w` uses its first usable Quick effect, a field monster's, then one of a banished card (the Pit's herald comes back
    /// and Accords). `about`: the opponent's monster it aims at when it can hit it; `answers`: what it answers. False if
    /// it has none.
    pub(in crate::game) fn use_quick(
        &mut self,
        w: Who,
        about: Option<usize>,
        answers: Option<Answered>,
    ) -> bool {
        let field = self.quick_monster(w);
        let (c, trigger, zone) = if let Some((z, c)) = field {
            self.focus = Some((w, Zone::Monster(z)));
            (c, Trigger::Quick, Some(z))
        } else if let Some(c) = self.banished_quick(w) {
            (c, Trigger::BanishedQuick, None)
        } else {
            return false;
        };
        self.mark_quick_used(w, c, trigger);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::ActivateEffect,
            card: c,
        });
        let r = Resolution::new(w, Some(c), about.map(Target::EnemyMonster), zone);
        self.pilot_activates(trigger, r, answers);
        true
    }
}
