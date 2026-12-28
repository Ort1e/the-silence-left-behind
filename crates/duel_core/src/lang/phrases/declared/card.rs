//! What a card is: its kind, what is said of the whole card, its hint and its keywords.

use crate::lang::phrases::phrases;

phrases! { "Kind";
pub(crate) enum KindPhrase {
    Herald,
    Monster,
    Spell,
    QuickSpell,
    ContinuousSpell,
    FieldSpell,
    EquipSpell,
    Trap,
    Cortege { n: u8 },
    Effigy,
    Accord,
    Amalgam,
}}

phrases! { "Card";
/// Whole sentences.
pub(crate) enum CardPhrase {
    NoEffect,
    NoEffigyMaterial,
    InDefense,
    BurrowAttacked,
    BurrowAllyDestroyed,
    BurrowTurnStart,
}}

phrases! { "Hint";
pub(crate) enum HintPhrase {
    EmergesAttacked,
    EmergesAllyDestroyed,
    EmergesTurnStart,
    Attacks,
    Effects,
    Destruction,
    Summons,
}}

phrases! { "Keyword";
/// What each means, between brackets.
pub(crate) enum KeywordPhrase {
    Erode,
    TagOut,
    Emerge,
    Quick,
    EnemyQuick,
    Piercing,
    Herald,
    Vestiges,
    Pool,
    Set,
    Tribute,
    SpecialSummon,
    Banish,
    Mill,
    Negate,
    Material,
    Counter,
    DefensePosition,
    Cortege,
    Effigy,
    Accord,
    Amalgam,
}}

phrases! { "Forms";
/// How each keyword is written in a text, the forms apart by '/'.
pub(crate) enum FormsPhrase {
    Erode,
    TagOut,
    Emerge,
    Quick,
    Piercing,
    Herald,
    Vestiges,
    Pool,
    Set,
    Tribute,
    SpecialSummon,
    Banish,
    Mill,
    Negate,
    Material,
    Counter,
    DefensePosition,
    Cortege,
    Effigy,
    Accord,
    Amalgam,
}}
