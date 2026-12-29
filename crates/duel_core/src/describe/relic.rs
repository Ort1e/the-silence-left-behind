//! The text of the relics.

use crate::Lang;
use crate::content::{Content, RelicDef, RelicEffect};
use crate::lang::Language;
use crate::lang::phrases::{Cards, Monsters, RelicPhrase};

impl Content {
    /// The text of a relic: written for drafts, generated otherwise.
    pub fn relic_text(&self, lang: Lang, r: &RelicDef) -> String {
        let generated = r
            .effect
            .as_ref()
            .map(|e| relic_text(self.language(lang), e));
        match self.draft_relic_text(lang, &r.id) {
            Some(written) if r.draft => written.to_owned(),
            _ => generated.unwrap_or_default(),
        }
    }
}

impl Content {
    /// What an effect of a relic, a piece of gear or a set does, in words.
    pub fn effect_text(&self, lang: Lang, e: &RelicEffect) -> String {
        relic_text(self.language(lang), e)
    }
}

/// "At the start of each fight, recover 300 Life Points."
#[expect(clippy::too_many_lines, reason = "one arm for each effect")]
pub(super) fn relic_text(l: &Language, e: &RelicEffect) -> String {
    l.say(match e {
        RelicEffect::StartInGraveyard { count, filter } => RelicPhrase::StartInGraveyard {
            n: *count,
            card: Cards(filter),
        },
        RelicEffect::EnergyOnCortegeSummon { amount } => {
            RelicPhrase::EnergyOnCortegeSummon { n: *amount }
        }
        RelicEffect::RaiseMillCost { amount } => RelicPhrase::RaiseMillCost { n: *amount },
        RelicEffect::HealAtStart { amount } => RelicPhrase::HealAtStart { n: *amount },
        RelicEffect::ReduceFirstBattleDamage { amount } => {
            RelicPhrase::ReduceFirstBattleDamage { n: *amount }
        }
        RelicEffect::BoostFirstSummon { amount } => RelicPhrase::BoostFirstSummon { n: *amount },
        RelicEffect::DrawOnFirstTurn { count } => RelicPhrase::DrawOnFirstTurn { n: *count },
        RelicEffect::HealOnFirstLoss { amount } => RelicPhrase::HealOnFirstLoss { n: *amount },
        RelicEffect::WeakenEnemies { amount } => RelicPhrase::WeakenEnemies { n: *amount },
        RelicEffect::LowerLifeCost { amount } => RelicPhrase::LowerLifeCost { n: *amount },
        RelicEffect::StartBanished { count, filter } => RelicPhrase::StartBanished {
            n: *count,
            card: Cards(filter),
        },
        RelicEffect::HealAfterWin { amount } => RelicPhrase::HealAfterWin { n: *amount },
        RelicEffect::DrawOnFirstGraveyardBanish { count } => {
            RelicPhrase::DrawOnFirstGraveyardBanish { n: *count }
        }
        RelicEffect::FewerTributes { count } => RelicPhrase::FewerTributes { n: *count },
        RelicEffect::StartSet { count, filter } => RelicPhrase::StartSet {
            n: *count,
            card: Cards(filter),
        },
        RelicEffect::SendOnFirstLoss { count, filter } => RelicPhrase::SendOnFirstLoss {
            n: *count,
            card: Cards(filter),
        },
        RelicEffect::AtkBoost {
            amount,
            filter,
            life_at_most: None,
        } => RelicPhrase::AtkBoost {
            n: *amount,
            monster: Monsters(filter),
        },
        RelicEffect::AtkBoost {
            amount,
            filter,
            life_at_most: Some(life),
        } => RelicPhrase::AtkBoostAtLowLife {
            n: *amount,
            life: *life,
            monster: Monsters(filter),
        },
        RelicEffect::BurnOnGraveyardBanish { amount } => {
            RelicPhrase::BurnOnGraveyardBanish { n: *amount }
        }
        RelicEffect::HealOnLifePaid { amount } => RelicPhrase::HealOnLifePaid { n: *amount },
        RelicEffect::BurnOnLifePaid { amount } => RelicPhrase::BurnOnLifePaid { n: *amount },
        RelicEffect::DrawOnFirstLifePaid { count } => {
            RelicPhrase::DrawOnFirstLifePaid { n: *count }
        }
        RelicEffect::EnemyLessLife { percent } => RelicPhrase::EnemyLessLife { n: *percent },
        RelicEffect::CopyAddedCards => RelicPhrase::CopyAddedCards,
        RelicEffect::MoreShards { percent } => RelicPhrase::MoreShards { n: *percent },
        RelicEffect::MoreOffered { count } => RelicPhrase::MoreOffered { n: *count },
        RelicEffect::MorePicks { count } => RelicPhrase::MorePicks { n: *count },
        RelicEffect::ReminderDiscount { percent } => RelicPhrase::ReminderDiscount { n: *percent },
        RelicEffect::LifeCarried { percent } => RelicPhrase::LifeCarried { n: *percent },
        RelicEffect::WeakenFirstSummon { amount } => RelicPhrase::WeakenFirstSummon { n: *amount },
        RelicEffect::FullEnergyUnder { life } => RelicPhrase::FullEnergyUnder { life: *life },
        RelicEffect::DrawOnFirstLoss { count } => RelicPhrase::DrawOnFirstLoss { n: *count },
        RelicEffect::BurnOnFirstBanish { amount } => RelicPhrase::BurnOnFirstBanish { n: *amount },
        RelicEffect::HalveFirstBattleDamage => RelicPhrase::HalveFirstBattleDamage,
        RelicEffect::BoostOnFirstGraveyardLeave { amount } => {
            RelicPhrase::BoostOnFirstGraveyardLeave { n: *amount }
        }
        RelicEffect::HealUnder { life, amount } => RelicPhrase::HealUnder {
            n: *amount,
            life: *life,
        },
        RelicEffect::NegateFirstSpell => RelicPhrase::NegateFirstSpell,
        RelicEffect::SendOnFirstPower { count, filter } => RelicPhrase::SendOnFirstPower {
            n: *count,
            card: Cards(filter),
        },
        RelicEffect::EnergyOnPower { amount } => RelicPhrase::EnergyOnPower { n: *amount },
        RelicEffect::HealOnBanishedReturn { amount, filter } => RelicPhrase::HealOnBanishedReturn {
            n: *amount,
            card: Cards(filter),
        },
        RelicEffect::RecoverOnFirstPower { count, filter } => RelicPhrase::RecoverOnFirstPower {
            n: *count,
            card: Cards(filter),
        },
    })
}
