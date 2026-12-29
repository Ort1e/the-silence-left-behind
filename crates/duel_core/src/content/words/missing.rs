//! The texts that the content needs and a language lacks.

use crate::content::{Content, GENERIC};
use crate::lang::words::{EventWords, Words};
use crate::lang::{Lang, Languages};
use std::collections::BTreeMap;

/// A text a language lacks: its file, whose, and what.
struct Missing {
    file: String,
    id: String,
    what: &'static str,
}

/// Looks texts up, and keeps those that aren't there.
#[derive(Default)]
struct Lacks(Vec<Missing>);

impl Lacks {
    fn need(&mut self, text: Option<&String>, file: &str, id: &str, what: &'static str) {
        if text.is_none_or(|s| s.is_empty()) {
            let (file, id) = (file.to_owned(), id.to_owned());
            self.0.push(Missing { file, id, what });
        }
    }
}

impl Words {
    /// The classes' own texts, and their powers' names.
    fn missing_classes(&self, c: &Content, optional: &Words, out: &mut Lacks) {
        for a in &c.archetypes {
            let file = format!("archetypes/{}/archetype.ron", a.id);
            let words = self.archetype(&a.id);
            out.need(words.map(|w| &w.name), &file, &a.id, "name");
            let has = optional.archetype(&a.id);
            // Only those the English file gives.
            let texts = [
                (has.map(|w| &w.intro), words.map(|w| &w.intro), "intro"),
                (has.map(|w| &w.title), words.map(|w| &w.title), "title"),
                (
                    has.map(|w| &w.presentation),
                    words.map(|w| &w.presentation),
                    "presentation",
                ),
            ];
            for (english, text, field) in texts {
                if english.is_some_and(|t| !t.is_empty()) {
                    out.need(text, &file, &a.id, field);
                }
            }
            for p in &a.powers {
                out.need(self.powers.get(&p.id), &file, &p.id, "name");
            }
        }
    }

    /// What isn't there of everything the player can read. `drafts`: theirs too. `optional`: the English,
    /// for the texts that a card or a class may not have (the others don't look at it).
    fn missing(&self, c: &Content, drafts: bool, optional: &Words) -> Vec<Missing> {
        let mut out = Lacks::default();
        for (id, d) in c.cards.cards.iter().enumerate() {
            if d.draft && !drafts {
                continue;
            }
            let file = match c.card_source.get(&id).map_or("", String::as_str) {
                GENERIC => "generic.ron".to_owned(),
                s => format!("{s}/cards.ron"),
            };
            let words = self.card(&d.id);
            out.need(words.map(|w| &w.name), &file, &d.id, "name");
            if optional.card(&d.id).is_some_and(|w| !w.flavor.is_empty()) {
                out.need(words.map(|w| &w.flavor), &file, &d.id, "flavor");
            }
            if d.draft {
                out.need(words.map(|w| &w.text), &file, &d.id, "text");
            }
        }
        self.missing_classes(c, optional, &mut out);
        let class = c.archetypes.iter().flat_map(|a| {
            let file = format!("archetypes/{}/archetype.ron", a.id);
            a.relics.iter().map(move |r| (file.clone(), r))
        });
        let generic = c.relics.iter().map(|r| ("generic.ron".to_owned(), r));
        for (file, r) in class.chain(generic) {
            if !r.implemented() && !drafts {
                continue;
            }
            out.need(self.relics.get(&r.id), &file, &r.id, "name");
            if r.draft {
                out.need(self.drafts.get(&r.id), &file, &r.id, "text in `drafts`");
            }
        }
        for g in &c.gear {
            out.need(self.gear.get(&g.id), "generic.ron", &g.id, "name");
        }
        for s in &c.gear_sets {
            out.need(self.gear_sets.get(&s.id), "generic.ron", &s.id, "name");
        }
        for e in &c.enemies {
            let file = format!("enemies/{}/enemy.ron", e.id);
            let name = self.enemies.get(&e.id).map(|w| &w.name);
            out.need(name, &file, &e.id, "name");
        }
        for e in &c.events {
            let file = "events.ron";
            let words: Option<&EventWords> = self.event(&e.id);
            out.need(words.map(|w| &w.name), file, &e.id, "name");
            out.need(words.map(|w| &w.text), file, &e.id, "text");
            for i in 0..e.choices.len() {
                let label = words.and_then(|w| w.choices.get(i));
                out.need(label, file, &e.id, "label for each choice");
            }
            for p in &e.pages {
                let id = format!("{}.{}", e.id, p.id);
                let words = words.and_then(|w| w.pages.get(&p.id));
                out.need(words.map(|w| &w.text), file, &id, "text");
                for i in 0..p.choices.len() {
                    let label = words.and_then(|w| w.choices.get(i));
                    out.need(label, file, &id, "label for each choice");
                }
            }
        }
        for b in &c.biomes {
            let words = self.biome(&b.id);
            out.need(words.map(|w| &w.name), "biomes.ron", &b.id, "name");
            if optional.biome(&b.id).is_some_and(|w| !w.intro.is_empty()) {
                out.need(words.map(|w| &w.intro), "biomes.ron", &b.id, "intro");
            }
        }
        out.0
    }
}

impl Languages {
    /// English has everything: an error names what it lacks.
    pub(super) fn check_english(&self, c: &Content) -> Result<(), String> {
        let w = &self.get(Lang::En).words;
        let lines = w.missing(c, true, w).into_iter();
        let lines: Vec<String> = lines
            .map(|m| format!("{}: '{}' has no {}", Lang::En.file(&m.file), m.id, m.what))
            .collect();
        match lines.is_empty() {
            true => Ok(()),
            false => Err(lines.join("\n")),
        }
    }
}

impl Content {
    /// How much of `data/` a language leaves in English, per file of its folder (drafts aren't counted).
    pub fn untranslated(&self, lang: Lang) -> BTreeMap<String, usize> {
        let all = &self.cards.languages;
        let mut out = BTreeMap::new();
        let (w, english) = (&all.get(lang).words, &all.get(Lang::En).words);
        for m in w.missing(self, false, english) {
            *out.entry(m.file).or_default() += 1;
        }
        out
    }
}
