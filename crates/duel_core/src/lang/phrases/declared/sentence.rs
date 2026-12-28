//! An effect's sentence: its trigger, its cost, what it takes to summon.

use super::{Cards, Monsters};
use crate::lang::phrases::phrases;

phrases! { "Sentence";
pub(crate) enum SentencePhrase {
    /// A sentence and its period.
    End { text: String },
    /// What an effect costs: a line of its own.
    CostLine { cost: String },
    /// What it does: a line of its own.
    EffectLine { effect: String },
    /// Two parts of a header.
    Join { first: String, second: String },
    /// A header its controller may ignore.
    Optional { text: String },
    /// The header of a lasting effect.
    Permanent,
    OncePerTurn,
    OncePerFight,
    /// `Effect::if_life_at_most`.
    IfLifeAtMost { n: i32 },
    /// The first line of a block on a card with several.
    Numbered { n: u8, text: String },
    /// Two costs of one effect.
    AndCost { first: String, second: String },
    /// The cost of an effect used from the graveyard.
    BanishThisCard,
    /// Two effects of one trigger, read as one: the first, then the second.
    Then { first: String, second: String },
    /// `SelfAtk` that doesn't last.
    ThisTurn { effect: String },
}}

phrases! { "Trigger";
/// When an effect happens, as its header says it.
pub(crate) enum TriggerPhrase {
    WhenEnemyAttacks,
    /// `WhenEnemyAttacks`, for a monster that evades.
    Evade,
    WhenEnemyMonsterEffect,
    WhenEnemySpell,
    OnSummon,
    OnEmerge,
    OnAllySummoned,
    OnAllyDestroyed,
    OnBanished,
    BanishedIgnition,
    BanishedQuick,
    WhenMilled,
    WhenOpponentMilled,
    AtTurnStart,
    TagIn,
    BanishFromGraveyard,
    Ignition,
    Quick,
    WouldBeDestroyed,
    WhenOwnMonsterDestroyed,
    WhenOpponentSpecialSummons,
    WhenOwnMonsterDestroysByBattle,
    OnLifePaid,
    OnLifeRegained,
    WhenDrawn,
    WhenAttacked,
}}

phrases! { "Cost";
pub(crate) enum CostPhrase<'a> {
    Banish { n: u8, card: Cards<'a> },
    ShuffleBanished { n: u8, card: Cards<'a> },
    Discard { n: u8, card: Cards<'a> },
    Tribute { n: u8, monster: Monsters<'a> },
    Mill { n: u8 },
    Life { n: i32 },
    BanishField { n: u8, monster: Monsters<'a> },
    Detach { n: u8 },
}}

phrases! { "Materials";
pub(crate) enum MaterialsPhrase<'a> {
    Base { n: u8, monster: Monsters<'a> },
    SameLevel { materials: String },
    WithOne { materials: String, monster: Monsters<'a> },
    Or { first: String, second: String },
    /// `n` monsters with the herald.
    Accord { n: u8, monster: Monsters<'a>, level: u8 },
}}
