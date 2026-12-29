//! Gear (docs/design/traveler.md, "Gear"): the pieces a traveler wears for one run, and their sets. They are in
//! `data/generic.ron`, their names in `data/lang/<code>/`.

use super::{Content, RelicDef, RelicEffect};
use crate::card::Rarity;
use serde::{Deserialize, Serialize};

/// One of the traveler's stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Vigor,
    Focus,
    Memory,
}

impl Stat {
    pub const ALL: [Stat; 3] = [Stat::Vigor, Stat::Focus, Stat::Memory];
}

/// Where a piece is worn: one piece in each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    Tool,
    Garb,
    Token,
}

impl Slot {
    pub const ALL: [Slot; 3] = [Slot::Tool, Slot::Garb, Slot::Token];
}

/// The points a piece gives in each stat; a negative one takes them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StatBonus {
    pub vigor: i32,
    pub focus: i32,
    pub memory: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearDef {
    pub id: String,
    pub slot: Slot,
    pub rarity: Rarity,
    pub stats: StatBonus,
    /// Its picture, an icon by name, as cards name theirs; none: its slot's.
    #[serde(default)]
    pub icon: Option<String>,
    /// The id of its set.
    #[serde(default)]
    pub set: Option<String>,
    /// What it does in a fight, as a relic would; none: it only gives stats.
    #[serde(default)]
    pub effect: Option<RelicEffect>,
    /// The only class whose traveler finds it; none: every class's.
    #[serde(default)]
    pub owner: Option<String>,
    /// The enemy (an elite or a boss) who wears it, and the only place it is found.
    #[serde(default)]
    pub signature_of: Option<String>,
}

impl GearDef {
    /// The stat a tempered piece gives more of: its highest (the first of Vigor, Focus, Memory on a tie).
    pub fn main_stat(&self) -> Stat {
        let b = self.stats;
        let all = [
            (b.vigor, Stat::Vigor),
            (b.focus, Stat::Focus),
            (b.memory, Stat::Memory),
        ];
        let best = all.into_iter().rev().max_by_key(|&(points, _)| points);
        best.map_or(Stat::Vigor, |(_, stat)| stat)
    }
}

/// What wearing several pieces of a set gives.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SetBonus {
    /// This many points in the lowest stat (the first of Vigor, Focus, Memory on a tie).
    LowestStat(i32),
    /// The two steps of every stat come at these points.
    Steps(u32, u32),
    /// What it does in a fight.
    Effect(RelicEffect),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearSet {
    pub id: String,
    /// With 2 pieces worn.
    pub two: SetBonus,
    /// With 3, on top of `two`.
    pub three: SetBonus,
}

impl Content {
    pub fn piece(&self, id: &str) -> Option<&GearDef> {
        self.gear.iter().find(|g| g.id == id)
    }

    /// Whether `class`'s traveler finds `piece`.
    pub fn finds(&self, class: &str, piece: &GearDef) -> bool {
        piece.owner.as_ref().is_none_or(|o| o == class)
    }

    /// The signature piece `enemy` wears, if it has one for `class`'s traveler.
    pub fn signature(&self, class: &str, enemy: &str) -> Option<&GearDef> {
        let mut theirs = self.gear.iter().filter(|g| self.finds(class, g));
        theirs.find(|g| g.signature_of.as_deref() == Some(enemy))
    }

    /// What the `worn` pieces of each set give, with the set's id.
    pub fn set_bonuses(&self, worn: &[String]) -> Vec<(&str, &SetBonus)> {
        let mut out = Vec::new();
        for set in &self.gear_sets {
            let pieces = worn.iter().filter_map(|id| self.piece(id));
            let count = pieces.filter(|g| g.set.as_ref() == Some(&set.id)).count();
            out.extend((count >= 2).then_some((set.id.as_str(), &set.two)));
            out.extend((count >= 3).then_some((set.id.as_str(), &set.three)));
        }
        out
    }

    /// What `worn` pieces and their sets do in a fight, each as a relic named after its piece or set.
    pub(crate) fn gear_perks(&self, worn: &[String]) -> Vec<RelicDef> {
        let perk = |id: &str, effect: &RelicEffect| RelicDef {
            id: id.to_owned(),
            draft: false,
            event_only: false,
            effect: Some(effect.clone()),
        };
        let pieces = worn.iter().filter_map(|id| self.piece(id));
        let mut out: Vec<RelicDef> = pieces
            .filter_map(|g| Some(perk(&g.id, g.effect.as_ref()?)))
            .collect();
        for (id, bonus) in self.set_bonuses(worn) {
            if let SetBonus::Effect(effect) = bonus {
                out.push(perk(id, effect));
            }
        }
        out
    }
}
