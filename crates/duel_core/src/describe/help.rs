//! The help the player reads: the written sections, and the glossary built from the card words.

use super::{Keyword, keyword_text};
use crate::content::words::help::GLOSSARY;
use crate::content::{Content, HelpLine, HelpSection};
use crate::lang::Lang;

impl Content {
    /// The help in `lang`, its numbers and card names filled in; the glossary's lines are the keywords' phrases,
    /// brackets removed (one copy of each word).
    pub fn help_sections(&self, lang: Lang) -> Vec<HelpSection> {
        let mut sections = self.written_sections(lang);
        let words = self.language(lang);
        for (section, def) in sections.iter_mut().zip(&self.help.sections) {
            if def.id == GLOSSARY {
                let lines = Keyword::ALL.into_iter().map(|k| HelpLine {
                    rule: String::new(),
                    result: String::new(),
                    text: keyword_text(words, k).trim_matches(['(', ')']).to_owned(),
                    cards: Vec::new(),
                });
                section.lines.extend(lines);
            }
        }
        sections
    }
}
