//! Filters and zones, and the values that a filter gives a phrase.

use crate::lang::phrases::{Field, Forms, Implied, Many, Value, ValueKind, phrases};
use crate::lang::{Language, Noun};

/// What a filter selects, in words: `describe` says how.
pub(crate) trait Selected {
    /// `default`: the noun if the filter doesn't set it.
    fn forms(&self, l: &Language, default: Noun) -> Forms;
}

/// Cards of any kind, unless the filter sets it.
pub(crate) struct Cards<'a>(pub &'a dyn Selected);

impl Field for Cards<'_> {
    const KIND: ValueKind = ValueKind::Noun;
    fn value(self, l: &Language) -> Value {
        Value::Noun(self.0.forms(l, Noun::Card))
    }
}

/// Monsters.
pub(crate) struct Monsters<'a>(pub &'a dyn Selected);

impl Field for Monsters<'_> {
    const KIND: ValueKind = ValueKind::Noun;
    fn value(self, l: &Language) -> Value {
        Value::Noun(self.0.forms(l, Noun::Monster))
    }
}

phrases! { "Filter";
/// `Bare...`: the filter sets no kind, its noun is implied.
pub(crate) enum FilterPhrase {
    Tag { n: Many, tag: Forms, noun: Forms },
    Race { n: Many, race: Forms, noun: Forms },
    Both { n: Many, tag: Forms, race: Forms, noun: Forms },
    BareTag { n: Many, tag: Forms, noun: Implied },
    /// Any card of an archetype, where `BareTag` is a monster.
    BareTagCard { n: Many, tag: Forms, noun: Implied },
    BareRace { n: Many, race: Forms, noun: Implied },
    BareBoth { n: Many, tag: Forms, race: Forms, noun: Implied },
    NotCortege { filter: String },
    Or { first: String, second: String },
}}

phrases! { "Zones";
pub(crate) enum ZonesPhrase {
    Any { n: Many },
    Monster { n: Many },
    SpellTrap { n: Many },
    FaceDown { n: Many },
}}
