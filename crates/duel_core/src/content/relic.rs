//! Relics (docs/design/game-design.md, "Rewards & powers"): passive bonuses owned for the whole
//! run. Class relics (`archetype.ron`) come from chests, generic ones (`generic.ron`) from events; the
//! text comes from `effect`, the name from `data/lang/<code>/`.

use crate::card::Filter;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelicDef {
    pub id: String,
    /// Designed, not implemented: never found, shows its written text.
    #[serde(default)]
    pub draft: bool,
    /// Never drawn: only an event that names it gives it (`EventOutcome::Relic`).
    #[serde(default)]
    pub event_only: bool,
    /// What it does; `None` only for a draft.
    #[serde(default)]
    pub effect: Option<RelicEffect>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RelicEffect {
    /// At the start of each fight, before the opening hand, send this many random matching
    /// cards from your deck to the graveyard.
    StartInGraveyard { count: u8, filter: Filter },
    /// The first time each turn you Cortege summon, gain this much power energy (up to the max).
    EnergyOnCortegeSummon { amount: u32 },
    /// Your erosion costs take this many more cards: more for your graveyard.
    RaiseMillCost { amount: u8 },
    /// At the start of each fight, recover this much life (up to the maximum).
    HealAtStart { amount: i32 },
    /// The first battle damage you take each fight is this much lower.
    ReduceFirstBattleDamage { amount: i32 },
    /// Your first monster summoned each turn (yours or the enemy's) gains ATK until the end of the turn.
    BoostFirstSummon { amount: i32 },
    /// Extra draws at the start of your first turn of each fight.
    DrawOnFirstTurn { count: u8 },
    /// The first time one of your monsters is destroyed each fight, recover this much life.
    HealOnFirstLoss { amount: i32 },
    /// Enemy monsters have this much less ATK until the end of the enemy's first turn.
    WeakenEnemies { amount: i32 },
    /// Your cards' life costs are this much lower (minimum 0).
    LowerLifeCost { amount: i32 },
    /// At the start of each fight, before the opening hand, banish this many random matching cards from your deck.
    /// Their `OnBanished` effects don't happen.
    StartBanished { count: u8, filter: Filter },
    /// After each won fight, the next fight starts this much higher in life, up to the maximum. A boss win heals
    /// nothing: the next biome's arrival already does.
    HealAfterWin { amount: i32 },
    /// The first time each fight you banish a card from your graveyard, draw this many cards.
    DrawOnFirstGraveyardBanish { count: u8 },
    /// Your tribute summons take this many fewer tributes.
    FewerTributes { count: u8 },
    /// At the start of each fight, before the opening hand, set this many random matching spells or traps from
    /// your deck.
    StartSet { count: u8, filter: Filter },
    /// The first time one of your monsters is destroyed each fight, send this many random matching cards from your
    /// deck to the graveyard.
    SendOnFirstLoss { count: u8, filter: Filter },
    /// Your matching face-up monsters have this much more ATK, only while your life is `life_at_most` or less if set.
    AtkBoost {
        amount: i32,
        #[serde(default)]
        filter: Filter,
        #[serde(default)]
        life_at_most: Option<i32>,
    },
    /// Each time you banish from your graveyard, the enemy takes this much damage.
    BurnOnGraveyardBanish { amount: i32 },
    /// Once per turn, when you pay life, recover this much.
    HealOnLifePaid { amount: i32 },
    /// Each time you pay life, the enemy takes this much damage.
    BurnOnLifePaid { amount: i32 },
    /// The first time each fight you pay life, draw this many cards.
    DrawOnFirstLifePaid { count: u8 },
    /// Enemies start each fight with this percent less life.
    EnemyLessLife { percent: u32 },
    /// Every card added to the run's deck joins it twice: not a Unique card, a card swap or an upgrade, and a
    /// Vestige only while there is room.
    CopyAddedCards,
    /// This percent more memory shards from fights and events.
    MoreShards { percent: u32 },
    /// Card rewards offer this many more cards.
    MoreOffered { count: u8 },
    /// Card rewards let you take this many more cards.
    MorePicks { count: u8 },
    /// Everything at the Reminder costs this percent less.
    ReminderDiscount { percent: u32 },
    /// This percent of the damage taken is carried to the next fight, in place of `rules.life.loss_percent`.
    LifeCarried { percent: u32 },
    /// The first monster the other side summons each fight has this much less ATK while it stays on the field.
    WeakenFirstSummon { amount: i32 },
    /// The first time each fight your life is under `life`, your power energy fills; a piloted side opens its next
    /// pool at its next turn.
    FullEnergyUnder { life: i32 },
    /// The first time one of your monsters is destroyed each fight, draw this many cards; a piloted side plays this
    /// many more spells or traps at its next turn.
    DrawOnFirstLoss { count: u8 },
    /// The first time one of your cards is banished each fight, the other side takes this much damage.
    BurnOnFirstBanish { amount: i32 },
    /// The first battle damage you take each fight is halved.
    HalveFirstBattleDamage,
    /// The first time a monster leaves your graveyard each fight, your monsters have this much more ATK until the
    /// end of the turn.
    BoostOnFirstGraveyardLeave { amount: i32 },
    /// The first time each fight your life is under `life`, recover `amount`.
    HealUnder { life: i32, amount: i32 },
    /// The first spell the other side plays each fight is negated.
    NegateFirstSpell,
    /// Your first Power each fight also sends this many random matching cards from your deck to the graveyard.
    SendOnFirstPower { count: u8, filter: Filter },
    /// Each Power you use gives back this much power energy.
    EnergyOnPower { amount: u32 },
    /// The first time each turn a banished matching monster comes back (to the field or the hand), recover this
    /// much life.
    HealOnBanishedReturn { amount: i32, filter: Filter },
    /// Your first Power each fight also returns this many of your banished matching cards to the hand.
    RecoverOnFirstPower { count: u8, filter: Filter },
}

impl RelicEffect {
    /// The cards it is about.
    pub fn filter(&self) -> Option<&Filter> {
        match self {
            RelicEffect::StartInGraveyard { filter, .. }
            | RelicEffect::StartBanished { filter, .. }
            | RelicEffect::StartSet { filter, .. }
            | RelicEffect::SendOnFirstLoss { filter, .. }
            | RelicEffect::SendOnFirstPower { filter, .. }
            | RelicEffect::HealOnBanishedReturn { filter, .. }
            | RelicEffect::RecoverOnFirstPower { filter, .. }
            | RelicEffect::AtkBoost { filter, .. } => Some(filter),
            RelicEffect::EnergyOnCortegeSummon { .. }
            | RelicEffect::RaiseMillCost { .. }
            | RelicEffect::HealAtStart { .. }
            | RelicEffect::ReduceFirstBattleDamage { .. }
            | RelicEffect::BoostFirstSummon { .. }
            | RelicEffect::DrawOnFirstTurn { .. }
            | RelicEffect::HealOnFirstLoss { .. }
            | RelicEffect::WeakenEnemies { .. }
            | RelicEffect::LowerLifeCost { .. }
            | RelicEffect::HealAfterWin { .. }
            | RelicEffect::DrawOnFirstGraveyardBanish { .. }
            | RelicEffect::FewerTributes { .. }
            | RelicEffect::BurnOnGraveyardBanish { .. }
            | RelicEffect::HealOnLifePaid { .. }
            | RelicEffect::BurnOnLifePaid { .. }
            | RelicEffect::DrawOnFirstLifePaid { .. }
            | RelicEffect::EnemyLessLife { .. }
            | RelicEffect::CopyAddedCards
            | RelicEffect::MoreShards { .. }
            | RelicEffect::MoreOffered { .. }
            | RelicEffect::MorePicks { .. }
            | RelicEffect::ReminderDiscount { .. }
            | RelicEffect::LifeCarried { .. }
            | RelicEffect::WeakenFirstSummon { .. }
            | RelicEffect::FullEnergyUnder { .. }
            | RelicEffect::DrawOnFirstLoss { .. }
            | RelicEffect::BurnOnFirstBanish { .. }
            | RelicEffect::HalveFirstBattleDamage
            | RelicEffect::BoostOnFirstGraveyardLeave { .. }
            | RelicEffect::HealUnder { .. }
            | RelicEffect::NegateFirstSpell
            | RelicEffect::EnergyOnPower { .. } => None,
        }
    }
}

impl RelicDef {
    /// It works: it can be found.
    pub fn implemented(&self) -> bool {
        !self.draft && self.effect.is_some()
    }
}
