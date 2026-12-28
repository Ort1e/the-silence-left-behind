//! Traps as links: turned up and paid for when activated, their effect when they resolve.

use super::{Answered, ChainLink, LinkKind, Occasion, Opening};
use crate::card::{Action, CardId};
use crate::game::{Game, LogEntry, Note, Pile, Resolution, Spot, Target, Who, Zone};

impl Game {
    /// `w`'s set trap in `zone` answers `o`: it is turned up, its cost paid, and it is on the chain, aimed at `choice`
    /// if you picked a card.
    pub(in crate::game) fn activate_trap(
        &mut self,
        w: Who,
        zone: usize,
        o: Opening,
        choice: Option<Target>,
    ) {
        let Some(card) = self.side(w).spell_traps[zone].as_ref().map(|st| st.card) else {
            return;
        };
        let Some(e) = self.trap_effect(w, card, o.trigger, o.target).cloned() else {
            return;
        };
        if let Some(st) = self.side_mut(w).spell_traps[zone].as_mut() {
            st.face_down = false;
        }
        self.emit_activated(w, card, Spot::SpellTrap(zone));
        self.note(LogEntry::Trap { who: w, card });
        self.same_spot(w, zone, card);
        self.focus = Some((w, Zone::SpellTrap(zone)));
        if let Some(c) = &e.cost {
            self.pay_cost(self.decider(w), w, c, None);
        }
        self.mark_once_per_fight(w, card);
        let r = Resolution::new(w, Some(card), choice, None).then(vec![e.action]);
        self.add_link(ChainLink {
            answers: Some(o.answers),
            ..ChainLink::new(LinkKind::Trap(zone), o.trigger, r)
        });
    }

    /// The trap `link` resolves, then goes to the graveyard.
    pub(super) fn resolve_trap(&mut self, link: &ChainLink, zone: usize) {
        let r = &link.resolution;
        let (Some(card), Some(action)) = (r.card, r.rest.first()) else {
            return;
        };
        self.focus = Some((r.who, Zone::SpellTrap(zone)));
        crate::used::applied(&self.reg, card, action);
        self.recall(link.answers);
        self.trap_acts(link, card, action);
        self.discard_trap(r.who, zone, card);
    }

    /// The activated trap, or set quick-play spell, goes to the graveyard, if it is still on the field.
    pub(super) fn discard_trap(&mut self, w: Who, zone: usize, card: CardId) {
        let there = self.side(w).spell_traps[zone].as_ref();
        if there.is_some_and(|st| st.card == card && !st.face_down) {
            self.remove_spell_trap(w, zone, Pile::Graveyard);
        }
    }

    fn trap_acts(&mut self, link: &ChainLink, card: CardId, action: &Action) {
        let r = &link.resolution;
        let w = r.who;
        match action {
            Action::NegateAttack => {
                self.stop_attack();
                self.with_the_rest(link, card, |a| matches!(a, Action::DestroyAttacker));
            }
            Action::DestroyAttacker => {
                self.stop_attack();
                self.destroy_attacker();
            }
            Action::ReflectAttack => {
                self.stop_attack();
                if let Some((aw, az)) = self.attacker() {
                    let a = self.atk(aw, az);
                    self.damage(aw, a);
                }
            }
            Action::EvadeAndTagOut => {
                if let Some(held) = &mut self.queue.attack {
                    held.protected = true;
                }
            }
            Action::HalveAttackerAtk => {
                if let Some((aw, az)) = self.attacker() {
                    self.halve_atk(aw, az);
                }
            }
            Action::NegateEffect => {
                if let Some(Answered::Effect(i)) = link.answers {
                    self.negate_link(i, None);
                }
                self.with_the_rest(link, card, |a| !matches!(a, Action::NegateEffect));
            }
            Action::NegateMonster => self.negate_monster(link.answers),
            Action::HoldSummoned => {
                if let Some(z) = self.summoned(link.answers) {
                    self.hold(w.other(), z, true, 1);
                }
            }
            Action::CannotAttackThisTurn => self.stop_summoned(w, link.answers),
            a => self.resolve_action(&r.aimed(r.target), a),
        }
    }

