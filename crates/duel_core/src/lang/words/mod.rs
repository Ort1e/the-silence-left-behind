//! `data/lang/<code>/`: the names, flavor and event texts of `data/` in a language, in the same folders.
//! English has them all (the log and the replays are in English); what isn't translated reads in English.

mod read;

use serde::Deserialize;
use std::collections::BTreeMap;

pub(crate) type Names = BTreeMap<String, String>;
pub(crate) type Cards = BTreeMap<String, CardWords>;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct CardWords {
    pub(crate) name: String,
    /// A line of the story, shown under the text once revealed (docs/lore/narrative.md).
    pub(crate) flavor: String,
    /// Drafts only: what it will do.
    pub(crate) text: String,
    /// Draft traps only: what is seen of it face-down.
    pub(crate) hint: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ArchetypeWords {
    pub(crate) name: String,
    pub(crate) intro: String,
    /// The traveler's title on the selection screen: "The Listener".
    pub(crate) title: String,
    /// The Doctrine in a few lines, on the selection screen (docs/lore/doctrines/).
    pub(crate) presentation: String,
    pub(crate) powers: Names,
    pub(crate) relics: Names,
    /// The text of the draft relics.
    pub(crate) drafts: Names,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct EnemyWords {
    pub(crate) name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct GenericWords {
    pub(crate) staples: Cards,
    pub(crate) relics: Names,
    pub(crate) drafts: Names,
    pub(crate) gear: Names,
    pub(crate) gear_sets: Names,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct EventWords {
    pub(crate) name: String,
    pub(crate) text: String,
    /// The labels of the first page's choices, in their order.
    pub(crate) choices: Vec<String>,
    /// The other pages, by id.
    pub(crate) pages: BTreeMap<String, PageWords>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct PageWords {
    pub(crate) text: String,
    pub(crate) choices: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct BiomeWords {
    pub(crate) name: String,
    /// A line on the map when the run arrives in it (none for the first biome: the Doctrine's line is there).
    pub(crate) intro: String,
}

/// One language: everything by id.
#[derive(Debug, Clone, Default)]
pub(crate) struct Words {
    pub(crate) cards: BTreeMap<String, CardWords>,
    pub(crate) archetypes: BTreeMap<String, ArchetypeWords>,
    pub(crate) enemies: BTreeMap<String, EnemyWords>,
    pub(crate) powers: BTreeMap<String, String>,
    pub(crate) relics: BTreeMap<String, String>,
    /// The text of the draft relics.
    pub(crate) drafts: BTreeMap<String, String>,
    pub(crate) gear: BTreeMap<String, String>,
    pub(crate) gear_sets: BTreeMap<String, String>,
    pub(crate) events: BTreeMap<String, EventWords>,
    pub(crate) biomes: BTreeMap<String, BiomeWords>,
}

impl Words {
    pub(crate) fn set_flavor(&mut self, card: &str, text: String) {
        self.cards.entry(card.to_owned()).or_default().flavor = text;
    }
}
