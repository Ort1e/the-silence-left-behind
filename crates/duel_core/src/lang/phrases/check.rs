//! A phrase against its key.

use super::syntax::{Part, parts};
use super::value::{Form, named};
use super::{Mood, ValueKey, ValueKind};
use crate::lang::keys::{Key, placeholders};

/// What is wrong in the phrase of a key. Every way to read it (mood, one or many, gender) has every value.
pub(super) fn wrong(key: &Key<ValueKey>, phrase: &str) -> Vec<String> {
    if phrase.is_empty() {
        return vec!["is empty".into()];
    }
    let parts = match parts(phrase) {
        Ok(parts) => parts,
        Err(e) => return vec![e],
    };
    let values: Vec<_> = key.values.iter().map(|v| (v.name, v.kind)).collect();
    let mut out = unknown(&parts, &values);
    if !out.is_empty() {
        return out;
    }
    for v in key.values.iter().filter(|v| v.required) {
        if READINGS.iter().any(|r| !r.writes(v, &parts, &values)) {
            out.push(format!("doesn't always have the value '{}'", v.name));
        }
    }
    out
}

/// The values that the key doesn't have, or not in this form.
fn unknown(parts: &[Part], values: &[(&str, ValueKind)]) -> Vec<String> {
    let mut out = Vec::new();
    for part in parts {
        let texts = match part {
            Part::Text(text) => vec![*text],
            Part::Mood(first, second) => vec![*first, *second],
            Part::Choice(by, first, second) => {
                let agrees =
                    |(name, kind): &(&str, ValueKind)| name == by && *kind != ValueKind::Text;
                if !values.iter().any(agrees) {
                    out.push(format!("has no value '{by}' to agree with"));
                }
                vec![*first, *second]
            }
        };
        for name in texts.into_iter().flat_map(placeholders) {
            if named(name, values).is_none() {
                out.push(format!("has no value '{name}'"));
            }
        }
    }
    out
}

/// A way to read a phrase.
struct Reading {
    mood: Mood,
    many: bool,
    feminine: bool,
}

const READINGS: [Reading; 8] = {
    const fn reading(mood: Mood, many: bool, feminine: bool) -> Reading {
        Reading {
            mood,
            many,
            feminine,
        }
    }
    [
        reading(Mood::Do, false, false),
        reading(Mood::Do, false, true),
        reading(Mood::Do, true, false),
        reading(Mood::Do, true, true),
        reading(Mood::Can, false, false),
        reading(Mood::Can, false, true),
        reading(Mood::Can, true, false),
        reading(Mood::Can, true, true),
    ]
};

impl Reading {
    fn writes(&self, v: &ValueKey, parts: &[Part], values: &[(&str, ValueKind)]) -> bool {
        parts.iter().any(|part| {
            let text = match part {
                Part::Text(text) => *text,
                Part::Mood(imperative, infinitive) => match self.mood {
                    Mood::Do => imperative,
                    Mood::Can => infinitive,
                },
                Part::Choice(by, first, second) => {
                    let noun = values.contains(&(*by, ValueKind::Noun));
                    // "[n:a card|{n} cards]": one needs no number.
                    if *by == v.name && !noun && !self.many {
                        return true;
                    }
                    let other = if noun { self.feminine } else { self.many };
                    if other { second } else { first }
                }
            };
            placeholders(text).into_iter().any(|name| {
                let found = named(name, values);
                found.is_some_and(|(at, form, _)| {
                    values[at].0 == v.name || (form == Form::What && v.name == "n" && !self.many)
                })
            })
        })
    }
}
