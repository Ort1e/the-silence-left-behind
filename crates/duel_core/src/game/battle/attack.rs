//! Attack declarations, and what stops an attack.

use crate::card::Effect;
use crate::card::{Action, CardId, Trigger};
use crate::game::{Game, GameEvent, Phase, Source, Who, Zone};
use crate::game::{LogEntry, Note};

impl Game {
    /// True if the monster of `w` in zone `z` may declare an attack now.
    pub(in crate::game) fn may_attack(&self, w: Who, z: usize) -> bool {
        let side = self.side(w);
        side.monsters[z].as_ref().is_some_and(|m| {
            m.attack_position
                && !m.attacked
                && !m.cannot_attack
                && (!side.attack_declared || m.extra_attack_used || !self.one_attacker())
        })
    }

    /// True if a face-up spell of either side limits each side to one attacker a turn.
    pub(in crate::game) fn one_attacker(&self) -> bool {
        [Who::Player, Who::Enemy].into_iter().any(|w| {
            let mut found = self.in_force(w, |src, e| match (src, &e.action) {
                (Source::Spell(_), Action::OneAttacker) => Some(()),
                _ => None,
            });
            found.next().is_some()
        })
    }

    pub(in crate::game) fn declare_attack(
        &mut self,
        attacker: Who,
        az: usize,
        target: Option<usize>,
    ) {
        self.side_mut(attacker).attack_declared = true;
        let defender = attacker.other();
        self.enter_phase(attacker, Phase::Battle);
        self.attacking = Some((attacker, az));
        self.focus = Some((attacker, Zone::Monster(az)));
        let m = self.side(attacker).monsters[az].as_ref().unwrap();
        let (card, serial) = (m.card, m.serial);
        let target_serial = target
            .and_then(|t| self.side(defender).monsters[t].as_ref())
            .map(|m| m.serial);
        self.attack_serials = (serial, target_serial);
        let attacked = target.filter(|&t| !self.face_down(defender, t));
        let attacked = attacked.and_then(|t| self.side(defender).monsters[t].as_ref());
        self.emit(GameEvent::Attack {
            who: attacker,
            zone: az,
            target,
            attacker: card,
            defender: attacked.map(|m| m.card),
        });
        match target {
            None => self.note(LogEntry::Attacks {
                who: attacker,
                card,
                target: None,
            }),
            Some(t) => {
                let target = self.public_name(defender, t);
                self.note(LogEntry::Attacks {
                    who: attacker,
                    card,
                    target: Some(target),
                });
            }
        }
    }

    /// What declaring an attack against `defender` costs: the tolls of its face-up cards.
    pub(crate) fn attack_toll(&self, defender: Who) -> i32 {
        self.tolls(defender).iter().map(|&(_, v)| v).sum()
    }

    fn tolls(&self, defender: Who) -> Vec<(CardId, i32)> {
        self.active_effects(defender)
            .filter_map(|(src, e)| match e.action {
                Action::AttackToll(v) => Some((src.card(), v)),
                _ => None,
            })
            .collect()
    }

    /// The attack is declared: its tolls are paid, whatever happens to it next. They can end the fight.
    pub(in crate::game) fn pay_attack_toll(&mut self, attacker: Who) {
        for (c, v) in self.tolls(attacker.other()) {
            if self.outcome.is_some() {
                return;
            }
            crate::used::applied(&self.reg, c, &Action::AttackToll(v));
            self.note(LogEntry::About {
                card: c,
                note: Note::AttackPrice,
            });
            self.damage(attacker, v);
        }
    }

    /// The attacked face-up monster has a `WhenAttacked` effect not yet used while face up: it happens at the declaration
    /// (`DestroyAttacker`: the attacker is destroyed). True if the attack is over.
    pub(in crate::game) fn when_attacked(
        &mut self,
        attacker: Who,
        az: usize,
        target: Option<usize>,
    ) -> bool {
        let defender = attacker.other();
        let Some(t) = target else { return false };
        let Some(m) = self.side(defender).monsters[t].as_ref() else {
            return false;
        };
        let card = m.card;
        let destroys = m.acts()
            && !m.answered
            && self.card(card).effects.iter().any(|e| {
                e.trigger == Trigger::WhenAttacked && matches!(e.action, Action::DestroyAttacker)
            });
        if !destroys {
            return false;
        }
        if let Some(m) = self.side_mut(defender).monsters[t].as_mut() {
            m.answered = true;
        }
        crate::used::applied(&self.reg, card, &Action::DestroyAttacker);
        self.note(LogEntry::About {
            card,
            note: Note::AttackerDestroyed,
        });
        self.destroy_zone(attacker, Zone::Monster(az));
        true
    }

    /// A face-up monster of `defender` with `BlockAttack` not used this turn negates the attack:
    /// nothing comes of it.
    pub(in crate::game) fn block_attack(&mut self, defender: Who) -> bool {
        let blocks = |e: &Effect| matches!(e.action, Action::BlockAttack);
        let found = self
            .in_force(defender, |src, e| match (src, &e.action) {
                (Source::Monster(_, m), Action::BlockAttack)
                    if !self.limit_reached(defender, m.card, blocks) =>
                {
                    Some(m.card)
                }
                _ => None,
            })
            .next();
        let Some(c) = found else { return false };
        self.mark_used(defender, c, blocks);
        if let Some((w, z)) = self.attacking
            && let Some(card) = self.side(w).monsters[z].as_ref().map(|m| m.card)
        {
            self.emit(GameEvent::Negated { card, by: Some(c) });
        }
        self.note(LogEntry::About {
            card: c,
            note: Note::NegatesAttack,
        });
        true
    }
}

impl Game {
    /// The serial for a monster coming onto the field.
    pub(in crate::game) fn next_serial(&mut self) -> u32 {
        self.serials += 1;
        self.serials
    }

    /// The declared attacker or its target left its zone, or another monster took the zone, since the declaration; or the
    /// attacker was turned face-down (a target so turned is still attacked).
    pub(in crate::game) fn attack_changed(
        &self,
        attacker: Who,
        az: usize,
        target: Option<usize>,
    ) -> bool {
        let serial = |w: Who, z: usize| self.side(w).monsters[z].as_ref().map(|m| m.serial);
        let (a, t) = self.attack_serials;
        serial(attacker, az) != Some(a)
            || self.face_down(attacker, az)
            || target.is_some_and(|z| serial(attacker.other(), z) != t)
    }
}
