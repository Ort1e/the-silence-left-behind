//! What the player reads of a definition of the content, in a language.

use crate::card::CardId;
use crate::content::{ArchetypeDef, BiomeDef, Content, EnemyDef, EventDef, PowerDef, RelicDef};
use crate::lang::words::Words;
use crate::lang::{Lang, Languages};

impl Content {
    fn languages(&self) -> &Languages {
        &self.cards.languages
    }

    pub fn card_name(&self, lang: Lang, card: CardId) -> &str {
        let id = &self.cards.get(card).id;
        self.languages().card_name(lang, id)
    }

    /// `None`: the card has no flavor text.
    pub fn card_flavor(&self, lang: Lang, card: CardId) -> Option<&str> {
        let id = &self.cards.get(card).id;
        let flavor = |w| Some(&Words::card(w, id)?.flavor);
        self.languages().optional(lang, flavor)
    }

    /// The text written for a draft card.
    pub fn draft_text(&self, lang: Lang, id: &str) -> Option<&str> {
        let text = |w| Some(&Words::card(w, id)?.text);
        self.languages().optional(lang, text)
    }

    /// What is written for a draft trap set face-down ("Reacts to summons"); the others get it from
    /// their trigger (`describe::hint`).
    pub fn draft_hint(&self, lang: Lang, id: &str) -> Option<&str> {
        let hint = |w| Some(&Words::card(w, id)?.hint);
        self.languages().optional(lang, hint)
    }

    pub fn archetype_name<'a>(&'a self, lang: Lang, a: &'a ArchetypeDef) -> &'a str {
        self.languages().archetype_name(lang, &a.id)
    }

    /// A tag as one card of it is named: "Masque", "Reliquary".
    pub fn tag_name<'a>(&'a self, lang: Lang, id: &'a str) -> &'a str {
        self.languages().get(lang).tag(id, false)
    }

    /// A thought or a memory, shown when a run starts (docs/lore/narrative.md, "Intro lines").
    pub fn archetype_intro<'a>(&'a self, lang: Lang, a: &'a ArchetypeDef) -> Option<&'a str> {
        let intro = |w| Some(&Words::archetype(w, &a.id)?.intro);
        self.languages().optional(lang, intro)
    }

    /// The traveler of this Doctrine, as the selection screen calls them.
    pub fn archetype_title<'a>(&'a self, lang: Lang, a: &'a ArchetypeDef) -> Option<&'a str> {
        let title = |w| Some(&Words::archetype(w, &a.id)?.title);
        self.languages().optional(lang, title)
    }

    pub fn archetype_presentation<'a>(
        &'a self,
        lang: Lang,
        a: &'a ArchetypeDef,
    ) -> Option<&'a str> {
        let presentation = |w| Some(&Words::archetype(w, &a.id)?.presentation);
        self.languages().optional(lang, presentation)
    }

    pub fn power_name<'a>(&'a self, lang: Lang, p: &'a PowerDef) -> &'a str {
        self.languages().power_name(lang, &p.id)
    }

    pub fn relic_name<'a>(&'a self, lang: Lang, r: &'a RelicDef) -> &'a str {
        self.languages().relic_name(lang, &r.id)
    }

    /// The text written for a draft relic.
    pub(crate) fn draft_relic_text(&self, lang: Lang, id: &str) -> Option<&str> {
        self.languages().optional(lang, |w| w.drafts.get(id))
    }

    pub fn enemy_name<'a>(&'a self, lang: Lang, e: &'a EnemyDef) -> &'a str {
        self.languages().enemy_name(lang, &e.id)
    }

    pub fn event_name<'a>(&'a self, lang: Lang, e: &'a EventDef) -> &'a str {
        self.languages().event_name(lang, &e.id)
    }

    /// The text of a page of the event (`None`: the first one).
    pub fn event_text(&self, lang: Lang, e: &EventDef, page: Option<&str>) -> &str {
        let text = |w| {
            let words = Words::event(w, &e.id)?;
            Some(match page {
                None => &words.text,
                Some(p) => &words.pages.get(p)?.text,
            })
        };
        self.languages().text(lang, text).unwrap_or_default()
    }

    /// The label of a choice of that page.
    pub fn choice_label(
        &self,
        lang: Lang,
        e: &EventDef,
        page: Option<&str>,
        choice: usize,
    ) -> &str {
        let label = |w| {
            let words = Words::event(w, &e.id)?;
            let labels = match page {
                None => &words.choices,
                Some(p) => &words.pages.get(p)?.choices,
            };
            labels.get(choice)
        };
        self.languages().text(lang, label).unwrap_or_default()
    }

    pub fn biome_name<'a>(&'a self, lang: Lang, b: &'a BiomeDef) -> &'a str {
        let name = |w| Some(&Words::biome(w, &b.id)?.name);
        self.languages().text(lang, name).unwrap_or(&b.id)
    }

    /// The line shown when the run arrives in `b` (`None`: it has none).
    pub fn biome_intro<'a>(&'a self, lang: Lang, b: &'a BiomeDef) -> Option<&'a str> {
        let intro = |w| Some(&Words::biome(w, &b.id)?.intro);
        self.languages().optional(lang, intro)
    }
}
