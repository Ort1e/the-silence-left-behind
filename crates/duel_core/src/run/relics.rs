//! What the owned relics change between the fights. What they do in a fight: `game/effects/relics/`.

use super::Run;
use crate::card::{CardId, Rarity};
use crate::content::{Content, RelicEffect, RewardRules};

impl Run {
    /// The values `f` reads in the owned relics, added up.
    fn relic_sum(&self, c: &Content, f: impl Fn(&RelicEffect) -> Option<u32>) -> u32 {
        self.relic_effects(c).filter_map(f).sum()
    }

    fn relic_effects<'a>(&'a self, c: &'a Content) -> impl Iterator<Item = &'a RelicEffect> {
        let defs = self
            .relics
            .iter()
            .filter_map(|id| c.relic(&self.archetype, id));
        defs.filter_map(|r| r.effect.as_ref())
    }

    /// Adds `card` to the deck, twice with `CopyAddedCards`: how many copies joined it. A card that takes another's
    /// place (swap, upgrade) doesn't come through here.
    pub(crate) fn gain_card(&mut self, c: &Content, card: CardId) -> usize {
        self.gain_cards(c, &[card])
    }

    /// `gain_card` for cards picked together: all of them join before any copy, so a copy never takes the Vestiges'
    /// last place from a card that was picked.
    pub(crate) fn gain_cards(&mut self, c: &Content, cards: &[CardId]) -> usize {
        for &card in cards {
            self.cards.push(c.cards.get(card).id.clone());
        }
        let copies = self
            .relic_effects(c)
            .any(|e| matches!(e, RelicEffect::CopyAddedCards));
        if !copies {
            return cards.len();
        }
        let mut joined = cards.len();
        for &card in cards {
            let def = c.cards.get(card);
            let room = !def.kind.is_vestige() || self.vestiges_len(c) < c.rules.deck.vestiges_max;
            if def.rarity != Rarity::Unique && room {
                self.cards.push(def.id.clone());
                joined += 1;
            }
        }
        joined
    }

    /// Takes `n` memory shards, more with `MoreShards`: how many came.
    pub(crate) fn gain_shards(&mut self, c: &Content, n: u32) -> u32 {
        let more = self.relic_sum(c, |e| match e {
            RelicEffect::MoreShards { percent } => Some(*percent),
            _ => None,
        });
        let n = n + n * (more + self.memory_shards_percent(c)) / 100;
        self.shards += n;
        n
    }

    /// `price` at the Reminder, lowered by `ReminderDiscount`.
    pub(crate) fn reminder_price(&self, c: &Content, price: u32) -> u32 {
        let off = self.relic_sum(c, |e| match e {
            RelicEffect::ReminderDiscount { percent } => Some(*percent),
            _ => None,
        });
        price * 100u32.saturating_sub(off) / 100
    }

    /// How many cards a reward offers (`MoreOffered`).
    pub(crate) fn reward_offered(&self, c: &Content) -> usize {
        let more = self.relic_sum(c, |e| match e {
            RelicEffect::MoreOffered { count } => Some(u32::from(*count)),
            _ => None,
        });
        c.rules.reward.offered + more as usize + self.memory_offered(c)
    }

    /// The reward rules of this run: `MorePicks` raises `picks`.
    pub(crate) fn reward_rules(&self, c: &Content) -> RewardRules {
        let mut rules = c.rules.reward.clone();
        let more = self.relic_sum(c, |e| match e {
            RelicEffect::MorePicks { count } => Some(u32::from(*count)),
            _ => None,
        });
        rules.picks += more as usize;
        rules
    }

    /// How many cards a reward lets the run take.
    pub fn reward_picks(&self, c: &Content) -> usize {
        self.reward_rules(c).picks
    }

    /// The percent of the damage taken in a won fight that the next one starts without.
    pub(crate) fn loss_percent(&self, c: &Content) -> u32 {
        let lower = self.relic_effects(c).filter_map(|e| match e {
            RelicEffect::LifeCarried { percent } => Some(*percent),
            _ => None,
        });
        lower.fold(c.rules.life.loss_percent, u32::min)
    }

    /// The life the owned relics give back after a won fight (`HealAfterWin`).
    pub(crate) fn heal_after_win(&self, c: &Content) -> i32 {
        let heals = self.relic_effects(c).filter_map(|e| match e {
            RelicEffect::HealAfterWin { amount } => Some(*amount),
            _ => None,
        });
        heals.sum()
    }
}
