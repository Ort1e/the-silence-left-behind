//! The nouns of a language against the tags, races and filters of the content.

use crate::content::Content;
use crate::files::{Files, parse};
use crate::lang::Lang;
use crate::lang::nouns::{Group, Nouns, check_nouns};
use std::collections::BTreeMap;

/// The ids of a group, with a place that uses each.
#[derive(Default)]
struct Uses<'a> {
    cards: BTreeMap<&'a str, String>,
    filters: BTreeMap<&'a str, String>,
}

impl Uses<'_> {
    /// What is wrong in `group` for them.
    fn check(&self, group: &Group, what: &str) -> Vec<String> {
        let mut out = Vec::new();
        for (id, place) in self.cards.iter().chain(&self.filters) {
            if !group.contains_key(*id) {
                out.push(format!("no {what} '{id}' ({place})"));
            }
        }
        for (id, f) in group {
            if !self.cards.contains_key(id.as_str()) {
                out.push(format!("no card has the {what} '{id}'"));
            }
            if f.one.is_empty() || f.many.is_empty() {
                out.push(format!("the {what} '{id}' has an empty form"));
            }
        }
        out
    }
}

impl Nouns {
    /// The nouns of a language: those the cards of `c` have, no other, with all their forms.
    pub(crate) fn load(files: &Files, lang: Lang, c: &Content) -> Result<Nouns, String> {
        let path = lang.file("nouns.ron");
        let nouns: Nouns = parse(files, &path)?;
        let (mut tags, mut races) = (Uses::default(), Uses::default());
        for (card, d) in c.cards.cards.iter().enumerate() {
            let place = || c.place(card);
            for id in &d.archetypes {
                tags.cards.entry(id).or_insert_with(place);
            }
            if let Some(id) = &d.race {
                races.cards.entry(id).or_insert_with(place);
            }
        }
        let all = c.filters();
        for (place, f) in &all {
            for f in f.all() {
                if let Some(id) = &f.archetype {
                    tags.filters.entry(id).or_insert_with(|| place.clone());
                }
                if let Some(id) = &f.race {
                    races.filters.entry(id).or_insert_with(|| place.clone());
                }
            }
        }
        let mut wrong = tags.check(&nouns.tags, "tag");
        wrong.extend(races.check(&nouns.races, "race"));
        wrong.extend(check_nouns(&nouns.nouns));
        let at = files.name(&path);
        let wrong: Vec<String> = wrong.iter().map(|w| format!("{at}: {w}")).collect();
        match wrong.is_empty() {
            true => Ok(nouns),
            false => Err(wrong.join("\n")),
        }
    }
}
