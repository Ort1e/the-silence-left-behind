//! The help screen as the player reads it: the words of `<lang>/help.ron`, the numbers and card names filled in.

use crate::card::CardId;
use crate::content::Content;
use crate::lang::keys::{fill, placeholders};
use crate::lang::{HelpSectionWords, Lang};

/// The section whose lines are the card words (`describe::Keyword`), not scenarios.
pub(crate) const GLOSSARY: &str = "glossary";

/// A section as the player reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpSection {
    pub title: String,
    pub intro: String,
    pub lines: Vec<HelpLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpLine {
    /// The scenario that proves it.
    pub rule: String,
    pub text: String,
    /// What the "Show me" of the line has just shown, once played (empty: none written).
    pub result: String,
    /// The cards it names, to be looked at.
    pub cards: Vec<CardId>,
}

impl Content {
    /// The sections of `help.ron` in `lang` (English where it isn't translated), their numbers and card names
    /// filled in. The glossary has no lines yet: `Content::help_sections` (in `describe`) adds them.
    pub(crate) fn written_sections(&self, lang: Lang) -> Vec<HelpSection> {
        let sections = self.help.sections.iter();
        sections
            .map(|def| {
                let text = |get: &dyn Fn(&HelpSectionWords) -> Option<&String>| {
                    let of = |l| get(self.language(l).help.get(&def.id)?).filter(|s| !s.is_empty());
                    let raw = of(lang).or_else(|| of(Lang::En));
                    raw.map(String::as_str).unwrap_or_default()
                };
                let filled = |raw: &str| fill(raw, |name| self.help_value(lang, name));
                let lines = def.rules.iter().map(|rule| {
                    let raw = text(&|s| s.rules.get(rule));
                    HelpLine {
                        rule: rule.clone(),
                        text: filled(raw),
                        result: filled(text(&|s| s.results.get(rule))),
                        cards: self.help_cards(raw),
                    }
                });
                HelpSection {
                    title: filled(text(&|s| Some(&s.title))),
                    intro: filled(text(&|s| Some(&s.intro))),
                    lines: lines.collect(),
                }
            })
            .collect()
    }

    /// What the tutorial's step `id` says in `lang` (English where it isn't translated), filled in as the help is.
    pub fn tutorial_sentence(&self, lang: Lang, id: &str) -> String {
        let of = |l| {
            let words = &self.language(l).tutorial;
            words.get(id).filter(|s| !s.is_empty())
        };
        let raw = of(lang).or_else(|| of(Lang::En));
        let raw = raw.map(String::as_str).unwrap_or_default();
        fill(raw, |name| self.help_value(lang, name))
    }

    /// What `{name}` stands for in a help sentence; `None` if the help has no such value.
    pub fn help_value(&self, lang: Lang, name: &str) -> Option<String> {
        if let Some(id) = name.strip_prefix("card:") {
            let card = self.cards.find(id)?;
            return Some(
                self.cards
                    .languages
                    .card_name(lang, &self.cards.get(card).id)
                    .to_owned(),
            );
        }
        let r = &self.rules;
        let number = match name {
            "zones" => r.zones.to_string(),
            "opening_hand" => r.opening_hand.to_string(),
            "hand_limit" => r.hand_limit.to_string(),
            "player_life_points" => r.player_life_points.to_string(),
            "fatigue_damage" => r.fatigue_damage.to_string(),
            "energy_max" => r.energy.max.to_string(),
            "energy_per_turn" => r.energy.per_turn.to_string(),
            "power_cost" => r.energy.power_cost.to_string(),
            _ => return tribute_value(self, name),
        };
        Some(number)
    }

    fn help_cards(&self, raw: &str) -> Vec<CardId> {
        let named = placeholders(raw).into_iter();
        named
            .filter_map(|n| self.cards.find(n.strip_prefix("card:")?))
            .collect()
    }
}

/// `tribute_<i>_level`, `_count`, and `_top` (the last level before the next step): the i-th step of
/// `rules.tributes`, from 1.
fn tribute_value(c: &Content, name: &str) -> Option<String> {
    let (i, what) = name.strip_prefix("tribute_")?.split_once('_')?;
    let i = i.parse::<usize>().ok()?.checked_sub(1)?;
    let step = c.rules.tributes.get(i)?;
    match what {
        "level" => Some(step.min_level.to_string()),
        "count" => Some(step.count.to_string()),
        "top" => {
            let next = c.rules.tributes.get(i + 1)?;
            Some(next.min_level.checked_sub(1)?.to_string())
        }
        _ => None,
    }
}
