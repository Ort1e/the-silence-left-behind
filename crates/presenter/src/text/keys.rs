//! From a key to its sentence.

use super::{
    Ask, Binder, Book, CardWord, Challenge, Collection, Console, Credits, Gear, Guide, Help, Hud,
    Journal, Menu, Notes, Notice, Options, Report, Route, Stop, Voice, told,
};
use duel_core::lang::keys as written;
use duel_core::lang::keys::placeholders;
use duel_core::{Content, Lang};

/// A key with its values: what one sentence needs.
pub struct Line {
    pub(super) group: &'static str,
    pub(super) name: &'static str,
    pub(super) values: Vec<(&'static str, String)>,
}

impl Line {
    pub(super) fn value(&self, name: &str) -> Option<String> {
        let found = self.values.iter().find(|(n, _)| *n == name);
        found.map(|(_, v)| v.clone())
    }
}

/// Something the player can be told.
pub trait Say {
    fn line(self, v: Voice) -> Line;
}

/// A key as declared: its name, and the names of its values.
pub(super) type Key = written::Key<&'static str>;

/// Declares the keys of a group of `data/lang/<code>/text.ron`: one variant per sentence, one field per `{value}`.
macro_rules! keys {
    ($group:literal; $(#[$doc:meta])* $vis:vis enum $name:ident {
        $( $(#[$vdoc:meta])* $v:ident $( { $( $f:ident : $t:ty ),* $(,)? } )? ),* $(,)?
    }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        $vis enum $name {
            $( $(#[$vdoc])* $v $( { $( $f: $t ),* } )? ),*
        }

        impl $name {
            pub(super) const KEYS: &[$crate::text::keys::Key] = &[
                $( $crate::text::keys::Key {
                    group: $group,
                    name: stringify!($v),
                    values: &[ $( $( stringify!($f) ),* )? ],
                } ),*
            ];
        }

        impl $crate::text::Say for $name {
            fn line(self, _: $crate::text::Voice) -> $crate::text::Line {
                match self {
                    $( $name::$v $( { $( $f ),* } )? => $crate::text::Line {
                        group: $group,
                        name: stringify!($v),
                        values: vec![ $( $( (stringify!($f), $f.to_string()) ),* )? ],
                    } ),*
                }
            }
        }
    };
}
pub(super) use keys;

fn all_keys() -> impl Iterator<Item = &'static Key> {
    let groups = [
        Menu::KEYS,
        Route::KEYS,
        Challenge::KEYS,
        Stop::KEYS,
        Gear::KEYS,
        Hud::KEYS,
        Ask::KEYS,
        Notice::KEYS,
        Options::KEYS,
        Binder::KEYS,
        Book::KEYS,
        Collection::KEYS,
        Notes::KEYS,
        Credits::KEYS,
        Help::KEYS,
        Guide::KEYS,
        Journal::KEYS,
        Console::KEYS,
        Report::KEYS,
        CardWord::KEYS,
        told::Sentence::KEYS,
    ];
    groups.into_iter().flatten()
}

/// The sentences of every language against the keys: none missing, none unknown, the same values.
pub fn check(c: &Content) -> Result<(), String> {
    let keys: Vec<_> = all_keys().collect();
    let values = |k: &Key, sentence: &str| {
        let (has, wants) = (placeholders(sentence), k.values.iter().copied().collect());
        let wrong = has != wants;
        let said = || format!("has the values {has:?}, not {wants:?}");
        Vec::from_iter(wrong.then(said))
    };
    let mut wrong = Vec::new();
    for lang in Lang::ALL {
        let file = lang.file("text.ron");
        wrong.extend(written::check(&file, &c.texts[&lang], &keys, values));
    }
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join("\n"))
    }
}
