//! Reads one language and all of them from `data/lang/<code>/`, for what the content holds.

use crate::card::CardDef;
use crate::content::Content;
use crate::files::Files;
use crate::lang::help;
use crate::lang::nouns::Nouns;
use crate::lang::phrases::Phrases;
use crate::lang::releases;
use crate::lang::tutorial;
use crate::lang::words::Words;
use crate::lang::{Lang, Language, Languages};
use std::sync::Arc;

impl Language {
    fn load(files: &Files, lang: Lang, c: &Content) -> Result<Language, String> {
        Ok(Language {
            lang,
            words: Words::load(files, lang, c)?,
            nouns: Nouns::load(files, lang, c)?,
            phrases: Phrases::load(files, lang)?,
            help: help::load(files, lang)?,
            tutorial: tutorial::load(files, lang)?,
            releases: releases::load(files, lang)?,
        })
    }
}

impl Languages {
    pub(crate) fn load(files: &Files, c: &Content) -> Result<Languages, String> {
        let mut all = Languages::default();
        for lang in Lang::ALL {
            all.0.insert(lang, Language::load(files, lang, c)?);
        }
        all.check_english(c)?;
        Ok(all)
    }
}

impl Content {
    pub fn language(&self, lang: Lang) -> &Language {
        self.cards.languages.get(lang)
    }

    /// Gives every card this English flavor (`""`: none), for the tests that need their own.
    pub fn set_flavors(&mut self, text: impl Fn(&CardDef) -> String) {
        let languages = Arc::make_mut(&mut self.cards.languages);
        if let Some(english) = languages.0.get_mut(&Lang::En) {
            for d in self.cards.cards.iter() {
                english.words.set_flavor(&d.id, text(d));
            }
        }
    }
}
