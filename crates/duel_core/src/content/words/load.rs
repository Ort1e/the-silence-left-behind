//! The words of a language for what the content holds: an id it doesn't have there is an error.

use crate::content::{Content, GENERIC};
use crate::files::{Files, parse};
use crate::lang::Lang;
use crate::lang::words::{
    ArchetypeWords, BiomeWords, Cards, EventWords, GenericWords, Names, Words,
};
use serde::Deserialize;
use std::collections::BTreeMap;

/// What an optional file holds.
fn read<T: Default + for<'de> Deserialize<'de>>(files: &Files, path: &str) -> Result<T, String> {
    if files.exists(path) {
        parse(files, path)
    } else {
        Ok(T::default())
    }
}

impl Words {
    /// The words of `lang` for what `c` holds; an id `c` doesn't have there is an error.
    pub(crate) fn load(files: &Files, lang: Lang, c: &Content) -> Result<Words, String> {
        let mut w = Words::default();
        for kind in ["archetypes", "enemies"] {
            for id in files.subfolders(&lang.file(kind))? {
                let known = match kind {
                    "archetypes" => c.archetype(&id).is_some(),
                    _ => c.enemy(&id).is_some(),
                };
                if !known {
                    return Err(format!("{}: '{id}' isn't in {kind}", lang.file(kind)));
                }
                let source = format!("{kind}/{id}");
                let path = lang.file(&format!("{source}/cards.ron"));
                w.add_cards(c, read(files, &path)?, &files.name(&path), &source)?;
            }
        }
        for a in &c.archetypes {
            let path = lang.file(&format!("archetypes/{}/archetype.ron", a.id));
            let mut words: ArchetypeWords = read(files, &path)?;
            let at = files.name(&path);
            let powers = std::mem::take(&mut words.powers);
            add_names(&mut w.powers, powers, &at, "power", |id| {
                a.powers.iter().any(|p| p.id == id)
            })?;
            let relics = std::mem::take(&mut words.relics);
            add_names(&mut w.relics, relics, &at, "relic", |id| {
                a.relics.iter().any(|r| r.id == id)
            })?;
            let drafts = std::mem::take(&mut words.drafts);
            add_names(&mut w.drafts, drafts, &at, "draft relic", |id| {
                a.relics.iter().any(|r| r.id == id && r.draft)
            })?;
            w.archetypes.insert(a.id.clone(), words);
        }
        for e in &c.enemies {
            let path = lang.file(&format!("enemies/{}/enemy.ron", e.id));
            w.enemies.insert(e.id.clone(), read(files, &path)?);
        }
        let path = lang.file("generic.ron");
        let generic: GenericWords = read(files, &path)?;
        let at = files.name(&path);
        w.add_cards(c, generic.staples, &at, GENERIC)?;
        add_names(&mut w.relics, generic.relics, &at, "relic", |id| {
            c.relics.iter().any(|r| r.id == id)
        })?;
        add_names(&mut w.drafts, generic.drafts, &at, "draft relic", |id| {
            c.relics.iter().any(|r| r.id == id && r.draft)
        })?;
        add_names(&mut w.gear, generic.gear, &at, "gear", |id| {
            c.piece(id).is_some()
        })?;
        add_names(&mut w.gear_sets, generic.gear_sets, &at, "gear set", |id| {
            c.gear_sets.iter().any(|s| s.id == id)
        })?;
        w.add_events(files, &lang.file("events.ron"), c)?;
        let path = lang.file("biomes.ron");
        let biomes: BTreeMap<String, BiomeWords> = read(files, &path)?;
        for (id, words) in biomes {
            if !c.biomes.iter().any(|b| b.id == id) {
                return Err(format!("{}: '{id}' isn't in biomes.ron", files.name(&path)));
            }
            w.biomes.insert(id, words);
        }
        Ok(w)
    }

    fn add_cards(&mut self, c: &Content, cards: Cards, at: &str, from: &str) -> Result<(), String> {
        for (id, words) in cards {
            let source = c.cards.find(&id).and_then(|x| c.card_source.get(&x));
            if source.is_none_or(|s| s != from) {
                return Err(format!("{at}: card '{id}' isn't in {from}"));
            }
            self.cards.insert(id, words);
        }
        Ok(())
    }

    fn add_events(&mut self, files: &Files, path: &str, c: &Content) -> Result<(), String> {
        let events: BTreeMap<String, EventWords> = read(files, path)?;
        for (id, words) in events {
            let at = format!("{}: event '{id}'", files.name(path));
            let Some(e) = c.event(&id) else {
                return Err(format!("{at} isn't in events.ron"));
            };
            let count = |at: &str, labels: &[String], page: Option<&str>| {
                let (has, wants) = (labels.len(), e.choices_on(page).len());
                match has == 0 || has == wants {
                    true => Ok(()),
                    false => Err(format!("{at} has {has} choices, not {wants}")),
                }
            };
            count(&at, &words.choices, None)?;
            for (page, w) in &words.pages {
                let at = format!("{at}, page '{page}'");
                if !e.pages.iter().any(|p| p.id == *page) {
                    return Err(format!("{at} isn't in events.ron"));
                }
                count(&at, &w.choices, Some(page))?;
            }
            self.events.insert(id, words);
        }
        Ok(())
    }
}

/// An id named twice would lose a name.
fn add_names(
    to: &mut BTreeMap<String, String>,
    names: Names,
    at: &str,
    what: &str,
    known: impl Fn(&str) -> bool,
) -> Result<(), String> {
    for (id, name) in names {
        if !known(&id) {
            return Err(format!("{at}: '{id}' isn't a {what}"));
        }
        if to.insert(id.clone(), name).is_some() {
            return Err(format!("{at}: '{id}' is already named"));
        }
    }
    Ok(())
}
