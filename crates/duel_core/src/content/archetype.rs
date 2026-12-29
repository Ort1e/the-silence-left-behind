//! Archetype definitions: starter deck, powers, class relics.

use super::RelicDef;
use super::Stat;
use crate::card::Action;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckList {
    /// (card id, copies)
    pub main: Vec<(String, u8)>,
    pub extra: Vec<(String, u8)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchetypeDef {
    #[serde(default)]
    pub id: String,
    pub starter: DeckList,
    #[serde(default)]
    pub design_doc: Option<String>,
    /// Tags of the class's subsets (the Reliquary, the Masque). Their cards don't carry the class's own tag, so a
    /// search for the class skips them; `devtools check` keeps it so.
    #[serde(default)]
    pub subsets: Vec<String>,
    /// The archetype's powers (docs/design/game-design.md, "Rewards & powers").
    #[serde(default)]
    pub powers: Vec<PowerDef>,
    /// Unlocked by a new save besides the basic power: a run doesn't start with them, events give them
    /// (docs/design/game-design.md, "Rewards & powers").
    #[serde(default)]
    pub unlocked_at_start: Vec<String>,
    /// The powers wins unlock, in this order; then events can give them during a run.
    #[serde(default)]
    pub unlocks: Vec<String>,
    /// The order in which won runs reveal the flavor texts of the class's cards (docs/lore/narrative.md, "Flavor
    /// text"): each one that has a text, once, but the starter deck's. `devtools check` watches it.
    #[serde(default)]
    pub story: Vec<String>,
    /// The class relics (docs/design/game-design.md, "Rewards & powers"), found in chests.
    #[serde(default)]
    pub relics: Vec<RelicDef>,
    /// The id of the one of `relics` a run owns from the start (never found in a chest). Every Doctrine has one:
    /// `devtools check` refuses it empty.
    #[serde(default)]
    pub starter_relic: String,
}

impl ArchetypeDef {
    /// The powers a run starts with: the basic one(s). The others are earned during the run.
    pub fn starting_powers(&self) -> Vec<String> {
        let basic = self.powers.iter().filter(|p| p.basic);
        basic.map(|p| p.id.clone()).collect()
    }
}

/// An archetype power: costs energy, used in the main phase. Its text comes from `actions`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerDef {
    pub id: String,
    /// The power every run starts with.
    #[serde(default)]
    pub basic: bool,
    /// What it does, in order. Only the first decides whether it can be used.
    pub actions: Vec<Action>,
    /// Its own energy cost; left out: `rules.energy.power_cost`.
    #[serde(default)]
    pub cost: Option<u32>,
    /// The Power tree (docs/design/traveler.md): each replaces the root once its stat reaches the first step.
    #[serde(default)]
    pub branches: Vec<PowerBranch>,
}

/// One branch of a Power: what it does and costs instead of the root.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PowerBranch {
    pub stat: Stat,
    pub actions: Vec<Action>,
    #[serde(default)]
    pub cost: Option<u32>,
}

impl PowerDef {
    /// The actions of the root and of every branch.
    pub fn every_action(&self) -> impl Iterator<Item = &Action> {
        let branches = self.branches.iter().flat_map(|b| &b.actions);
        self.actions.iter().chain(branches)
    }

    pub fn branch(&self, stat: Stat) -> Option<&PowerBranch> {
        self.branches.iter().find(|b| b.stat == stat)
    }

    /// The Power as its `stat` branch plays it.
    pub fn branched(&self, stat: Stat) -> Option<PowerDef> {
        let b = self.branch(stat)?;
        Some(PowerDef {
            actions: b.actions.clone(),
            cost: b.cost,
            ..self.clone()
        })
    }
}
