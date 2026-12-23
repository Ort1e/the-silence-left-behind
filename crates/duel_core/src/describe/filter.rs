//! The cards a filter selects, and the opponent's cards an effect can hit, as noun phrases.

use super::Noun;
use crate::card::{Filter, Zones};
use crate::lang::Language;
use crate::lang::phrases::{FilterPhrase, Forms, Implied, Many, Selected, ZonesPhrase};

/// The noun of the kind a filter sets.
fn set(f: &Filter) -> Option<Noun> {
    let kinds = [
        (f.cortege, Noun::CortegeMonster),
        (f.trap, Noun::Trap),
        (f.monster, Noun::Monster),
        (f.continuous, Noun::ContinuousSpell),
        (f.field_spell, Noun::FieldSpell),
        (f.spell, Noun::Spell),
        (f.spell_or_trap, Noun::SpellOrTrap),
    ];
    kinds.into_iter().find(|(set, _)| *set).map(|(_, n)| n)
}

/// The noun of a filter, set or not.
fn noun(f: &Filter, default: Noun) -> Noun {
    // Only monsters have a race.
    let implied = f.race.as_ref().map_or(default, |_| Noun::Monster);
    set(f).unwrap_or(implied)
}

/// The cards a filter selects: "Dirgewrought monster", "monstres Machine". `default` is its noun when it sets no kind.
pub(crate) fn filter_text(l: &Language, f: &Filter, default: Noun, plural: bool) -> String {
    let n = Many(plural);
    let tag = f.archetype.as_deref().map(|id| l.tag_forms(id));
    let race = f.race.as_deref().map(|id| l.race_forms(id));
    let forms = l.noun(noun(f, default));
    let bare = set(f).is_none();
    let phrase = match (tag, race) {
        (None, None) if plural => Err(forms.many),
        (None, None) => Err(forms.one),
        (Some(tag), None) if bare => {
            let noun = Implied(forms);
            Ok(match default {
                Noun::Card => FilterPhrase::BareTagCard { n, tag, noun },
                _ => FilterPhrase::BareTag { n, tag, noun },
            })
        }
        (None, Some(race)) if bare => Ok(FilterPhrase::BareRace {
            n,
            race,
            noun: Implied(forms),
        }),
        (Some(tag), Some(race)) if bare => Ok(FilterPhrase::BareBoth {
            n,
            tag,
            race,
            noun: Implied(forms),
        }),
        (Some(tag), None) => Ok(FilterPhrase::Tag {
            n,
            tag,
            noun: forms,
        }),
        (None, Some(race)) => Ok(FilterPhrase::Race {
            n,
            race,
            noun: forms,
        }),
        (Some(tag), Some(race)) => Ok(FilterPhrase::Both {
            n,
            tag,
            race,
            noun: forms,
        }),
    };
    let mut out = phrase.map_or_else(|noun| noun, |p| l.say(p));
    if f.not_cortege {
        out = l.say(FilterPhrase::NotCortege { filter: out });
    }
    for alt in &f.or {
        out = l.say(FilterPhrase::Or {
            first: out,
            second: filter_text(l, alt, default, plural),
        });
    }
    out
}

/// "card the opponent controls", "cartes contrôlées par l'adversaire".
pub(super) fn zones_text(l: &Language, z: Zones, many: bool) -> String {
    let n = Many(many);
    l.say(match z {
        Zones::Any => ZonesPhrase::Any { n },
        Zones::Monster => ZonesPhrase::Monster { n },
        Zones::SpellTrap => ZonesPhrase::SpellTrap { n },
        Zones::FaceDown => ZonesPhrase::FaceDown { n },
    })
}

/// A filter in a phrase, with its gender: that of its first noun.
fn forms(l: &Language, f: &Filter, default: Noun) -> Forms {
    Forms {
        one: filter_text(l, f, default, false),
        many: filter_text(l, f, default, true),
        feminine: l.noun(noun(f, default)).feminine,
    }
}

impl Selected for Filter {
    fn forms(&self, l: &Language, default: Noun) -> Forms {
        forms(l, self, default)
    }
}
