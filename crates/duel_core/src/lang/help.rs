//! `<lang>/help.ron`: the words of the help screen, by section (`data/help.ron`). A line may hold `{hand_limit}` and
//! the other numbers of `rules.ron`, or `{card:<id>}`, a card's name.

use super::written::Written;
use crate::Lang;
use crate::files::{Files, parse};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HelpSectionWords {
    pub title: String,
    pub intro: String,
    /// The sentence of each line, by its scenario.
    pub rules: BTreeMap<String, String>,
    /// What the player has just seen once the line's "Show me" is played, by scenario.
    pub results: BTreeMap<String, String>,
}

/// The words of every section, by id.
pub type HelpWords = BTreeMap<String, HelpSectionWords>;

/// `<lang>/help.ron`, if the language has one: what isn't translated reads in English (`devtools check` wants
/// the English whole).
pub(crate) fn load(files: &Files, lang: Lang) -> Result<HelpWords, String> {
    let path = lang.file("help.ron");
    match files.exists(&path) {
        true => parse(files, &path),
        false => Ok(HelpWords::default()),
    }
}

pub(crate) fn written(words: &HelpWords, out: &mut Written) {
    for (id, s) in words {
        out.add("help", &format!("{id}.title"), &s.title);
        out.add("help", &format!("{id}.intro"), &s.intro);
        for (rule, sentence) in &s.rules {
            out.add("help", &format!("{id}.{rule}"), sentence);
        }
        for (rule, sentence) in &s.results {
            out.add("help", &format!("{id}.{rule}.result"), sentence);
        }
    }
}
