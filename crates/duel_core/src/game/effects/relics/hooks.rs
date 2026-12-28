//! The relics that answer something during the fight.

use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// You banished a card from your graveyard: `DrawOnFirstGraveyardBanish`, the first time each fight. The draw is
    /// the normal one, so fatigue applies.
    pub(in crate::game) fn on_graveyard_banish(&mut self, w: Who) {
        if self.piloted(w) {
            return;
        }
        let burns = self.all_relics(|e| match e {
            RelicEffect::BurnOnGraveyardBanish { amount } => Some(*amount),
            _ => None,
        });
        self.relic_burns(burns);
        let relic = self.use_relic(|e| match e {
            RelicEffect::DrawOnFirstGraveyardBanish { count } => Some(i32::from(*count)),
            _ => None,
        });
        if let Some((relic, count)) = relic {
            self.relic_draws(relic, count);
        }
    }

    /// The start of your first turn: `DrawOnFirstTurn`.
    pub(in crate::game) fn first_turn_relics(&mut self) {
        for r in self.relics.clone() {
            if let Some(RelicEffect::DrawOnFirstTurn { count }) = r.effect {
                self.relic_draws(r.id, i32::from(count));
            }
        }
    }

    /// One of your monsters was destroyed: `HealOnFirstLoss`.
    pub(in crate::game) fn on_own_monster_destroyed(&mut self) {
        let relic = self.use_relic(|e| match e {
            RelicEffect::HealOnFirstLoss { amount } => Some(*amount),
            _ => None,
        });
        if let Some((relic, amount)) = relic {
            self.relic_heal(&relic, amount);
        }
        self.send_on_first_loss();
    }

    /// `SendOnFirstLoss`, part of the first monster you lose.
    fn send_on_first_loss(&mut self) {
        for r in self.relics.clone() {
            let Some(RelicEffect::SendOnFirstLoss { count, filter }) = &r.effect else {
                continue;
            };
            if !self.used_relics.contains(&r.id) {
                self.used_relics.push(r.id.clone());
                self.send_from_deck(&r.id, *count, filter, Pile::Graveyard);
            }
        }
    }

    /// You paid life: `DrawOnFirstLifePaid`, `HealOnLifePaid`, `BurnOnLifePaid`. After the cards' own triggers.
    pub(in crate::game) fn on_life_paid(&mut self, w: Who) {
        if self.piloted(w) || self.outcome.is_some() {
            return;
        }
        let draw = self.use_relic(|e| match e {
            RelicEffect::DrawOnFirstLifePaid { count } => Some(i32::from(*count)),
            _ => None,
        });
        if let Some((relic, count)) = draw {
            self.relic_draws(relic, count);
        }
        let heals = self.turn_relics(|e| match e {
            RelicEffect::HealOnLifePaid { amount } => Some(*amount),
            _ => None,
        });
        for (relic, amount) in heals {
            self.relic_heal(&relic, amount);
        }
        let burns = self.all_relics(|e| match e {
            RelicEffect::BurnOnLifePaid { amount } => Some(*amount),
            _ => None,
        });
        self.relic_burns(burns);
    }

    fn relic_burns(&mut self, burns: Vec<(String, i32)>) {
        for (relic, amount) in burns {
            if self.outcome.is_some() {
                return;
            }
            self.note(LogEntry::Relic {
                relic,
                did: RelicDid::Burns(amount),
            });
            self.damage(Who::Enemy, amount);
        }
    }

    fn relic_draws(&mut self, relic: String, count: i32) {
        self.note(LogEntry::Relic {
            relic,
            did: RelicDid::Draws(count),
        });
        for _ in 0..count {
            self.draw(Who::Player);
        }
    }

    /// You summoned the monster in `zone`: `BoostFirstSummon`, the first time each turn.
    pub(in crate::game) fn on_own_summon(&mut self, zone: usize) {
        if std::mem::replace(&mut self.board.player.summoned_this_turn, true) {
            return;
        }
        for r in self.relics.clone() {
            if let Some(RelicEffect::BoostFirstSummon { amount }) = r.effect
                && let Some(m) = self.board.player.monsters[zone].as_mut()
            {
                m.turn_boost += amount;
                let m = m.card;
                self.note(LogEntry::Relic {
                    relic: r.id.clone(),
                    did: RelicDid::Boosts { card: m, amount },
                });
            }
        }
    }

    /// After a player Cortege summon (from the Vestiges or with Finale): `EnergyOnCortegeSummon`,
    /// the first time each turn.
    pub(in crate::game) fn on_cortege_summon(&mut self) {
        if self.board.player.cortege_this_turn || self.player_ai.is_some() {
            return;
        }
        self.board.player.cortege_this_turn = true;
        for r in self.relics.clone() {
            let Some(RelicEffect::EnergyOnCortegeSummon { amount }) = r.effect else {
                continue;
            };
            let max = self.rules.energy.max;
            if self.powers.is_empty() || self.board.player.energy >= max {
                continue;
            }
            self.board.player.energy = (self.board.player.energy + amount).min(max);
            self.emit(GameEvent::Energy {
                to: self.board.player.energy,
            });
            self.note(LogEntry::Relic {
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
