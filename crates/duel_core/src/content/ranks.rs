//! Enemy ranks (docs/design/traveler.md, "Enemies scale"): how much stronger the enemy of a place is.

use serde::{Deserialize, Serialize};

/// `rules.ranks`: how a place gives its rank, and what each rank adds. Absent: every enemy is as its file says.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankRules {
    /// Ranks for each biome behind the run.
    pub per_biome: u32,
    /// Ranks from the chest's floor on.
    pub after_chest: u32,
    /// Ranks an elite has on top of its place's.
    #[serde(default)]
    pub elite: u32,
    /// Ranks each difficulty level adds everywhere, and how many levels there are above the base game.
    #[serde(default)]
    pub per_level: u32,
    #[serde(default)]
    pub levels: u32,
    /// What rank 1, 2, 3... each add, on top of the ranks below. The rank after the last is the elite's piece of
    /// gear, which adds nothing here; past it the steps come again from rank 1.
    pub steps: Vec<RankStep>,
}

/// What one rank adds to the enemy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RankStep {
    /// This percent more life points.
    Life(u32),
    /// This much more ATK on its monsters.
    Attack(i32),
    /// Its later pools come this many turns earlier.
    PoolsEarly(u32),
}

/// The steps of a rank, summed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RankBonus {
    pub life_percent: u32,
    pub attack: i32,
    pub pools_early: u32,
}

impl RankRules {
    /// The rank of a place: `biome` biomes behind, whether it is past the chest, and the difficulty level.
    pub fn rank(&self, biome: usize, after_chest: bool, level: u32) -> u32 {
        let chest = if after_chest { self.after_chest } else { 0 };
        self.per_biome * biome as u32 + chest + self.per_level * level
    }

    /// Everything an enemy of `rank` has.
    pub fn bonus(&self, rank: u32) -> RankBonus {
        let mut sum = RankBonus::default();
        let round = self.steps.len() + 1;
        let reached = (0..rank as usize).filter_map(|r| self.steps.get(r % round));
        for step in reached {
            match *step {
                RankStep::Life(n) => sum.life_percent += n,
                RankStep::Attack(n) => sum.attack += n,
                RankStep::PoolsEarly(n) => sum.pools_early += n,
            }
        }
        sum
    }
}
