//! What is written in a language: `Content::written`, and the names, flavor and event texts.

use crate::content::Content;
use crate::lang::words::{
    ArchetypeWords, BiomeWords, CardWords, EnemyWords, EventWords, PageWords, Words,
};
use crate::lang::written::Written;
use crate::lang::{Lang, Language, help, releases, tutorial};
use std::collections::BTreeMap;

impl Content {
    /// What is written in a language, without the English of what it lacks. Drafts aren't translated: not here.
    pub fn written(&self, lang: Lang) -> BTreeMap<String, String> {
        let Language {
            lang: _,
            words,
            nouns,
            phrases,
            help,
            tutorial,
            releases,
        } = self.language(lang);
        let mut out = Written::default();
        words.written(self, &mut out);
        nouns.written(&mut out);
        phrases.written(&mut out);
        help::written(help, &mut out);
        tutorial::written(tutorial, &mut out);
        releases::written(releases, &mut out);
        if let Some(texts) = self.texts.get(&lang) {
            texts.written("text", &mut out);
        }
        out.0
    }
}

impl Words {
    fn written(&self, c: &Content, out: &mut Written) {
        let Words {
            cards,
            archetypes,
            enemies,
            powers,
            relics,
            drafts: _,
            gear,
            gear_sets,
            events,
            biomes,
        } = self;
        let is_draft = |id: &str| c.cards.find(id).is_some_and(|x| c.cards.get(x).draft);
        for (id, words) in cards.iter().filter(|(id, _)| !is_draft(id)) {
            let CardWords {
                name,
                flavor,
                text,
                hint,
            } = words;
            out.add("card", id, name);
            out.add("flavor", id, flavor);
            // Of drafts only (`check` says so); compared if it is there.
            out.add("draft_text", id, text);
            out.add("draft_hint", id, hint);
        }
        for (id, words) in archetypes {
            // The last three are moved to those of every archetype when the file is read.
            let ArchetypeWords {
                name,
                intro,
                title,
                presentation,
                powers: _,
                relics: _,
                drafts: _,
            } = words;
            out.add("archetype", id, name);
            out.add("intro", id, intro);
            out.add("title", id, title);
            out.add("presentation", id, presentation);
        }
        for (id, EnemyWords { name }) in enemies {
            out.add("enemy", id, name);
        }
        for (id, name) in powers {
            out.add("power", id, name);
        }
        let all = c.archetypes.iter().flat_map(|a| &a.relics).chain(&c.relics);
        let drafts: Vec<_> = all.filter(|r| !r.implemented()).collect();
        for (id, name) in relics {
            if !drafts.iter().any(|r| r.id == *id) {
                out.add("relic", id, name);
            }
        }
        for (kind, names) in [("gear", gear), ("gear_set", gear_sets)] {
            names.iter().for_each(|(id, name)| out.add(kind, id, name));
        }
        for (id, words) in events {
            let EventWords {
                name,
                text,
                choices,
                pages,
            } = words;
            out.add("event", id, name);
            out.add("event_text", id, text);
            for (i, label) in choices.iter().enumerate() {
                out.add("choice", &format!("{id}.{i}"), label);
            }
            for (page, PageWords { text, choices }) in pages {
                out.add("event_text", &format!("{id}.{page}"), text);
                for (i, label) in choices.iter().enumerate() {
                    out.add("choice", &format!("{id}.{page}.{i}"), label);
                }
            }
        }
        for (id, BiomeWords { name, intro }) in biomes {
            out.add("biome", id, name);
            out.add("biome_intro", id, intro);
        }
    }
}
