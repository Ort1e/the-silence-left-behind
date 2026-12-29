//! What no class owns: `data/generic.ron`.

use super::{Content, GearDef, GearSet, RelicDef};
use crate::card::{CardDef, CardId, Rarity};
use serde::{Deserialize, Serialize};

/// `card_source` of the generic cards: the staples and the event cards (Unique).
pub const GENERIC: &str = "generic";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenericDef {
    pub staples: Vec<CardDef>,
    pub relics: Vec<RelicDef>,
    #[serde(default)]
    pub gear: Vec<GearDef>,
    #[serde(default)]
    pub gear_sets: Vec<GearSet>,
}

impl Content {
    /// A class relic of `archetype` or a generic one.
    pub fn relic(&self, archetype: &str, id: &str) -> Option<&RelicDef> {
        let class = self.archetype(archetype).map(|a| &a.relics);
        let mut all = class.into_iter().flatten().chain(&self.relics);
        all.find(|r| r.id == id)
    }

    /// The cards from one data folder or file, in file order.
    pub fn cards_from(&self, source: &str) -> Vec<CardId> {
        (0..self.cards.cards.len())
            .filter(|id| self.card_source.get(id).is_some_and(|s| s == source))
            .collect()
    }

    /// The generic staples a reward can show: no draft, no event card.
    pub fn staples(&self) -> Vec<CardId> {
        let mut out = self.cards_from(GENERIC);
        out.retain(|&id| {
            let d = self.cards.get(id);
            !d.draft && d.rarity != Rarity::Unique
        });
        out
    }

    /// The curses (`CardDef::curse`): an event adds one to the deck (`EventOutcome::GainCurse`).
    pub fn curses(&self) -> Vec<CardId> {
        let mut out = self.cards_from(GENERIC);
        out.retain(|&id| self.cards.get(id).curse);
        out
    }

    /// The generic cards only one event gives (their upgrades and the curses left out).
    pub fn event_cards(&self) -> Vec<CardId> {
        let mut out = self.cards_from(GENERIC);
        out.retain(|&id| {
            let d = self.cards.get(id);
            d.rarity == Rarity::Unique && d.upgrade_of.is_none() && !d.curse
        });
        out
    }
}
