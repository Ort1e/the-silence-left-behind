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

/// "At the start of each fight, recover 300 Life Points."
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
    })
}
