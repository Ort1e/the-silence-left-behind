//! The biomes of a run, in order: `data/biomes.ron` (docs/design/game-design.md, "Run structure").

use super::Content;
use serde::{Deserialize, Serialize};

/// One biome: a map with these enemies, a boss among `bosses` and these events.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BiomeDef {
    pub id: String,
    /// Ids of the ordinary enemies its fights draw from.
    pub enemies: Vec<String>,
    /// Ids of the bosses its top node draws from.
    pub bosses: Vec<String>,
    /// Ids of the events its event nodes draw from.
    pub events: Vec<String>,
    /// (min, max) life points of an enemy first met here: an enemy listed by several biomes follows the first one.
    pub enemy_life_points: (i32, i32),
    /// (min, max) life points of a boss, the same way.
    pub boss_life_points: (i32, i32),
    /// How much of its life points an ordinary enemy starts a fight with, by floor of the biome's map: the last step
    /// whose `from_floor` is at or below the fight's floor decides; none (or no step yet): 100%. The difficulty dial
    /// (docs/plans/balance.md).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enemy_life_curve: Vec<LifeStep>,
    /// Enemy turns each pool lasts here (3: turns 1–3, 4–6, 7+). A fight outside a run uses the biome that lists the
    /// enemy first.
    #[serde(default = "three", skip_serializing_if = "is_three")]
    pub pool_turns: u32,
    /// Fights below the chest floor play only the first this many of the enemy's pools here; none:
    /// `rules.map.pools_before_chest`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pools_before_chest: Option<usize>,
    /// The light in the middle of the game window's backdrop here, by screen; none: the default (the forest's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lights: Option<BiomeLights>,
}

/// One step of a biome's enemy life curve: from this floor of the map on, enemies start at `percent` of their life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifeStep {
    pub from_floor: usize,
    pub percent: u32,
}

impl BiomeDef {
    /// The percent of its life points an ordinary enemy starts with on `floor` of this biome's map.
    pub fn enemy_life_percent(&self, floor: usize) -> u32 {
        self.enemy_life_curve
            .iter()
            .filter(|s| s.from_floor <= floor)
            .max_by_key(|s| s.from_floor)
            .map_or(100, |s| s.percent)
    }
}

/// A biome's backdrop lights, as sRGB components from 0 to 1 (`devtools check` keeps them in range).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BiomeLights {
    /// During a fight.
    pub fight: (f32, f32, f32),
    /// On the map, the inventory and the route.
    pub map: (f32, f32, f32),
    /// At a chest, a rest site or an event.
    pub site: (f32, f32, f32),
    /// On the reward, upgrade and end screens.
    pub end: (f32, f32, f32),
    /// During a boss fight; the fight's own light if none.
    #[serde(default)]
    pub boss: Option<(f32, f32, f32)>,
}

impl BiomeLights {
    /// Every light with its name, for checks.
    pub fn all(&self) -> Vec<(&'static str, (f32, f32, f32))> {
        let mut all = vec![
            ("fight", self.fight),
            ("map", self.map),
            ("site", self.site),
            ("end", self.end),
        ];
        all.extend(self.boss.map(|b| ("boss", b)));
        all
    }
}

fn three() -> u32 {
    DEFAULT_POOL_TURNS
}

fn is_three(n: &u32) -> bool {
    *n == DEFAULT_POOL_TURNS
}

/// Enemy turns per pool when no biome says otherwise.
pub(crate) const DEFAULT_POOL_TURNS: u32 = 3;

impl Content {
    /// The enemy turns each pool of `enemy` lasts outside a run: the first biome that lists it, else 3.
    pub fn home_pool_turns(&self, enemy: &str) -> u32 {
        self.biomes
            .iter()
            .find(|b| b.enemies.iter().chain(&b.bosses).any(|e| e == enemy))
            .map_or(DEFAULT_POOL_TURNS, |b| b.pool_turns)
    }

    /// The pools `enemy` plays below the chest floor: its biome's (the first that lists it), else the rules'.
    pub fn home_pools_before_chest(&self, enemy: &str) -> Option<usize> {
        self.biomes
            .iter()
            .find(|b| b.enemies.iter().chain(&b.bosses).any(|e| e == enemy))
            .and_then(|b| b.pools_before_chest)
            .or(self.rules.map.pools_before_chest)
    }

    pub fn biome(&self, index: usize) -> Option<&BiomeDef> {
        self.biomes.get(index)
    }

    /// Whether `index` is the run's last biome (its boss wins the run).
    pub fn last_biome(&self, index: usize) -> bool {
        index + 1 >= self.biomes.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::Content;

    #[test]
    fn a_biome_sets_the_pools_below_its_chest() {
        let c = Content::load_default().unwrap();
        let rules = c.rules.map.pools_before_chest;
        for b in &c.biomes {
            let enemy = &b.enemies[0];
            let wanted = b.pools_before_chest.or(rules);
            assert_eq!(c.home_pools_before_chest(enemy), wanted, "{}", b.id);
        }
    }
}
