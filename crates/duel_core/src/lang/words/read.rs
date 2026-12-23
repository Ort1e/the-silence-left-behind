//! What the player reads, in a language: by id (`content::words` reads it by definition).

use super::{ArchetypeWords, BiomeWords, CardWords, EventWords, Words};
use crate::Lang;
use crate::lang::Languages;

/// A text that is written.
fn filled(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

impl Words {
    pub(crate) fn card(&self, id: &str) -> Option<&CardWords> {
        self.cards.get(id)
    }

    pub(crate) fn archetype(&self, id: &str) -> Option<&ArchetypeWords> {
        self.archetypes.get(id)
    }

    pub(crate) fn event(&self, id: &str) -> Option<&EventWords> {
        self.events.get(id)
    }

    pub(crate) fn biome(&self, id: &str) -> Option<&BiomeWords> {
        self.biomes.get(id)
    }
}

impl Languages {
    /// The text in `lang`, or in English where it isn't translated.
    pub(crate) fn text<'a>(
        &'a self,
        lang: Lang,
        get: impl Fn(&'a Words) -> Option<&'a String>,
    ) -> Option<&'a str> {
        let in_lang = |l| get(&self.get(l).words).and_then(|s| filled(s));
        in_lang(lang).or_else(|| in_lang(Lang::En))
    }

    /// As `text`, only if there is an English one.
    pub(crate) fn optional<'a>(
        &'a self,
        lang: Lang,
        get: impl Fn(&'a Words) -> Option<&'a String>,
    ) -> Option<&'a str> {
        self.text(Lang::En, &get)?;
        self.text(lang, get)
    }

    /// The names: an id that nothing names (made by a test) reads as it is.
    pub fn card_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        self.text(lang, |w| Some(&w.card(id)?.name)).unwrap_or(id)
    }

    pub fn archetype_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        let name = self.text(lang, |w| Some(&w.archetype(id)?.name));
        name.unwrap_or(id)
    }

    pub fn power_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        self.text(lang, |w| w.powers.get(id)).unwrap_or(id)
    }

    pub fn relic_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        self.text(lang, |w| w.relics.get(id)).unwrap_or(id)
    }

    pub fn enemy_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        let name = self.text(lang, |w| Some(&w.enemies.get(id)?.name));
        name.unwrap_or(id)
    }

    pub(crate) fn event_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        self.text(lang, |w| Some(&w.event(id)?.name)).unwrap_or(id)
    }
}
