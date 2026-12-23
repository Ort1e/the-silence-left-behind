//! An effect's sentence: its trigger, its cost, what it takes to summon.

use super::{Cards, Monsters};
use crate::lang::phrases::phrases;

phrases! { "Sentence";
pub(crate) enum SentencePhrase {
    /// A sentence and its period.
    End { text: String },
    Cost { cost: String, effect: String },
    OncePerTurn { text: String },
    /// `OncePerTurn`, after an action that can say it itself.
    OncePerTurnSaid { text: String },
    OncePerFight { text: String },
    /// `Effect::if_life_at_most`.
    IfLifeAtMost { n: i32, effect: String },
    /// Two effects of one trigger, read as one: the first, then the second.
    Then { first: String, second: String },
    /// `SelfAtk` that doesn't last.
    ThisTurn { effect: String },
}}

phrases! { "Trigger";
/// Before an effect; `...Can`: its controller has the choice.
pub(crate) enum TriggerPhrase {
    WhenEnemyAttacks { effect: String },
    /// `WhenEnemyAttacks`, for a monster that evades.
    Evade { effect: String },
    WhenEnemyMonsterEffect { effect: String },
    WhenEnemySpell { effect: String },
    OnSummon { effect: String },
    OnSummonCan { effect: String },
    OnEmerge { effect: String },
    OnAllySummoned { effect: String },
    OnAllyDestroyed { effect: String },
    OnBanished { effect: String },
    BanishedIgnition { effect: String },
    BanishedQuick { effect: String },
    WhenMilled { effect: String },
    WhenOpponentMilled { effect: String },
    AtTurnStart { effect: String },
    TagIn { effect: String },
    BanishFromGraveyard { effect: String },
    Ignition { effect: String },
    Quick { effect: String },
    WouldBeDestroyed { effect: String },
    WhenOwnMonsterDestroyed { effect: String },
    WhenOpponentSpecialSummons { effect: String },
    WhenOwnMonsterDestroysByBattle { effect: String },
    OnLifePaid { effect: String },
    OnLifeRegained { effect: String },
    WhenDrawn { effect: String },
    WhenAttacked { effect: String },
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
