//! Relics, events and the questions of a fight.

use super::Cards;
use crate::lang::phrases::phrases;

phrases! { "Relic";
/// Whole sentences.
pub(crate) enum RelicPhrase<'a> {
    StartInGraveyard { n: u8, card: Cards<'a> },
    EnergyOnCortegeSummon { n: u32 },
    LowerMillCost { n: u8 },
    HealAtStart { n: i32 },
    ReduceFirstBattleDamage { n: i32 },
    BoostFirstSummon { n: i32 },
    DrawOnFirstTurn { n: u8 },
    HealOnFirstLoss { n: i32 },
    WeakenEnemies { n: i32 },
    LowerLifeCost { n: i32 },
    StartBanished { n: u8, card: Cards<'a> },
    HealAfterWin { n: i32 },
    DrawOnFirstGraveyardBanish { n: u8 },
}}

phrases! { "Outcome";
/// What a choice does: whole sentences.
pub(crate) enum OutcomePhrase {
    LoseLife { n: i32 },
    RecoverLife { n: i32 },
    RemoveCard,
    AddCard { card: String },
    PickStaple { n: usize },
    UnlockPower,
    GenericRelic,
    SwapCard { n: usize },
    PickRare { n: usize },
    GainCurse,
    GainShards { min: u32, max: u32 },
    Nothing,
}}

phrases! { "Gain";
/// What the run got: whole sentences.
pub(crate) enum GainPhrase {
    FullLife,
    LifeLost { n: i32 },
    LifeRecovered { n: i32 },
    CardRemoved { card: String },
    CardAdded { card: String },
    CardSwapped { from: String, to: String },
    /// `action`: what it does, a sentence.
    PowerUnlocked { power: String, action: String },
    /// `PowerUnlocked`, for a power that doesn't exist anymore.
    PowerUnknown { power: String },
    /// Every power is owned: a card reward instead.
    CardReward,
    /// Nothing to find.
    EveryRelic,
    /// `text`: what it does, a sentence.
    RelicFound { relic: String, text: String },
    /// `RelicFound`, for a relic that doesn't exist anymore.
    RelicUnknown { relic: String },
    ShardsFound { n: u32 },
    /// No card to swap or to take.
    Nothing,
}}

phrases! { "Window";
pub(crate) enum WindowPhrase {
    AttackDirect { card: String },
    Attack { card: String, target: String },
    MonsterEffect { card: String },
    OwnDestroyed { card: String },
    OpponentSpecialSummoned { card: String },
}}

phrases! { "Prompt";
pub(crate) enum PromptPhrase {
    /// A mandatory effect.
    ChooseTarget { card: String },
    UseEffect { card: String },
    UseEffectCost { card: String, cost: String },
    PickToHand { card: String },
    PickToGraveyard { card: String },
    PickToSummon { card: String },
    PickToSet { card: String },
    PickAny { card: String },
    /// The `card` of a pick that no card and no known power asks.
    SomePower,
    DiscardForCost { card: String, n: u8 },
    BanishForCost { card: String, n: u8 },
    ShuffleBackForCost { card: String, n: u8 },
    TributeForCost { card: String, n: u8 },
    BanishFieldForCost { card: String, n: u8 },
    /// Reprise: `n` more at most.
    Recycle { card: String, n: u8 },
    /// An enemy effect lets you choose what it does.
    ChooseOne { card: String },
    /// The labels of its options.
    TakeDamage { n: i32 },
    ComesBack { card: String },
}}
