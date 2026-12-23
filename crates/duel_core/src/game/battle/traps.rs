//! Traps: when they can be activated, and activating them.

use crate::card::{Action, CardId, Cost, Effect, Trigger};
use crate::game::{Game, Pile, Resolution, Spot, Target, TrapCall, Who, Zone};
use crate::game::{LogEntry, Note};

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
        self.card(st.card)
            .effects
            .iter()
            .filter(|e| e.trigger == trigger)
            .filter(|e| {
                e.cost
                    .as_ref()
                    .is_none_or(|c| self.cost_payable(w, c, None))
            })
            .any(|e| match &e.action {
                Action::EvadeAndTagOut => target.is_some(),
                // Its target is the summoned monster: under an attack it would be the defender's own.
                Action::CannotAttackThisTurn | Action::HoldSummoned => {
                    trigger == Trigger::WhenOpponentSpecialSummons && target.is_some()
                }
                Action::DestroyNegated => false,
                // Alone it answers an attack: destroying the attacker ends it.
                Action::DestroyAttacker => self.life_allows(w, e),
                Action::HalveAttackerAtk => self.attacking.is_some_and(|(aw, az)| {
                    aw == w.other() && self.side(aw).monsters[az].is_some()
                }),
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
                    self.side(w.other()).has_monsters()
                }
                // Its levels must be on the field, or the trap would fire for nothing.
                Action::Accord => self.any_accord_possible(w),
                _ => false,
            })
    }

    /// Activates `w`'s set trap in zone `s` (check `trap_usable` first). Returns (negated, protected):
    /// negated = the attack or effect doesn't happen; protected = no damage and no destruction.
    pub(in crate::game) fn activate_trap(&mut self, call: TrapCall) -> (bool, bool) {
        let TrapCall {
            who: w,
            zone: s,
            trigger,
            target,
            choice,
        } = call;
        let Some(card) = self.side(w).spell_traps[s].as_ref().map(|st| st.card) else {
            return (false, false);
        };
        let t = Sprung {
            w,
            s,
            card,
            trigger,
            target,
            choice,
        };
        let effects = self.card(card).effects.clone();
        for e in effects.iter().filter(|e| e.trigger == trigger) {
            let cost = e.cost.as_ref();
            if cost.is_some_and(|c| !self.cost_payable(w, c, None)) {
                continue;
            }
            crate::used::applied(&self.reg, card, &e.action);
            let result = match &e.action {
                Action::NegateAttack => self.trap_negate_attack(t, &effects, cost),
                // Alone: destroying the attacker cancels its attack (`attack_changed`), no negation needed.
                Action::DestroyAttacker => {
                    if !self.life_allows(w, e) {
                        continue;
                    }
                    self.announce_trap(t, cost, true);
                    if let Some((aw, az)) = self.attacking {
                        self.destroy_zone(aw, Zone::Monster(az));
                    }
                    (true, false)
                }
                Action::EvadeAndTagOut if target.is_some() => {
                    self.announce_trap(t, cost, false);
                    (false, true)
                }
                Action::NegateEffect => self.trap_negate_effect(t, &effects, cost),
                Action::ReflectAttack => self.trap_reflect(t, cost),
                Action::Burn(_)
                | Action::BurnHalfDestroyedAtk
                | Action::DestroyCards { .. }
                | Action::ReturnToHand { .. }
                | Action::CannotAttackNextTurn
                | Action::HalveOpponentAtk
                | Action::Accord => {
                    self.announce_trap(t, cost, false);
                    let a = e.action.clone();
                    self.resolve_action(&Resolution::new(w, Some(card), choice, None), &a);
                    (false, false)
                }
                Action::HoldSummoned => {
                    self.announce_trap(t, cost, false);
                    if let Some(t) = target {
                        self.hold(w.other(), t, true, 1);
                    }
                    (false, false)
                }
                Action::HalveAttackerAtk => {
                    self.announce_trap(t, cost, false);
                    if let Some((aw, az)) = self.attacking {
                        self.halve_atk(aw, az);
                    }
                    (false, false)
                }
                Action::CannotAttackThisTurn => self.trap_stop_summoned(t, cost),
                _ => continue,
            };
            self.focus = Some((w, Zone::SpellTrap(s)));
            if self.remove_spell_trap(w, s, Pile::Graveyard).is_none() {
                // Its own effect's answers already removed it: it goes to the graveyard again.
                self.land(w, card, Spot::Outside, Pile::Graveyard);
            }
            self.mark_once_per_fight(w, card);
            return result;
        }
        (false, false)
    }

    /// `NegateAttack`, with the attacker destroyed too if the trap also has `DestroyAttacker` (and the LP for it).
    fn trap_negate_attack(
        &mut self,
        t: Sprung,
        effects: &[Effect],
        cost: Option<&Cost>,
    ) -> (bool, bool) {
        let Sprung {
            w, card, trigger, ..
        } = t;
        let destroys = effects.iter().any(|x| {
            x.trigger == trigger
                && matches!(x.action, Action::DestroyAttacker)
                && self.life_allows(w, x)
        });
        self.announce_trap(t, cost, true);
        if destroys && let Some((aw, az)) = self.attacking {
            crate::used::applied(&self.reg, card, &Action::DestroyAttacker);
            self.destroy_zone(aw, Zone::Monster(az));
        }
        (true, false)
    }

    /// `NegateEffect`: the trap's other effects of this trigger come with the negation (Swell also destroys).
    fn trap_negate_effect(
        &mut self,
        t: Sprung,
        effects: &[Effect],
        cost: Option<&Cost>,
    ) -> (bool, bool) {
        let Sprung {
            w,
            card,
            trigger,
            target,
            choice,
            ..
        } = t;
        self.announce_trap(t, cost, false);
        let rest: Vec<Action> = effects
            .iter()
            .filter(|x| x.trigger == trigger && !matches!(x.action, Action::NegateEffect))
            .map(|x| x.action.clone())
            .collect();
        for a in rest {
            match (&a, target) {
                // The monster whose effect it was, if it is still there.
                (Action::DestroyNegated, Some(z)) => {
                    crate::used::applied(&self.reg, card, &a);
                    self.destroy_zone(w.other(), Zone::Monster(z));
                }
                (Action::DestroyNegated, None) => {}
                _ => self.resolve_action(&Resolution::new(w, Some(card), choice, None), &a),
            }
        }
        (true, false)
    }

    /// `CannotAttackThisTurn`: the special summoned monster (`t.target`) can't attack this turn.
    fn trap_stop_summoned(&mut self, t: Sprung, cost: Option<&Cost>) -> (bool, bool) {
        let Sprung { w, target, .. } = t;
        self.announce_trap(t, cost, false);
        if let Some(t) = target
            && let Some(m) = self.side_mut(w.other()).monsters[t].as_mut()
        {
            m.cannot_attack = true;
            let c = m.card;
            self.note(LogEntry::About {
                card: c,
                note: Note::CannotAttackThisTurn,
            });
        }
        (false, false)
    }

    /// `ReflectAttack`: the attacker's ATK is dealt to its own side.
    fn trap_reflect(&mut self, t: Sprung, cost: Option<&Cost>) -> (bool, bool) {
        self.announce_trap(t, cost, true);
        if let Some((aw, az)) = self.attacking
            && self.side(aw).monsters[az].is_some()
        {
            let a = self.atk(aw, az);
            self.damage(aw, a);
        }
        (true, false)
    }

    /// Declares the trap, pays its effect's cost, then says it if it negates the attack.
    fn announce_trap(&mut self, t: Sprung, cost: Option<&Cost>, negates_attack: bool) {
        let Sprung { w, s, card, .. } = t;
        self.emit_activated(w, card, Spot::SpellTrap(s));
        self.note(LogEntry::Trap {
            who: w,
            card,
            negates_attack: cost.is_none() && negates_attack,
        });
        self.same_spot(w, s, card);
        if let Some(c) = cost {
            self.pay_cost(self.decider(w), w, c, None);
            if negates_attack {
                self.note(LogEntry::AttackNegated);
            }
        }
    }

    /// A piloted side's set traps answer by themselves: the first usable one fires.
    pub(in crate::game) fn trap_response(
        &mut self,
        w: Who,
        trigger: Trigger,
        target: Option<usize>,
    ) -> (bool, bool) {
        for s in 0..self.rules.zones {
            if self.trap_usable(w, s, trigger, target) {
                return self.activate_trap(TrapCall {
                    who: w,
                    zone: s,
                    trigger,
                    target,
                    choice: None,
                });
            }
        }
        (false, false)
    }
}

/// The trap being activated: whose (`w`), its zone (`s`) and card, the `trigger` it answers, the attacked or
/// summoned monster (`target`) and your pick (`choice`).
#[derive(Clone, Copy)]
struct Sprung {
    w: Who,
    s: usize,
    card: CardId,
    trigger: Trigger,
    target: Option<usize>,
    choice: Option<Target>,
}
