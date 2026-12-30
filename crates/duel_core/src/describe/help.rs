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
                let mut lines: Vec<HelpLine> = Keyword::ALL
                    .into_iter()
                    .map(|k| HelpLine {
                        rule: String::new(),
                        result: String::new(),
                        text: keyword_text(words, k).trim_matches(['(', ')']).to_owned(),
                        cards: Vec::new(),
                    })
                    .collect();
                lines.sort_by_cached_key(|l| alphabetical(&l.text));
                section.lines.extend(lines);
            }
        }
        sections
    }
}

/// The key `text` is ordered by: without case, and an accented letter as its plain one.
fn alphabetical(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glossary_is_in_the_alphabetical_order_of_each_language() {
        let c = crate::test_support::test_content();
        for lang in [Lang::En, Lang::Fr] {
            let sections = c.help_sections(lang);
            let at = c.help.sections.iter().position(|s| s.id == GLOSSARY);
            let lines = &sections[at.expect("a glossary")].lines;
            let keys: Vec<String> = lines.iter().map(|l| alphabetical(&l.text)).collect();
            assert_eq!(lines.len(), Keyword::ALL.len());
            assert!(keys.is_sorted(), "{lang:?}: {keys:?}");
        }
        assert!(alphabetical("Équipement") < alphabetical("Étape"));
        assert!(alphabetical("Érosion") < alphabetical("Zone"));
    }
}
