//! The relic hooks (`crate::content::RelicDef`): passive bonuses checked at fixed moments of the fight.
//! With no relic they draw no random number and log nothing.

use crate::card::{Filter, Trigger};
use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// How many cards a mill cost of `count` takes from `w`'s deck: `LowerMillCost` lowers the player's.
    pub(crate) fn mill_amount(&self, w: Who, count: u8) -> u8 {
        if w == Who::Enemy {
            return count;
        }
        let off: u8 = self
            .relics
            .iter()
            .filter_map(|r| match r.effect {
                Some(RelicEffect::LowerMillCost { amount }) => Some(amount),
                _ => None,
            })
            .sum();
        count.saturating_sub(off)
    }

    /// How much life a life cost of `n` takes from `w`: `LowerLifeCost` lowers the player's.
    pub(crate) fn life_cost(&self, w: Who, n: i32) -> i32 {
        if self.piloted(w) {
            return n;
        }
        let off: i32 = self
            .relics
            .iter()
            .filter_map(|r| match r.effect {
                Some(RelicEffect::LowerLifeCost { amount }) => Some(amount),
                _ => None,
            })
            .sum();
        (n - off).max(0)
    }

    /// Fight start, before the opening hand: `StartInGraveyard`, `StartBanished`, `HealAtStart`, `WeakenEnemies`.
    pub(in crate::game) fn start_relics(&mut self) {
        for r in self.relics.clone() {
            match &r.effect {
                Some(RelicEffect::StartInGraveyard { count, filter }) => {
                    self.start_from_deck(&r.id, *count, filter, Pile::Graveyard);
                }
                Some(RelicEffect::StartBanished { count, filter }) => {
                    self.start_from_deck(&r.id, *count, filter, Pile::Banished);
                }
                Some(RelicEffect::HealAtStart { amount }) => self.relic_heal(&r.id, *amount),
                Some(RelicEffect::WeakenEnemies { amount }) => {
                    // Cleared at the end of the enemy's turn.
                    self.board
                        .enemy
                        .turn_boosts
                        .push((Filter::default(), -amount));
                    self.note(LogEntry::Relic {
                        relic: r.id.clone(),
                        did: RelicDid::Weakens(*amount),
                    });
                }
                _ => {}
            }
        }
    }

    /// Random matching cards of your deck go to `to`. Banished so, they don't act: the fight hasn't begun.
    fn start_from_deck(&mut self, relic: &str, count: u8, filter: &Filter, to: Pile) {
        let mut sent = Vec::new();
        for _ in 0..count {
            let fits: Vec<usize> = (0..self.board.player.deck.len())
                .filter(|&i| filter.matches(self.card(self.board.player.deck[i])))
                .collect();
            if fits.is_empty() {
                break;
            }
            let i = fits[self.rng.below(fits.len())];
            let c = self.move_card(Who::Player, Pile::Deck, i, to);
            sent.push(c);
        }
        if !sent.is_empty() {
            self.note(LogEntry::Relic {
                relic: relic.to_owned(),
                did: RelicDid::Sends {
                    cards: sent,
                    banished: to == Pile::Banished,
                },
            });
        }
    }

    fn relic_heal(&mut self, relic: &str, amount: i32) {
        let gain = self.heal(Who::Player, amount);
        if gain > 0 {
            self.note(LogEntry::Relic {
                relic: relic.to_owned(),
                did: RelicDid::Heals {
                    gain,
                    left: self.board.player.life_points,
                },
            });
            self.life_triggers(Who::Player, Trigger::OnLifeRegained);
        }
    }

    /// The first unused relic of a once-per-fight effect matching `f` (now used): its id and value.
    pub(in crate::game) fn use_relic(
        &mut self,
        f: impl Fn(&RelicEffect) -> Option<i32>,
    ) -> Option<(String, i32)> {
        let found = self.relics.iter().find_map(|r| {
            let v = r.effect.as_ref().and_then(&f)?;
            (!self.used_relics.contains(&r.id)).then(|| (r.id.clone(), v))
        });
        let (id, v) = found?;
        self.used_relics.push(id.clone());
        Some((id, v))
    }

    /// You banished a card from your graveyard: `DrawOnFirstGraveyardBanish`, the first time each fight. The draw is
    /// the normal one, so fatigue applies.
    pub(in crate::game) fn on_graveyard_banish(&mut self, w: Who) {
        if self.piloted(w) {
            return;
        }
        let relic = self.use_relic(|e| match e {
            RelicEffect::DrawOnFirstGraveyardBanish { count } => Some(i32::from(*count)),
            _ => None,
        });
        if let Some((relic, count)) = relic {
            self.note(LogEntry::Relic {
                relic,
                did: RelicDid::Draws(count),
            });
            for _ in 0..count {
                self.draw(Who::Player);
            }
        }
    }

    /// The start of your first turn: `DrawOnFirstTurn`.
    pub(in crate::game) fn first_turn_relics(&mut self) {
        for r in self.relics.clone() {
            if let Some(RelicEffect::DrawOnFirstTurn { count }) = r.effect {
                self.note(LogEntry::Relic {
                    relic: r.id.clone(),
                    did: RelicDid::Draws(i32::from(count)),
                });
                for _ in 0..count {
                    self.draw(Who::Player);
                }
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
