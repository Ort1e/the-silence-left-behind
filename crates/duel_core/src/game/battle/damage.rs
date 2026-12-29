//! Battles: damage and what they destroy.

use crate::card::Action;
use crate::content::RelicEffect;
use crate::game::{Assault, Game, GameEvent, HeldAttack, Occasion, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// `who`'s monster in `az` attacks: the attack waits for its answers.
    pub(in crate::game) fn battle(&mut self, who: Who, az: usize, target: Option<usize>) {
        self.declare_attack(who, az, target);
        self.pay_attack_toll(who);
        if self.outcome.is_some() {
            return;
        }
        if self.when_attacked(who, az, target) || self.block_attack(who.other()) {
            return;
        }
        let attack = Assault {
            who,
            zone: az,
            target,
        };
        self.queue.attack = Some(HeldAttack {
            attack,
            negated: false,
            protected: false,
        });
        self.occurs(Occasion::Attack {
            who,
            zone: az,
            target,
        });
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
            // Its effect comes before the damage: the attack waits for that chain, and isn't answered again.
            self.queue.attack = Some(HeldAttack {
                attack,
                negated: false,
                protected,
            });
            return;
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
        let burn = if self.monster_acts(attacker, az) {
            burn
        } else {
            0
        };
        let pierce = self.equip_has(attacker, az, |x| matches!(x, Action::Piercing))
            || self.monster_has(attacker, az, |x| matches!(x, Action::Piercing));

        if a > d {
            if !protected {
                let destroyed = self.destroy_monster(defender, t);
                if in_attack || pierce {
                    self.battle_damage(defender, a - d);
                }
                if destroyed {
                    self.damage(defender, burn);
                    self.won_battle(attacker);
                }
            }
        } else if a < d {
            if in_attack && self.destroy_monster(attacker, az) {
                self.won_battle(defender);
            }
            // An evade shields its own side only: the losing attacker still takes the difference.
            self.battle_damage(attacker, d - a);
        } else if in_attack {
            // Both destroy each other: each side's trap answers its own monster's win, right after the
            // destruction it answers (Spilled Oath halves the ATK of the monster just destroyed).
            if self.destroy_monster(attacker, az) {
                self.won_battle(defender);
            }
            if !protected && self.destroy_monster(defender, t) {
                self.won_battle(attacker);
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
            && let Some((relic, less)) = self.use_relic(w, |e| match e {
                RelicEffect::ReduceFirstBattleDamage { amount } => Some(*amount),
                _ => None,
            })
        {
            left = (amount - less).max(0);
            self.note(LogEntry::Relic {
                who: w,
                relic,
                did: RelicDid::LessDamage(amount - left),
            });
        }
        if left > 0
            && let Some((relic, _)) = self.use_relic(w, |e| match e {
                RelicEffect::HalveFirstBattleDamage => Some(0),
                _ => None,
            })
        {
            let kept = left / 2;
            self.note(LogEntry::Relic {
                who: w,
                relic,
                did: RelicDid::LessDamage(left - kept),
            });
            left = kept;
        }
        self.damage(w, left);
    }
}
