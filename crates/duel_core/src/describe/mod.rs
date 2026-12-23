//! Card text generated from the card's data (`effects`, materials, costs), so the
//! text can never disagree with what the engine does. Only draft cards, whose
//! effects aren't implemented, have a written text (`data/lang/<code>/`).
//! Here, one grammar for every language: which phrase a card needs, with which values. The phrases are in
//! `data/lang/<code>/describe.ron`.

use crate::Lang;
use crate::card::{CardDef, Effect, Kind};
use crate::content::Content;
use crate::lang::Language;
use crate::lang::phrases::{CardPhrase, SentencePhrase};
use materials::materials_text;

mod action;
mod ask;
mod cost;
mod event;
mod filter;
mod game_action;
mod help;
mod hint;
mod keyword;
mod kind;
mod log;
mod materials;
mod relic;
mod sentence;
pub use action::action_text;
pub(crate) use action::option_text;
pub use cost::cost_text;
pub use event::{choice_text, gain_text};
#[cfg(test)]
use filter::filter_text;
pub use hint::{Hint, hint, hint_text};
pub use keyword::{Keyword, keyword_text, keywords, relic_keywords};
pub use kind::kind_text;
pub use sentence::effect_text;

pub use crate::lang::Noun;
pub use crate::util::capitalize;

impl Content {
    /// The text of a card: written for drafts, generated otherwise. `enemy`: in the enemy's hands or the player's
    /// (usually `d.enemy`; a class card in an enemy's pools reads as the enemy plays it).
    pub fn display_text(&self, lang: Lang, d: &CardDef, enemy: bool) -> String {
        match self.draft_text(lang, &d.id) {
            Some(written) if d.draft => written.to_owned(),
            _ => card_text(self.language(lang), d, enemy),
        }
    }
}

/// The rules text of a card, built from its data, as `enemy` plays it (usually `d.enemy`) or the player: the enemy
/// uses all its triggers, and banishes from its pool.
pub fn card_text(l: &Language, d: &CardDef, enemy: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(m) = &d.materials {
        let text = match d.kind {
            Kind::Accord => materials::accord_text(l, m, d.level),
            _ => materials_text(l, m),
        };
        parts.push(l.say(SentencePhrase::End {
            text: capitalize(&text),
        }));
    }
    if d.no_effigy_material {
        parts.push(l.say(CardPhrase::NoEffigyMaterial));
    }
    if d.defense_position {
        parts.push(l.say(CardPhrase::InDefense));
    }
    parts.extend(d.burrow.map(|e| l.say(kind::burrow(e))));
    let mut i = 0;
    while i < d.effects.len() {
        let e = &d.effects[i];
        let run = d.effects[i..]
            .iter()
            .take_while(|x| sentence::joins(e, x))
            .count();
        if run > 1 && !d.kind.is_monster() {
            let group: Vec<&Effect> = d.effects[i..i + run].iter().collect();
            parts.push(sentence::joined(l, &group, enemy));
            i += run;
            continue;
        }
        i += 1;
        let own = d
            .kind
            .is_monster()
            .then(|| action::monster_text(l, &e.action));
        parts.push(
            own.flatten()
                .unwrap_or_else(|| sentence::sentence(l, e, enemy || e.mandatory, enemy)),
        );
    }
    if parts.is_empty() {
        return l.say(CardPhrase::NoEffect);
    }
    parts.join(" ")
}

/// A race as the player reads it; `data/` holds its id.
pub fn race_text<'a>(l: &'a Language, race: &'a str) -> &'a str {
    l.race(race, false)
}

/// An archetype as a card's name holds it; `data/` holds its id.
pub fn tag_text<'a>(l: &'a Language, tag: &'a str) -> &'a str {
    l.tag(tag, false)
}

#[cfg(test)]
mod tests;
