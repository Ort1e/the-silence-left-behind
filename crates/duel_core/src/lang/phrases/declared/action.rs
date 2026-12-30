//! What an action does (`describe::action`).

use super::{Cards, Monsters};
use crate::lang::phrases::phrases;

phrases! { "Action";
pub(crate) enum ActionPhrase<'a> {
    SpecialSummonFromDeck { monster: Monsters<'a> },
    SpecialSummonFromGraveyard { monster: Monsters<'a> },
    SearchDeck { card: Cards<'a> },
    SendFromDeckToGraveyard { card: Cards<'a> },
    ShuffleUpTo { n: u8, card: Cards<'a> },
    ShuffleAll { card: Cards<'a> },
    /// `ShuffleAll`, whatever the cards are.
    ShuffleAllAny,
    ThenDraw { action: String, n: u8 },
    /// `ThenDraw`, only if `min` or more cards were shuffled.
    ThenDrawIfShuffled { action: String, min: u8, n: u8 },
    NegateAttack,
    SetAtk { n: i32 },
    SetDef { n: i32 },
    BoostAtk { monster: Monsters<'a>, n: i32 },
    BoostAllAtk { monster: Monsters<'a>, n: i32 },
    BoostDef { monster: Monsters<'a>, n: i32 },
    EquipAtk { n: i32 },
    /// `source`, `max`: of the group `Counter`; no `max` is written as nothing.
    CounterBoost { source: String, max: String, monster: Monsters<'a>, n: i32 },
    NextPoolEarly,
    EvadeAndTagOut,
    BurnOnBattleDestroy { n: i32 },
    Draw { n: u8 },
    NegateEffect,
    QuickGraveyardEffects { card: Cards<'a> },
    AddBanishedToHand { card: Cards<'a> },
    PickBanishedToHand { card: Cards<'a> },
    SetFromDeck { card: Cards<'a> },
    SetFromDeckOrGraveyard { card: Cards<'a> },
    /// `zones`: of the group `Zones`.
    Destroy { zones: String },
    DestroyUpTo { n: u8, zones: String },
    DestroyAll { zones: String },
    Banish { zones: String },
    AttachBanished { card: Cards<'a> },
    /// `OneOf`.
    Or { first: String, second: String },
    /// `OpponentChooses`: the options, joined by `Or`.
    OpponentChooses { options: String },
    DetachInstead,
    UnequipInstead,
    CortegeSummonFromGraveyard,
    CortegeSummonFewer,
    CortegeSummonBanished,
    TargetTurnAtk { n: i32 },
    BanishFromOpponentGraveyard,
    BanishTopOfDeck { n: u8 },
    MillTopOfDeck { n: u8 },
    MillSelf { n: u8 },
    AmalgamFromGraveyard,
    Burn { n: i32 },
    BurnIfOpponentNoMonsters { n: i32 },
    BurnHalfDestroyedAtk,
    Piercing,
    TurnBoostAtk { monster: Monsters<'a>, n: i32 },
    ExtraAttack,
    OneAttacker,
    CannotAttackThisTurn,
    HoldSummoned,
    DestroyNegated,
    NegateSpellTrap,
    BlockAttack,
    SummonFromPool { monster: Monsters<'a> },
    AmalgamSummon,
    HalveOpponentAtk,
    HalveAttackerAtk,
    ReturnAttackerOrHalve { n: u8 },
    BurnEachTurn { n: i32 },
    AttackToll { n: i32 },
    ReflectAttack,
    SpecialSummonSelf,
    MustNormalSummon,
    DestroySelf,
    FlipFaceDown,
    NegateMonster,
    /// Of 1 monster.
    Unearth,
    UnearthMany { n: u8 },
    BoostPerAlly { monster: Monsters<'a>, n: i32 },
    ProtectAllies { monster: Monsters<'a> },
    GainLife { n: i32 },
    /// `zones`: of the group `Zones`.
    ReturnToHand { zones: String },
    CannotAttackNextTurn,
    ReturnBanished,
    Accord,
    BanishFromDeck { monster: Monsters<'a> },
    /// `BanishFromDeck` as the enemy reads it: it has no deck.
    BanishFromPool { monster: Monsters<'a> },
    BanishFromOwnGraveyard { monster: Monsters<'a> },
    BanishDestroyed { monster: Monsters<'a> },
    BanishOpponentDestroyed { monster: Monsters<'a> },
    BoostOnReturn { n: i32 },
    SelfAtk { n: i32 },
    AddCounter { max: u8 },
    BurnCounters { n: i32 },
    DestroyAttacker,
}}

phrases! { "Counter";
/// What adds the counters of `CounterBoost`.
pub(crate) enum CounterPhrase {
    TagOut,
    OwnTurnStart,
    OwnSummon,
    Emerge,
    Returned,
    Banished,
    Milled,
    Max { n: u8 },
}}

phrases! { "Own";
/// A continuous action that reads differently on a monster than on a spell.
pub(crate) enum OwnPhrase<'a> {
    Piercing,
    BoostAtk { monster: Monsters<'a>, n: i32 },
    BoostDef { monster: Monsters<'a>, n: i32 },
    BoostPerAlly { monster: Monsters<'a>, n: i32 },
}}
