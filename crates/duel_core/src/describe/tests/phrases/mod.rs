//! Every phrase of the card text in every language, as written in `golden.txt`: each variant, imperative and
//! infinitive, one and many. Names of cards, powers and relics are left out (`{card}`).
//!
//! A phrase changed on purpose: `cargo test -p duel_core phrases -- --ignored`, then read the diff of `golden.txt`.

mod actions;
mod cards;
mod nouns;
mod others;
mod questions;

use crate::card::{CardDef, Effect, Filter};
use crate::lang::Language;
use crate::{Content, Lang};
use std::collections::BTreeSet;
use std::fmt::{Debug, Write};
use std::path::Path;

/// A list with samples of every variant: one left out doesn't compile.
macro_rules! every {
    ($type:ty: $($variant:pat => [$($sample:expr),+ $(,)?]),+ $(,)?) => {{
        #[expect(dead_code, reason = "never called: its match only checks the samples")]
        fn exhaustive(x: &$type) {
            match x { $($variant => {}),+ }
        }
        vec![$($($sample),+),+]
    }};
}
use every;

/// The phrases by name, in the order they are added.
struct Book {
    content: Content,
    text: String,
    names: BTreeSet<String>,
}

impl Book {
    fn new() -> Book {
        Book {
            content: Content::load_default().expect("data/ should load"),
            text: String::new(),
            names: BTreeSet::new(),
        }
    }

    fn add(&mut self, name: &str, say: impl Fn(&Language) -> String) {
        assert!(self.names.insert(name.to_owned()), "{name} twice");
        self.text.push_str(name);
        self.text.push('\n');
        for lang in Lang::ALL {
            let said = say(self.content.language(lang));
            // A line a phrase: the card's own line breaks are written out.
            let said = said.replace('\n', "\\n");
            // Writing to a String can't fail.
            let _ = writeln!(self.text, "  {}: {said}", lang.code());
        }
    }

    /// A free name for a sample: "Action.Draw.2". Only its variant is named: ids can change.
    fn name(&self, group: &str, sample: &impl Debug) -> String {
        let all = format!("{sample:?}");
        let variant = all.split(|c: char| !c.is_alphanumeric()).next();
        let start = format!("{group}.{}", variant.unwrap_or_default());
        let free = (1..).map(|n| format!("{start}.{n}"));
        let mut free = free.filter(|n| !self.names.contains(n));
        free.next().expect("numbers don't end")
    }
}

/// A name that takes no plural in English, and one that does.
const TAG: &str = "dirgewrought";
const PLURAL_TAG: &str = "gleaner";
const RACE: &str = "machine";

fn any() -> Filter {
    Filter::default()
}

fn tag(archetype: &str) -> Filter {
    Filter {
        archetype: Some(archetype.to_owned()),
        ..any()
    }
}

fn race() -> Filter {
    Filter {
        race: Some(RACE.to_owned()),
        ..any()
    }
}

fn effect(trigger: &str, action: crate::card::Action) -> Effect {
    let text = format!("(trigger: {trigger}, action: NegateAttack)");
    Effect {
        action,
        ..ron::from_str(&text).expect("an effect")
    }
}

/// A card of this kind, with nothing else.
fn card(kind: &str) -> CardDef {
    let text = format!(r#"(id: "x", kind: {kind})"#);
    ron::from_str(&text).expect("a card")
}

fn all() -> String {
    let mut book = Book::new();
    nouns::add(&mut book);
    actions::add(&mut book);
    cards::add(&mut book);
    others::add(&mut book);
    questions::add(&mut book);
    book.text
}

#[test]
fn every_phrase_is_as_written() {
    let golden = include_str!("golden.txt");
    let now = all();
    let mut name = "";
    let (mut was, mut is) = (golden.lines(), now.lines());
    loop {
        let (a, b) = (was.next(), is.next());
        name = a.filter(|l| !l.starts_with(' ')).unwrap_or(name);
        assert_eq!(a, b, "golden.txt (left) and the phrases, at {name}");
        if a.is_none() {
            return;
        }
    }
}

#[test]
#[ignore = "writes golden.txt"]
fn write_the_phrases() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/describe/tests/phrases");
    std::fs::write(dir.join("golden.txt"), all()).expect("written");
}
