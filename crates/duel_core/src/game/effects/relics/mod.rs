//! The relic hooks (`crate::content::RelicDef`): passive bonuses checked at fixed moments of the fight.
//! With no relic they draw no random number and log nothing. `start`: the fight's start; `hooks`: during it.

mod gear;
mod hooks;
mod start;

use crate::card::{CardDef, Trigger};
use crate::content::RelicEffect;
use crate::game::{Game, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// How many cards a mill cost of `count` takes from `w`'s deck: `RaiseMillCost` raises it.
    pub(crate) fn mill_amount(&self, w: Who, count: u8) -> u8 {
        let more = self.relic_sum(w, |e| match e {
            RelicEffect::RaiseMillCost { amount } => Some(i32::from(*amount)),
            _ => None,
        });
        count.saturating_add(u8::try_from(more).unwrap_or(u8::MAX))
    }

    /// How much life a life cost of `n` takes from `w`: `LowerLifeCost` lowers it.
    pub(crate) fn life_cost(&self, w: Who, n: i32) -> i32 {
        let off = self.relic_sum(w, |e| match e {
            RelicEffect::LowerLifeCost { amount } => Some(*amount),
            _ => None,
        });
        (n - off).max(0)
    }

    /// The sum of `f` over what `w` has.
    fn relic_sum(&self, w: Who, f: impl Fn(&RelicEffect) -> Option<i32>) -> i32 {
        let owned = self.side(w).perks.owned.iter();
        let effects = owned.filter_map(|r| r.effect.as_ref());
        effects.filter_map(f).sum()
    }

    /// How many tributes a monster of `level` takes from your side (`FewerTributes`).
    pub(crate) fn tributes_needed(&self, level: u8) -> usize {
        let off = self.relic_sum(Who::Player, |e| match e {
            RelicEffect::FewerTributes { count } => Some(i32::from(*count)),
            _ => None,
        });
        let need = self.rules.tributes_for(level);
        need.saturating_sub(usize::try_from(off).unwrap_or(0))
    }

    /// The ATK `w`'s relics give its face-up monster `def` (`AtkBoost`).
    pub(crate) fn relic_atk(&self, w: Who, def: &CardDef) -> i32 {
        self.relic_sum(w, |e| match e {
            RelicEffect::AtkBoost {
                amount,
                filter,
                life_at_most,
            } => {
                let low = life_at_most.is_none_or(|n| self.side(w).life_points <= n);
                (low && filter.matches(def)).then_some(*amount)
            }
            _ => None,
        })
    }

    /// The relics of `w` matching `f`, for effects with no limit: their ids and values.
    pub(super) fn all_relics(
        &self,
        w: Who,
        f: impl Fn(&RelicEffect) -> Option<i32>,
    ) -> Vec<(String, i32)> {
        let owned = self.side(w).perks.owned.iter();
        owned
            .filter_map(|r| Some((r.id.clone(), r.effect.as_ref().and_then(&f)?)))
            .collect()
    }

    /// The relics of `w` matching `f` that act once per turn and haven't this turn (now used): their ids and values.
    pub(super) fn turn_relics(
        &mut self,
        w: Who,
        f: impl Fn(&RelicEffect) -> Option<i32>,
    ) -> Vec<(String, i32)> {
        let perks = &mut self.side_mut(w).perks;
        let fresh: Vec<(String, i32)> = perks
            .owned
            .iter()
            .filter(|r| !perks.used_this_turn.contains(&r.id))
            .filter_map(|r| Some((r.id.clone(), r.effect.as_ref().and_then(&f)?)))
            .collect();
        let ids = fresh.iter().map(|(id, _)| id.clone());
        perks.used_this_turn.extend(ids);
        fresh
    }

    /// The first unused relic of `w` with a once-per-fight effect matching `f` (now used): its id and value.
    pub(in crate::game) fn use_relic(
        &mut self,
        w: Who,
        f: impl Fn(&RelicEffect) -> Option<i32>,
    ) -> Option<(String, i32)> {
        let perks = &mut self.side_mut(w).perks;
        let found = perks.owned.iter().find_map(|r| {
            let v = r.effect.as_ref().and_then(&f)?;
            (!perks.used.contains(&r.id)).then(|| (r.id.clone(), v))
        });
        let (id, v) = found?;
        perks.used.push(id.clone());
        Some((id, v))
    }

    pub(super) fn relic_heal(&mut self, w: Who, relic: &str, amount: i32) {
        let gain = self.heal(w, amount);
        if gain > 0 {
            self.note(LogEntry::Relic {
                who: w,
                relic: relic.to_owned(),
                did: RelicDid::Heals {
                    gain,
                    left: self.side(w).life_points,
                },
            });
            self.life_triggers(w, Trigger::OnLifeRegained);
        }
    }
}
