//! What an effect costs.

use crate::card::Cost;
use crate::lang::Language;
use crate::lang::phrases::{Cards, CostPhrase, Monsters, Mood};

/// "banish 2 Machines from your graveyard", "bannir 2 monstres Machine de votre cimetière": between brackets, after
/// the name of its effect.
pub fn cost_text(l: &Language, c: &Cost) -> String {
    text(l, c, Mood::Can)
}

pub(super) fn text(l: &Language, c: &Cost, mood: Mood) -> String {
    let phrase = match c {
        Cost::Banish { count, filter } => CostPhrase::Banish {
            n: *count,
            card: Cards(filter),
        },
        Cost::ShuffleBanished { count, filter } => CostPhrase::ShuffleBanished {
            n: *count,
            card: Cards(filter),
        },
        Cost::Discard { count, filter } => CostPhrase::Discard {
            n: *count,
            card: Cards(filter),
        },
        Cost::Tribute { count, filter } => CostPhrase::Tribute {
            n: *count,
            monster: Monsters(filter),
        },
        Cost::Mill { count } => CostPhrase::Mill { n: *count },
        Cost::Life(n) => CostPhrase::Life { n: *n },
        Cost::Detach { count } => CostPhrase::Detach { n: *count },
        Cost::BanishField { count, filter } => CostPhrase::BanishField {
            n: *count,
            monster: Monsters(filter),
        },
    };
    l.say_in(phrase, mood)
}
