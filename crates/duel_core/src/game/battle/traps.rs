//! Traps: when they can be activated (activating and resolving them: `chain/traps.rs`).

use crate::card::{Action, CardId, Effect, Trigger};
use crate::game::{Game, Who};

impl Game {
    /// True if `w`'s set trap in zone `s` can answer `trigger` now (`target`: the attacked monster).
    pub(in crate::game) fn trap_usable(
        &self,
        w: Who,
        s: usize,
        trigger: Trigger,
        target: Option<usize>,
    ) -> bool {
        let Some(st) = &self.side(w).spell_traps[s] else {
            return false;
        };
        if !st.face_down || st.set_half_turn == self.half_turn || self.spent(w, st.card) {
            return false;
        }
        self.trap_effect(w, st.card, trigger, target).is_some()
    }

    /// The effect of `w`'s trap `c` that answers `trigger`: the first one it can pay for and that would do something.
    pub(in crate::game) fn trap_effect(
        &self,
        w: Who,
        c: CardId,
        trigger: Trigger,
        target: Option<usize>,
    ) -> Option<&Effect> {
        let effects = self.card(c).effects.iter();
        effects
            .filter(|e| e.trigger == trigger)
            .filter(|e| {
                e.cost
                    .as_ref()
                    .is_none_or(|c| self.cost_payable(w, c, None))
            })
            .find(|e| self.trap_does(w, e, target))
    }

    /// Whether `e` would do something as an answer aimed at the monster in `target`.
    fn trap_does(&self, w: Who, e: &Effect, target: Option<usize>) -> bool {
        match &e.action {
            Action::EvadeAndTagOut => target.is_some(),
            // Its target is the summoned monster: under an attack it would be the defender's own.
            Action::CannotAttackThisTurn | Action::HoldSummoned => {
                e.trigger == Trigger::WhenOpponentSpecialSummons && target.is_some()
            }
            Action::DestroyNegated => false,
            // Alone it answers an attack: destroying the attacker ends it.
            Action::DestroyAttacker => self.life_allows(w, e),
            Action::HalveAttackerAtk => self
                .attacking
                .is_some_and(|(aw, az)| aw == w.other() && self.side(aw).monsters[az].is_some()),
            Action::NegateAttack
            | Action::NegateEffect
            | Action::Burn(_)
            | Action::BurnHalfDestroyedAtk
            | Action::ReflectAttack => true,
            // Yours aim at a card you pick: usable while there is one.
            Action::DestroyCards { .. } | Action::ReturnToHand { .. } if !self.piloted(w) => {
                self.targets(w, &e.action).is_some_and(|t| !t.is_empty())
            }
            Action::DestroyCards { zones, .. } | Action::ReturnToHand { zones } => {
                !self.hits(w, None, *zones, 1).is_empty()
            }
            Action::CannotAttackNextTurn | Action::HalveOpponentAtk => {
                self.strongest(w.other()).is_some()
            }
            // The monster whose effect it answers: still there, its effects not negated already.
            Action::NegateMonster => target.is_some_and(|z| {
                let m = self.side(w.other()).monsters[z].as_ref();
                m.is_some_and(|m| m.acts())
            }),
            // Its levels must be on the field, or the trap would fire for nothing.
            Action::Accord => self.any_accord_possible(w),
            _ => false,
        }
    }
}