    /// The trap's other effects of the same trigger that `keep` keeps come with its first one (Swell also destroys the
    /// monster it negates).
    fn with_the_rest(&mut self, link: &ChainLink, card: CardId, keep: impl Fn(&Action) -> bool) {
        let r = &link.resolution;
        let effects = self.card(card).effects.iter();
        let rest: Vec<Action> = effects
            .filter(|e| e.trigger == link.trigger && keep(&e.action) && self.life_allows(r.who, e))
            .map(|e| e.action.clone())
            .collect();
        for a in rest {
            match a {
                Action::DestroyAttacker => {
                    crate::used::applied(&self.reg, card, &a);
                    self.destroy_attacker();
                }
                // The monster whose effect it was, if it is still there.
                Action::DestroyNegated => {
                    if let Some((who, c, z)) = self.answered_monster(link.answers)
                        && self.still_at(who, c, Some(z))
                    {
                        crate::used::applied(&self.reg, card, &a);
                        self.destroy_zone(who, Zone::Monster(z));
                    }
                }
                _ => self.resolve_action(&r.aimed(r.target), &a),
            }
        }
    }

    /// The monster whose effect a trap answers: its side, its card, and the zone it acted from.
    fn answered_monster(&self, answers: Option<Answered>) -> Option<(Who, CardId, usize)> {
        let r = &self.answered_link(answers)?.resolution;
        Some((r.who, r.card?, r.zone?))
    }

    /// `NegateMonster`: the monster whose effect the trap answers, if it is still face-up.
    fn negate_monster(&mut self, answers: Option<Answered>) {
        if let Some((who, card, z)) = self.answered_monster(answers)
            && self.up_at(who, card, z)
            && let Some(m) = self.side_mut(who).monsters[z].as_mut()
        {
            m.negated = true;
            self.note(LogEntry::About {
                card,
                note: Note::Negated,
            });
        }
    }

    /// The declared attack doesn't happen.
    fn stop_attack(&mut self) {
        if let Some(held) = &mut self.queue.attack
            && !held.negated
        {
            held.negated = true;
            self.note(LogEntry::AttackNegated);
        }
    }

    /// The attacker the trap answers, if it is still on the field.
    fn attacker(&self) -> Option<(Who, usize)> {
        self.attacking
            .filter(|&(w, z)| !self.attack_changed(w, z, None))
    }

    fn destroy_attacker(&mut self) {
        if let Some((w, z)) = self.attacker() {
            self.destroy_zone(w, Zone::Monster(z));
        }
    }

    /// The zone of the special summoned monster a trap answers, if it is still there.
    fn summoned(&self, answers: Option<Answered>) -> Option<usize> {
        match self.answered_occasion(answers)? {
            Occasion::SpecialSummon { who, card, zone } => {
                self.up_at(who, card, zone).then_some(zone)
            }
            _ => None,
        }
    }

    /// `CannotAttackThisTurn`: the special summoned monster can't attack this turn.
    fn stop_summoned(&mut self, w: Who, answers: Option<Answered>) {
        if let Some(z) = self.summoned(answers)
            && let Some(m) = self.side_mut(w.other()).monsters[z].as_mut()
        {
            m.cannot_attack = true;
            let card = m.card;
            self.note(LogEntry::About {
                card,
                note: Note::CannotAttackThisTurn,
            });
        }
    }

    fn answered_occasion(&self, answers: Option<Answered>) -> Option<Occasion> {
        match answers {
            Some(Answered::Occasion(i)) => self.queue.chain.as_ref()?.occasions.get(i).copied(),
            _ => None,
        }
    }

    /// "The monster just destroyed" is the one the trap answers, not one destroyed since.
    fn recall(&mut self, answers: Option<Answered>) {
        if let Some(Occasion::Destroyed { atk, .. } | Occasion::BattleWin { atk, .. }) =
            self.answered_occasion(answers)
        {
            self.last_destroyed_atk = atk;
        }
    }
}
