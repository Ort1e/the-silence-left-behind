//! The words a card text uses without explaining them, what they mean, and where they are in a text.

use crate::lang::Language;
use crate::lang::phrases::{FormsPhrase, KeywordPhrase};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Erode,
    TagOut,
    Emerge,
    Quick,
    EnemyQuick,
    Piercing,
    Herald,
    Vestiges,
    Pool,
    Set,
    Tribute,
    SpecialSummon,
    Banish,
    Mill,
    Negate,
    Material,
    Counter,
    DefensePosition,
    Cortege,
    Effigy,
    Accord,
    Amalgam,
}

impl Keyword {
    pub const ALL: [Keyword; 22] = [
        Keyword::Erode,
        Keyword::TagOut,
        Keyword::Emerge,
        Keyword::Quick,
        Keyword::EnemyQuick,
        Keyword::Piercing,
        Keyword::Herald,
        Keyword::Vestiges,
        Keyword::Pool,
        Keyword::Set,
        Keyword::Tribute,
        Keyword::SpecialSummon,
        Keyword::Banish,
        Keyword::Mill,
        Keyword::Negate,
        Keyword::Material,
        Keyword::Counter,
        Keyword::DefensePosition,
        Keyword::Cortege,
        Keyword::Effigy,
        Keyword::Accord,
        Keyword::Amalgam,
    ];
}

/// "(Erode N: send the top N cards of your deck to the graveyard.)"
pub fn keyword_text(l: &Language, k: Keyword) -> String {
    l.say(match k {
        Keyword::Erode => KeywordPhrase::Erode,
        Keyword::TagOut => KeywordPhrase::TagOut,
        Keyword::Emerge => KeywordPhrase::Emerge,
        Keyword::Quick => KeywordPhrase::Quick,
        Keyword::EnemyQuick => KeywordPhrase::EnemyQuick,
        Keyword::Piercing => KeywordPhrase::Piercing,
        Keyword::Herald => KeywordPhrase::Herald,
        Keyword::Vestiges => KeywordPhrase::Vestiges,
        Keyword::Pool => KeywordPhrase::Pool,
        Keyword::Set => KeywordPhrase::Set,
        Keyword::Tribute => KeywordPhrase::Tribute,
        Keyword::SpecialSummon => KeywordPhrase::SpecialSummon,
        Keyword::Banish => KeywordPhrase::Banish,
        Keyword::Mill => KeywordPhrase::Mill,
        Keyword::Negate => KeywordPhrase::Negate,
        Keyword::Material => KeywordPhrase::Material,
        Keyword::Counter => KeywordPhrase::Counter,
        Keyword::DefensePosition => KeywordPhrase::DefensePosition,
        Keyword::Cortege => KeywordPhrase::Cortege,
        Keyword::Effigy => KeywordPhrase::Effigy,
        Keyword::Accord => KeywordPhrase::Accord,
        Keyword::Amalgam => KeywordPhrase::Amalgam,
    })
}

/// The ways `k` is written, apart by '/'.
fn forms(l: &Language, k: Keyword) -> String {
    l.say(match k {
        Keyword::Erode => FormsPhrase::Erode,
        Keyword::TagOut => FormsPhrase::TagOut,
        Keyword::Emerge => FormsPhrase::Emerge,
        Keyword::Piercing => FormsPhrase::Piercing,
        Keyword::Herald => FormsPhrase::Herald,
        Keyword::Vestiges => FormsPhrase::Vestiges,
        Keyword::Pool => FormsPhrase::Pool,
        Keyword::Set => FormsPhrase::Set,
        Keyword::Tribute => FormsPhrase::Tribute,
        Keyword::SpecialSummon => FormsPhrase::SpecialSummon,
        Keyword::Banish => FormsPhrase::Banish,
        Keyword::Mill => FormsPhrase::Mill,
        Keyword::Negate => FormsPhrase::Negate,
        Keyword::Material => FormsPhrase::Material,
        Keyword::Counter => FormsPhrase::Counter,
        Keyword::DefensePosition => FormsPhrase::DefensePosition,
        Keyword::Cortege => FormsPhrase::Cortege,
        Keyword::Effigy => FormsPhrase::Effigy,
        Keyword::Accord => FormsPhrase::Accord,
        Keyword::Amalgam => FormsPhrase::Amalgam,
        Keyword::Quick | Keyword::EnemyQuick => FormsPhrase::Quick,
    })
}

/// A part of a text: plain, or a keyword's word.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment<'a> {
    pub text: &'a str,
    pub term: Option<Keyword>,
}

/// `text` cut at the keywords it says, in the order it says them: whole words, any case, the longest form first.
/// `enemy`: an enemy card's text, where "Quick" means the enemy's.
pub fn segments<'a>(l: &Language, text: &'a str, enemy: bool) -> Vec<Segment<'a>> {
    let skipped = if enemy {
        Keyword::Quick
    } else {
        Keyword::EnemyQuick
    };
    let mut words: Vec<(String, Keyword)> = Vec::new();
    for k in Keyword::ALL.into_iter().filter(|&k| k != skipped) {
        words.extend(forms(l, k).split('/').map(|f| (f.to_lowercase(), k)));
    }
    words.sort_by_key(|(f, _)| std::cmp::Reverse(f.chars().count()));

    let mut out = Vec::new();
    let (mut plain, mut at) = (0, 0);
    while at < text.len() {
        let rest = &text[at..];
        let starts = !text[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphabetic);
        let found = starts
            .then(|| words.iter().find_map(|(f, k)| Some((said(rest, f)?, *k))))
            .flatten();
        let Some((len, k)) = found else {
            at += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        if plain < at {
            out.push(Segment {
                text: &text[plain..at],
                term: None,
            });
        }
        out.push(Segment {
            text: &rest[..len],
            term: Some(k),
        });
        at += len;
        plain = at;
    }
    if plain < text.len() {
        out.push(Segment {
            text: &text[plain..],
            term: None,
        });
    }
    out
}

/// The bytes of `text` that say `form` (lowercase) at its start, as a whole word.
fn said(text: &str, form: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    for wanted in form.chars() {
        let (_, c) = chars.next()?;
        if !c.to_lowercase().eq(std::iter::once(wanted)) {
            return None;
        }
    }
    let end = chars.next();
    let whole = !end.is_some_and(|(_, c)| c.is_alphabetic());
    whole.then(|| end.map_or(text.len(), |(i, _)| i))
}
