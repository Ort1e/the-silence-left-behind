//! One language and all of them, read from `data/lang/<code>/`.

use super::help::HelpWords;
use super::nouns::Nouns;
use super::phrases::Phrases;
use super::releases::ReleaseNames;
use super::tutorial::TutorialWords;
use super::words::Words;
use crate::Lang;
use std::collections::BTreeMap;

/// What is written in one language.
#[derive(Debug, Clone)]
pub struct Language {
    pub lang: Lang,
    pub(crate) words: Words,
    pub(crate) nouns: Nouns,
    pub(crate) phrases: Phrases,
    /// `help.ron`: the help screen's words, as written.
    pub help: HelpWords,
    /// `tutorial.ron`: what the tutorial says.
    pub tutorial: TutorialWords,
    /// `releases.ron`: the names of the releases, by version.
    pub releases: ReleaseNames,
}

impl Language {
    fn empty(lang: Lang) -> Language {
        Language {
            lang,
            words: Words::default(),
            nouns: Nouns::default(),
            phrases: Phrases::default(),
            help: HelpWords::default(),
            tutorial: TutorialWords::default(),
            releases: ReleaseNames::new(),
        }
    }
}

/// Every language.
#[derive(Debug, Clone)]
pub struct Languages(pub(crate) BTreeMap<Lang, Language>);

/// Nothing written in any language.
impl Default for Languages {
    fn default() -> Self {
        Languages(Lang::ALL.map(|l| (l, Language::empty(l))).into())
    }
}

impl Languages {
    pub fn get(&self, lang: Lang) -> &Language {
        &self.0[&lang]
    }
}
