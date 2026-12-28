//! The relic hooks (`crate::content::RelicDef`): passive bonuses checked at fixed moments of the fight.
//! With no relic they draw no random number and log nothing. `start`: the fight's start; `hooks`: during it.

mod hooks;
mod start;

use crate::card::{CardDef, Trigger};
use crate::content::RelicEffect;
use crate::game::{Game, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// How many cards a mill cost of `count` takes from `w`'s deck: `RaiseMillCost` raises the player's.
    pub(crate) fn mill_amount(&self, w: Who, count: u8) -> u8 {
        if w == Who::Enemy {
            return count;
        }
        let more: u8 = self
            .relics
            .iter()
            .filter_map(|r| match r.effect {
                Some(RelicEffect::RaiseMillCost { amount }) => Some(amount),
                _ => None,
            })
            .sum();
        count.saturating_add(more)
    }

    /// How much life a life cost of `n` takes from `w`: `LowerLifeCost` lowers the player's.
    pub(crate) fn life_cost(&self, w: Who, n: i32) -> i32 {
        if self.piloted(w) {
            return n;
        }
        let off = self.relic_sum(|e| match e {
            RelicEffect::LowerLifeCost { amount } => Some(*amount),
            _ => None,
        });
        (n - off).max(0)
    }

    /// The sum of `f` over the owned relics.
    fn relic_sum(&self, f: impl Fn(&RelicEffect) -> Option<i32>) -> i32 {
        let effects = self.relics.iter().filter_map(|r| r.effect.as_ref());
        effects.filter_map(f).sum()
    }

    /// How many tributes a monster of `level` takes from your side (`FewerTributes`).
    pub(crate) fn tributes_needed(&self, level: u8) -> usize {
        let off = self.relic_sum(|e| match e {
            RelicEffect::FewerTributes { count } => Some(i32::from(*count)),
            _ => None,
        });
        let need = self.rules.tributes_for(level);
        need.saturating_sub(usize::try_from(off).unwrap_or(0))
    }

    /// The ATK your relics give your face-up monster `def` (`AtkBoost`).
    pub(crate) fn relic_atk(&self, def: &CardDef) -> i32 {
        self.relic_sum(|e| match e {
            RelicEffect::AtkBoost {
                amount,
                filter,
                life_at_most,
            } => {
                let low = life_at_most.is_none_or(|n| self.board.player.life_points <= n);
                (low && filter.matches(def)).then_some(*amount)
            }
            _ => None,
        })
    }

    /// The relics matching `f`, for effects with no limit: their ids and values.
    pub(super) fn all_relics(&self, f: impl Fn(&RelicEffect) -> Option<i32>) -> Vec<(String, i32)> {
        self.relics
            .iter()
            .filter_map(|r| Some((r.id.clone(), r.effect.as_ref().and_then(&f)?)))
            .collect()
    }

    /// The relics matching `f` that act once per turn and haven't this turn (now used): their ids and values.
    pub(super) fn turn_relics(
        &mut self,
        f: impl Fn(&RelicEffect) -> Option<i32>,
    ) -> Vec<(String, i32)> {
        let fresh: Vec<(String, i32)> = self
            .relics
            .iter()
            .filter(|r| !self.board.player.used_relics_this_turn.contains(&r.id))
            .filter_map(|r| Some((r.id.clone(), r.effect.as_ref().and_then(&f)?)))
            .collect();
        let ids = fresh.iter().map(|(id, _)| id.clone());
        self.board.player.used_relics_this_turn.extend(ids);
        fresh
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

    pub(super) fn relic_heal(&mut self, relic: &str, amount: i32) {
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
}
