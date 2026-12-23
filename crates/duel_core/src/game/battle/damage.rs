//! Battles: damage and what they destroy.

use crate::card::{Action, Trigger};
use crate::content::RelicEffect;
use crate::game::{Assault, Game, GameEvent, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// The player attacks: the enemy's traps answer by themselves.
    pub(in crate::game) fn battle(&mut self, az: usize, target: Option<usize>) {
        self.declare_attack(Who::Player, az, target);
        self.pay_attack_toll(Who::Player);
        if self.outcome.is_some() {
            return;
        }
        if self.when_attacked(Who::Player, az, target) || self.block_attack(Who::Enemy) {
            return;
        }
        let (negated, protected) =
            self.trap_response(Who::Enemy, Trigger::WhenEnemyAttacks, target);
        // Then a Quick effect, if the attack still stands (`responses/an_enemy_quick_effect_destroys_the_attacker`).
        if !negated && !self.attack_changed(Who::Player, az, target) {
            self.quick_response(Who::Enemy, Some(az));
        }
        let attack = Assault {
            who: Who::Player,
            zone: az,
            target,
        };
        self.resolve_battle(attack, negated, protected);
    }

    /// Damage and destruction of a declared attack, after the defender's responses.
    pub(in crate::game) fn resolve_battle(
        &mut self,
        attack: Assault,
        negated: bool,
        protected: bool,
    ) {
        let Assault {
            who: attacker,
            zone: az,
            target,
        } = attack;
        let defender = attacker.other();
        if negated && let Some(card) = self.side(attacker).monsters[az].as_ref().map(|m| m.card) {
            self.emit(GameEvent::Negated { card, by: None });
        }
        // A response may have removed or replaced the attacker or the target: the attack stops.
        if negated || self.attack_changed(attacker, az, target) {
            return;
        }
        if let Some(t) = target
            && self.face_down(defender, t)
        {
            self.face_down_attacked(defender, t);
            // Its effect may have removed either one, or ended the fight.
            if self.outcome.is_some()
                || self.side(attacker).monsters[az].is_none()
                || self.side(defender).monsters[t].is_none()
            {
                return;
            }
        }
        self.emit(GameEvent::Strike {
            who: attacker,
            zone: az,
            target,
        });
        let a = self.atk(attacker, az);
        self.side_mut(attacker).monsters[az]
            .as_mut()
            .unwrap()
            .battled = true;
        let Some(t) = target else {
            self.battle_damage(defender, a);
            return;
        };
        self.clash(attack, t, a, protected);
    }

    /// The attack of a monster with `a` ATK against the one in zone `t`.
    fn clash(&mut self, attack: Assault, t: usize, a: i32, protected: bool) {
        let Assault {
            who: attacker,
            zone: az,
            ..
        } = attack;
        let defender = attacker.other();
        self.side_mut(defender).monsters[t]
            .as_mut()
            .unwrap()
            .battled = true;
        let in_attack = self.side(defender).monsters[t]
            .as_ref()
            .unwrap()
            .attack_position;
        let d = if in_attack {
            self.atk(defender, t)
        } else {
            self.def(defender, t)
        };
        let burn = self.side(attacker).monsters[az]
            .as_ref()
            .unwrap()
            .burn_on_destroy;
        let pierce = self.equip_has(attacker, az, |x| matches!(x, Action::Piercing))
            || self.has_effect(
                self.side(attacker).monsters[az].as_ref().unwrap().card,
                |x| matches!(x, Action::Piercing),
            );

        if a > d {
            if !protected {
                let destroyed = self.destroy_monster(defender, t);
                if in_attack || pierce {
                    self.battle_damage(defender, a - d);
                }
                if destroyed {
                    self.damage(defender, burn);
                    if self.piloted(attacker) {
                        self.trap_response(attacker, Trigger::WhenOwnMonsterDestroysByBattle, None);
                    }
                }
            }
        } else if a < d {
            if in_attack && self.destroy_monster(attacker, az) && self.piloted(defender) {
                self.trap_response(defender, Trigger::WhenOwnMonsterDestroysByBattle, None);
            }
            // An evade shields its own side only: the losing attacker still takes the difference.
            self.battle_damage(attacker, d - a);
        } else if in_attack {
            // Both destroy each other: each side's trap answers its own monster's win, right after the
            // destruction it answers (Spilled Oath halves the ATK of the monster just destroyed).
            if self.destroy_monster(attacker, az) && self.piloted(defender) {
                self.trap_response(defender, Trigger::WhenOwnMonsterDestroysByBattle, None);
            }
            if !protected && self.destroy_monster(defender, t) && self.piloted(attacker) {
                self.trap_response(attacker, Trigger::WhenOwnMonsterDestroysByBattle, None);
            }
        }
        if protected && self.piloted(defender) && self.ai(defender).def.tag_out {
            self.tag_out(defender, t);
        }
    }

    /// Damage from a battle: `ReduceFirstBattleDamage`.
    pub(in crate::game) fn battle_damage(&mut self, w: Who, amount: i32) {
        let mut left = amount;
        if amount > 0
            && !self.piloted(w)
            && let Some((relic, less)) = self.use_relic(|e| match e {
                RelicEffect::ReduceFirstBattleDamage { amount } => Some(*amount),
                _ => None,
            })
        {
            left = (amount - less).max(0);
            self.note(LogEntry::Relic {
                relic,
                did: RelicDid::LessDamage(amount - left),
            });
        }
        self.damage(w, left);
    }
}
