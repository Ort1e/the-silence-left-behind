//! The values of a phrase, and how a phrase names them.

use crate::lang::Language;

/// What a value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValueKind {
    /// Written, and agreed with.
    Number,
    /// Agreed with only.
    Count,
    /// One or many, and its gender.
    Noun,
    Text,
}

/// A value as declared by its key.
pub(crate) struct ValueKey {
    pub name: &'static str,
    pub kind: ValueKind,
    /// Every phrase writes it.
    pub required: bool,
}

/// The forms of a noun, or of a noun phrase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Forms {
    pub one: String,
    pub many: String,
    pub feminine: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum Value {
    Number(i64),
    Count { many: bool },
    Noun(Forms),
    Text(String),
}

/// The type of a value in the declaration of its key.
pub(crate) trait Field {
    const KIND: ValueKind;
    const REQUIRED: bool = true;
    fn value(self, l: &Language) -> Value;
}

macro_rules! numbers {
    ($($t:ty),+) => {
        $(impl Field for $t {
            const KIND: ValueKind = ValueKind::Number;
            fn value(self, _: &Language) -> Value {
                Value::Number(i64::from(self))
            }
        })+
    };
}
numbers!(u8, u32, i32);

impl Field for usize {
    const KIND: ValueKind = ValueKind::Number;
    fn value(self, _: &Language) -> Value {
        Value::Number(i64::try_from(self).unwrap_or(i64::MAX))
    }
}

/// Whether there are many: what the phrase agrees with, and needn't.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Many(pub bool);

impl Field for Many {
    const KIND: ValueKind = ValueKind::Count;
    const REQUIRED: bool = false;
    fn value(self, _: &Language) -> Value {
        Value::Count { many: self.0 }
    }
}

impl Field for String {
    const KIND: ValueKind = ValueKind::Text;
    fn value(self, _: &Language) -> Value {
        Value::Text(self)
    }
}

impl Field for Forms {
    const KIND: ValueKind = ValueKind::Noun;
    fn value(self, _: &Language) -> Value {
        Value::Noun(self)
    }
}

/// A noun that a language can leave out.
#[derive(Debug, Clone)]
pub(crate) struct Implied(pub Forms);

impl Field for Implied {
    const KIND: ValueKind = ValueKind::Noun;
    const REQUIRED: bool = false;
    fn value(self, _: &Language) -> Value {
        Value::Noun(self.0)
    }
}

/// A value as a phrase writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    /// The value, or one of its noun.
    Plain,
    Many,
    /// `{what}`: the only noun of the key, as many as its `n`.
    What,
}

/// What `{name}` is, of the values of a key: its place, its form, and if it is capitalized.
pub(super) fn named(name: &str, values: &[(&str, ValueKind)]) -> Option<(usize, Form, bool)> {
    let first = name.chars().next()?;
    let capital = first.is_uppercase();
    let lower = first.to_lowercase().collect::<String>() + &name[first.len_utf8()..];
    let find = |name: &str| values.iter().position(|(n, _)| *n == name);
    if let Some(at) = find(&lower) {
        let written = values[at].1 != ValueKind::Count;
        return written.then_some((at, Form::Plain, capital));
    }
    let is_noun = |at: &usize| values[*at].1 == ValueKind::Noun;
    if lower == "what" {
        let mut nouns = (0..values.len()).filter(is_noun);
        let only = nouns.next().filter(|_| nouns.next().is_none())?;
        find("n")?;
        return Some((only, Form::What, capital));
    }
    let at = lower.strip_suffix('s').and_then(find).filter(is_noun)?;
    Some((at, Form::Many, capital))
}
