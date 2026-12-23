//! `data/lang/<code>/describe.ron`: the phrases of the card text, in one language. The code that turns a card into
//! phrases is in `describe`; the keys and their values are declared in `declared/` (`phrases!`), checked when the
//! game loads.

mod check;
mod declared;
mod syntax;
mod value;

pub(crate) use declared::*;
pub(crate) use value::{Field, Forms, Implied, Many, Value, ValueKey, ValueKind};

use super::keys::{Key, fill};
use super::written::Written;
use super::{Lang, Language, Texts};
use crate::files::{Files, parse};
use crate::util::capitalize;
use declared::phrase_keys;
use syntax::{Part, parts};
use value::{Form, named};

/// The form of the verbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    /// "piochez"
    Do,
    /// "piocher", after "vous pouvez" or between brackets.
    Can,
}

/// A key with its values: what one phrase needs.
pub(crate) struct Line {
    pub group: &'static str,
    pub name: &'static str,
    pub values: Vec<(&'static str, Value)>,
}

/// Something a card can say.
pub(crate) trait Phrase {
    fn line(self, l: &Language) -> Line;
}

/// Declares the keys of a group of `data/lang/<code>/describe.ron`: one variant per phrase, one field per value.
macro_rules! phrases {
    ($group:literal; $(#[$doc:meta])* $vis:vis enum $name:ident $(<$life:lifetime>)? {
        $( $(#[$vdoc:meta])* $v:ident $( { $( $f:ident : $t:ty ),* $(,)? } )? ),* $(,)?
    }) => {
        $(#[$doc])*
        $vis enum $name $(<$life>)? {
            $( $(#[$vdoc])* $v $( { $( $f: $t ),* } )? ),*
        }

        impl $(<$life>)? $name $(<$life>)? {
            pub(crate) const KEYS: &'static [$crate::lang::keys::Key<$crate::lang::phrases::ValueKey>] = &[
                $( $crate::lang::keys::Key {
                    group: $group,
                    name: stringify!($v),
                    values: &[ $( $( $crate::lang::phrases::ValueKey {
                        name: stringify!($f),
                        kind: <$t as $crate::lang::phrases::Field>::KIND,
                        required: <$t as $crate::lang::phrases::Field>::REQUIRED,
                    } ),* )? ],
                } ),*
            ];
        }

        impl $(<$life>)? $crate::lang::phrases::Phrase for $name $(<$life>)? {
            fn line(self, _l: &$crate::lang::Language) -> $crate::lang::phrases::Line {
                match self {
                    $( $name::$v $( { $( $f ),* } )? => $crate::lang::phrases::Line {
                        group: $group,
                        name: stringify!($v),
                        values: vec![ $( $( (
                            stringify!($f),
                            $crate::lang::phrases::Field::value($f, _l),
                        ) ),* )? ],
                    } ),*
                }
            }
        }
    };
}
pub(crate) use phrases;

#[derive(Debug, Clone, Default)]
pub(crate) struct Phrases(Texts);

impl Phrases {
    /// The phrases of a language: every key, no other, each with its values.
    pub(crate) fn load(files: &Files, lang: Lang) -> Result<Phrases, String> {
        let path = lang.file("describe.ron");
        let table: Texts = parse(files, &path)?;
        let keys: Vec<&Key<ValueKey>> = phrase_keys().collect();
        let wrong = super::keys::check(&files.name(&path), &table, &keys, check::wrong);
        match wrong.is_empty() {
            true => Ok(Phrases(table)),
            false => Err(wrong.join("\n")),
        }
    }

    pub(crate) fn written(&self, out: &mut Written) {
        self.0.written("describe", out);
    }
}

impl Language {
    /// A phrase, its verbs in the imperative.
    pub(crate) fn say(&self, p: impl Phrase) -> String {
        self.say_in(p, Mood::Do)
    }

    pub(crate) fn say_in(&self, p: impl Phrase, mood: Mood) -> String {
        let line = p.line(self);
        let written = self.phrases.0.get(line.group, line.name);
        match written.and_then(|w| parts(w).ok()) {
            Some(parts) => line.read(&parts, mood),
            // `load` refuses this.
            None => format!("{}.{}", line.group, line.name),
        }
    }
}

impl Line {
    fn read(&self, parts: &[Part], mood: Mood) -> String {
        let fill = |text| fill(text, |name| self.value(name));
        let sides = parts.iter().map(|part| match part {
            Part::Text(text) => fill(text),
            Part::Mood(imperative, _) if mood == Mood::Do => fill(imperative),
            Part::Mood(_, infinitive) => fill(infinitive),
            Part::Choice(by, _, second) if self.second(by) => fill(second),
            Part::Choice(_, first, _) => fill(first),
        });
        sides.collect()
    }

    /// If a choice on this value takes its second side: many, feminine.
    fn second(&self, by: &str) -> bool {
        match self.values.iter().find(|(n, _)| *n == by) {
            Some((_, Value::Number(n))) => *n != 1,
            Some((_, Value::Count { many })) => *many,
            Some((_, Value::Noun(forms))) => forms.feminine,
            Some((_, Value::Text(_))) | None => false,
        }
    }

    fn value(&self, name: &str) -> Option<String> {
        let kinds: Vec<_> = self.values.iter().map(|(n, v)| (*n, v.kind())).collect();
        let (at, form, capital) = named(name, &kinds)?;
        let said = match (&self.values[at].1, form) {
            (Value::Number(n), _) => n.to_string(),
            (Value::Text(text), _) => text.clone(),
            (Value::Noun(f), Form::Many) => f.many.clone(),
            (Value::Noun(f), Form::What) if self.second("n") => f.many.clone(),
            (Value::Noun(f), _) => f.one.clone(),
            (Value::Count { .. }, _) => return None,
        };
        Some(if capital { capitalize(&said) } else { said })
    }
}

impl Value {
    fn kind(&self) -> ValueKind {
        match self {
            Value::Number(_) => ValueKind::Number,
            Value::Count { .. } => ValueKind::Count,
            Value::Noun(_) => ValueKind::Noun,
            Value::Text(_) => ValueKind::Text,
        }
    }
}

#[cfg(test)]
mod tests;
