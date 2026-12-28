//! The card's type, and what is always written the same way.

use crate::card::{CardDef, Emerge, Kind};
use crate::lang::Language;
use crate::lang::phrases::{CardPhrase, KindPhrase};

/// "Cortege-1", "Magie continue": the card's type.
pub fn kind_text(l: &Language, d: &CardDef) -> String {
    l.say(match d.kind {
        Kind::Monster if d.herald => KindPhrase::Herald,
        Kind::Monster => KindPhrase::Monster,
        Kind::Spell => KindPhrase::Spell,
        Kind::QuickSpell => KindPhrase::QuickSpell,
        Kind::ContinuousSpell => KindPhrase::ContinuousSpell,
        Kind::FieldSpell => KindPhrase::FieldSpell,
        Kind::EquipSpell => KindPhrase::EquipSpell,
        Kind::Trap => KindPhrase::Trap,
        Kind::Cortege => KindPhrase::Cortege {
            n: d.cortege_rating,
        },
        Kind::Effigy => KindPhrase::Effigy,
        Kind::Accord => KindPhrase::Accord,
        Kind::Amalgam => KindPhrase::Amalgam,
    })
}

/// How a monster set face-down comes out.
pub(super) fn burrow(e: Emerge) -> CardPhrase {
    match e {
        Emerge::Attacked => CardPhrase::BurrowAttacked,
        Emerge::AllyDestroyed => CardPhrase::BurrowAllyDestroyed,
        Emerge::TurnStart => CardPhrase::BurrowTurnStart,
    }
}
