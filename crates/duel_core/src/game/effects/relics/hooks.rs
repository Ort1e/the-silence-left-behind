//! The relics that answer something during the fight.

use super::start::Sending;
use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// You banished a card from your graveyard: `DrawOnFirstGraveyardBanish`, the first time each fight. The draw is
    /// the normal one, so fatigue applies.
    pub(in crate::game) fn on_graveyard_banish(&mut self, w: Who) {
        let burns = self.all_relics(w, |e| match e {
            RelicEffect::BurnOnGraveyardBanish { amount } => Some(*amount),
            _ => None,
        });
        self.relic_burns(w, burns);
        let relic = self.use_relic(w, |e| match e {
            RelicEffect::DrawOnFirstGraveyardBanish { count } => Some(i32::from(*count)),
            _ => None,
        });
        if let Some((relic, count)) = relic {
            self.relic_draws(w, relic, count);
        }
    }

    /// The start of your first turn: `DrawOnFirstTurn`.
    pub(in crate::game) fn first_turn_relics(&mut self) {
        for r in self.board.player.perks.owned.clone() {
            if let Some(RelicEffect::DrawOnFirstTurn { count }) = r.effect {
                self.relic_draws(Who::Player, r.id, i32::from(count));
            }
        }
    }

    /// One of `w`'s monsters was destroyed: `HealOnFirstLoss`.
    pub(in crate::game) fn on_own_monster_destroyed(&mut self, w: Who) {
        let relic = self.use_relic(w, |e| match e {
            RelicEffect::HealOnFirstLoss { amount } => Some(*amount),
            _ => None,
        });
        if let Some((relic, amount)) = relic {
            self.relic_heal(w, &relic, amount);
        }
        self.send_on_first_loss(w);
        self.gear_on_loss(w);
    }

    /// `SendOnFirstLoss`, part of the first monster you lose.
    fn send_on_first_loss(&mut self, w: Who) {
        for r in self.side(w).perks.owned.clone() {
            let Some(RelicEffect::SendOnFirstLoss { count, filter }) = &r.effect else {
                continue;
            };
            let used = &mut self.side_mut(w).perks.used;
            if !used.contains(&r.id) {
                used.push(r.id.clone());
                let to = Pile::Graveyard;
                let order = Sending {
                    relic: &r.id,
                    count: *count,
                    filter,
                    to,
                };
                self.send_from_deck(w, &order);
            }
        }
    }

    /// You paid life: `DrawOnFirstLifePaid`, `HealOnLifePaid`, `BurnOnLifePaid`. After the cards' own triggers.
    pub(in crate::game) fn on_life_paid(&mut self, w: Who) {
        if self.outcome.is_some() {
            return;
        }
        let draw = self.use_relic(w, |e| match e {
            RelicEffect::DrawOnFirstLifePaid { count } => Some(i32::from(*count)),
            _ => None,
        });
        if let Some((relic, count)) = draw {
            self.relic_draws(w, relic, count);
        }
        let heals = self.turn_relics(w, |e| match e {
            RelicEffect::HealOnLifePaid { amount } => Some(*amount),
            _ => None,
        });
        for (relic, amount) in heals {
            self.relic_heal(w, &relic, amount);
        }
        let burns = self.all_relics(w, |e| match e {
            RelicEffect::BurnOnLifePaid { amount } => Some(*amount),
            _ => None,
        });
        self.relic_burns(w, burns);
    }

    /// Damage from `w`'s relics to the other side.
    fn relic_burns(&mut self, w: Who, burns: Vec<(String, i32)>) {
        for (relic, amount) in burns {
            if self.outcome.is_some() {
                return;
            }
            self.note(LogEntry::Relic {
                who: w,
                relic,
                did: RelicDid::Burns(amount),
            });
            self.damage(w.other(), amount);
        }
    }

    pub(super) fn relic_draws(&mut self, w: Who, relic: String, count: i32) {
        self.note(LogEntry::Relic {
            who: w,
            relic,
            did: RelicDid::Draws(count),
        });
        for _ in 0..count {
            self.draw(w);
        }
    }

    /// `w` summoned the monster in `zone`: `BoostFirstSummon`, the first time each turn.
    pub(in crate::game) fn on_own_summon(&mut self, w: Who, zone: usize) {
        if std::mem::replace(&mut self.side_mut(w).summoned_this_turn, true) {
            return;
        }
        for r in self.side(w).perks.owned.clone() {
            if let Some(RelicEffect::BoostFirstSummon { amount }) = r.effect
                && let Some(m) = self.side_mut(w).monsters[zone].as_mut()
            {
                m.turn_boost += amount;
                let m = m.card;
                self.note(LogEntry::Relic {
                    who: w,
                    relic: r.id.clone(),
                    did: RelicDid::Boosts { card: m, amount },
                });
            }
        }
    }

    /// After a Cortege summon of `w` (from the Vestiges or with Finale): `EnergyOnCortegeSummon`,
    /// the first time each turn.
    pub(in crate::game) fn on_cortege_summon(&mut self, w: Who) {
        if std::mem::replace(&mut self.side_mut(w).cortege_this_turn, true) {
            return;
        }
        for r in self.side(w).perks.owned.clone() {
            let Some(RelicEffect::EnergyOnCortegeSummon { amount }) = r.effect else {
                continue;
            };
            let max = self.rules.energy.max;
            // Only you have powers, so only you have energy.
            if w == Who::Enemy || self.powers.is_empty() || self.board.player.energy >= max {
                continue;
            }
            self.board.player.energy = (self.board.player.energy + amount).min(max);
            self.emit(GameEvent::Energy {
                to: self.board.player.energy,
            });
            self.note(LogEntry::Relic {
                who: w,
                relic: r.id.clone(),
                did: RelicDid::Energizes {
                    amount,
                    energy: self.board.player.energy,
                    max,
                },
            });
        }
    }
}
