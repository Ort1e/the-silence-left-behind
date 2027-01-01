//! Everything the player reads that isn't a card or an event. The keys and the values they hold are
//! here, the sentences in `data/lang/<code>/text.ron`; `check` compares them when the game loads.

mod ask;
mod binder;
mod book;
mod card;
mod challenge;
mod collection;
mod console;
mod credits;
mod gear;
mod guide;
mod help;
mod hud;
mod journal;
mod keys;
mod menu;
mod notes;
mod notice;
mod options;
mod report;
mod route;
mod stop;
mod told;

pub use ask::{Ask, Choice};
pub use binder::Binder;
pub use book::Book;
pub use card::CardWord;
pub use challenge::Challenge;
pub use collection::Collection;
pub use console::Console;
pub use credits::Credits;
pub use gear::Gear;
pub use guide::Guide;
pub use help::Help;
pub use hud::{Hud, PileName};
pub use journal::Journal;
pub use keys::{Line, Say, check};
pub use menu::Menu;
pub use notes::Notes;
pub use notice::Notice;
pub use options::Options;
pub use report::Report;
pub use route::Route;
pub use stop::{CardVerb, Stop};
pub use told::{Attacked, Told};

use duel_core::content::{ArchetypeDef, EnemyDef, PowerDef, RelicDef};
use duel_core::describe::tag_text;
use duel_core::lang::Language;
use duel_core::lang::keys::fill;
use duel_core::{CardId, Content, Lang};

/// Writes what the player reads, in a language.
#[derive(Debug, Clone, Copy)]
pub struct Voice<'a> {
    pub lang: Lang,
    pub content: &'a Content,
}

impl<'a> Voice<'a> {
    /// What is written in the language.
    pub fn language(self) -> &'a Language {
        self.content.language(self.lang)
    }

    pub fn say(self, t: impl Say) -> String {
        let line = t.line(self);
        match self.content.texts[&self.lang].get(line.group, line.name) {
            Some(sentence) => fill(sentence, |name| line.value(name)),
            // `check` refuses this.
            None => format!("{}.{}", line.group, line.name),
        }
    }

    pub fn card(self, card: CardId) -> String {
        self.content.card_name(self.lang, card).to_owned()
    }

    /// The card's name if `id` is one, else `id`: a list of ids, from a save.
    pub fn card_called(self, id: &str) -> String {
        let card = self.content.cards.find(id);
        card.map_or_else(|| id.to_owned(), |c| self.card(c))
    }

    /// A card's name without the one of its archetype, at either end of it.
    pub fn short_card(self, card: CardId) -> String {
        let name = self.content.card_name(self.lang, card);
        let archetypes = &self.content.cards.get(card).archetypes;
        // The English one too, for a name that isn't translated.
        let english = self.content.language(Lang::En);
        let tags = archetypes
            .iter()
            .flat_map(|a| [tag_text(self.language(), a), tag_text(english, a)]);
        let mut strip = tags.map(|t| name.strip_prefix(t).or_else(|| name.strip_suffix(t)));
        let short = strip.find_map(|s| s);
        let short = short.unwrap_or(name).trim_matches([' ', '-']);
        short.to_owned()
    }

    pub fn archetype(self, a: &ArchetypeDef) -> String {
        self.content.archetype_name(self.lang, a).to_owned()
    }

    /// The archetype of this id, or the id if it is unknown.
    pub fn archetype_of(self, id: &str) -> String {
        let found = self.content.archetype(id);
        found.map_or_else(|| id.to_owned(), |a| self.archetype(a))
    }

    pub fn enemy(self, e: &EnemyDef) -> String {
        self.content.enemy_name(self.lang, e).to_owned()
    }

    /// The enemy of this id, or the id if it is unknown.
    pub fn enemy_of(self, id: &str) -> String {
        let found = self.content.enemy(id);
        found.map_or_else(|| id.to_owned(), |e| self.enemy(e))
    }

    pub fn power(self, p: &PowerDef) -> String {
        self.content.power_name(self.lang, p).to_owned()
    }

    /// The power of this id.
    pub fn power_of(self, id: &str) -> String {
        let mut all = self.content.archetypes.iter().flat_map(|a| &a.powers);
        let found = all.find(|p| p.id == id);
        found.map_or_else(|| id.to_owned(), |p| self.power(p))
    }

    pub fn relic(self, r: &RelicDef) -> String {
        self.content.relic_name(self.lang, r).to_owned()
    }
}

#[cfg(test)]
mod tests;
