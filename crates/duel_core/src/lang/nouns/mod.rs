//! `data/lang/<code>/nouns.ron`: the archetype tags, the races and the nouns of filters, in one language. The cards and
//! the filters of `data/` hold the ids of the first two; every language has them all.

mod written;

use super::Language;
use super::phrases::Forms as Said;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The forms of a noun.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Forms {
    pub(crate) one: String,
    pub(crate) many: String,
}

pub(crate) type Group = BTreeMap<String, Forms>;

/// The forms of a noun the other words agree with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Gendered {
    pub(crate) one: String,
    pub(crate) many: String,
    #[serde(default)]
    pub(crate) feminine: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Nouns {
    pub(crate) tags: Group,
    pub(crate) races: Group,
    pub(crate) nouns: BTreeMap<String, Gendered>,
}

/// What a filter selects, its names apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Noun {
    Card,
    Monster,
    CortegeMonster,
    Trap,
    Spell,
    ContinuousSpell,
    FieldSpell,
    SpellOrTrap,
}

impl Noun {
    const ALL: [Noun; 8] = [
        Noun::Card,
        Noun::Monster,
        Noun::CortegeMonster,
        Noun::Trap,
        Noun::Spell,
        Noun::ContinuousSpell,
        Noun::FieldSpell,
        Noun::SpellOrTrap,
    ];

    fn id(self) -> &'static str {
        match self {
            Noun::Card => "card",
            Noun::Monster => "monster",
            Noun::CortegeMonster => "cortege_monster",
            Noun::Trap => "trap",
            Noun::Spell => "spell",
            Noun::ContinuousSpell => "continuous_spell",
            Noun::FieldSpell => "field_spell",
            Noun::SpellOrTrap => "spell_or_trap",
        }
    }
}

/// A form of an id; one that nothing names (made by a test) reads as it is.
fn form<'a>(group: &'a Group, id: &'a str, plural: bool) -> &'a str {
    match group.get(id) {
        Some(f) if plural => &f.many,
        Some(f) => &f.one,
        None => id,
    }
}

impl Language {
    /// An archetype tag: "Gleaner", "Gleaners".
    pub(crate) fn tag<'a>(&'a self, id: &'a str, plural: bool) -> &'a str {
        form(&self.nouns.tags, id, plural)
    }

    /// A race: "Winged Beast", "Winged Beasts".
    pub(crate) fn race<'a>(&'a self, id: &'a str, plural: bool) -> &'a str {
        form(&self.nouns.races, id, plural)
    }

    pub(crate) fn noun(&self, noun: Noun) -> Said {
        let id = noun.id();
        match self.nouns.nouns.get(id) {
            Some(g) => Said {
                one: g.one.clone(),
                many: g.many.clone(),
                feminine: g.feminine,
            },
            None => named(id, id),
        }
    }

    pub(crate) fn tag_forms(&self, id: &str) -> Said {
        named(self.tag(id, false), self.tag(id, true))
    }

    pub(crate) fn race_forms(&self, id: &str) -> Said {
        named(self.race(id, false), self.race(id, true))
    }
}

/// The forms of a name: nothing agrees with its gender.
fn named(one: &str, many: &str) -> Said {
    Said {
        one: one.to_owned(),
        many: many.to_owned(),
        feminine: false,
    }
}

/// What is wrong in the nouns of filters.
pub(crate) fn check_nouns(nouns: &BTreeMap<String, Gendered>) -> Vec<String> {
    let mut out = Vec::new();
    for id in Noun::ALL.map(Noun::id) {
        if !nouns.contains_key(id) {
            out.push(format!("no noun '{id}'"));
        }
    }
    for (id, g) in nouns {
        if !Noun::ALL.iter().any(|n| n.id() == id) {
            out.push(format!("no filter has the noun '{id}'"));
        }
        if g.one.is_empty() || g.many.is_empty() {
            out.push(format!("the noun '{id}' has an empty form"));
        }
    }
    out
}
