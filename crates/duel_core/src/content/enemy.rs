//! Enemy definitions: no deck, 3 pools by phase of the fight.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pool {
    /// Monster ids: one is summoned each turn.
    pub monsters: Vec<String>,
    /// Spell ids: one spell or trap each turn, among these and `traps`.
    pub spells: Vec<String>,
    /// Trap ids, set face-down.
    pub traps: Vec<String>,
    /// A spell or trap played on the pool's first turn, in place of the random one.
    #[serde(default)]
    pub opening: Option<String>,
    /// Its Vestiges in this phase, never drawn: Accord monsters (levels on the field), Cortege and Effigy monsters
    /// (materials on the field) and Amalgam monsters (`AmalgamSummon`).
    #[serde(default)]
    pub vestiges: Vec<String>,
    /// Monsters never drawn, only banished from here (`BanishFromDeck`).
    #[serde(default)]
    pub beyond: Vec<String>,
}

impl Pool {
    /// Every card of the pool, vestiges and the ones beyond included.
    pub fn cards(&self) -> impl Iterator<Item = &String> {
        self.monsters
            .iter()
            .chain(&self.spells)
            .chain(&self.traps)
            .chain(&self.opening)
            .chain(&self.vestiges)
            .chain(&self.beyond)
    }
}

/// How an enemy goes through its pools, `pool_turns` turns each (its biome's, `BiomeDef::pool_turns`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Rotation {
    /// One pass: it stays on pool 3.
    #[default]
    Once,
    /// After pool 3 comes pool 1 again; its monsters gain `atk` ATK for each cycle completed.
    Loop { atk: i32 },
}

impl Rotation {
    /// The pool of the enemy's n-th turn (1-based) and the cycles completed before it, with `pool_turns` turns
    /// per pool (at least 1); `skip` pools ahead of the turns (Oath Trial, a boss's `acts_at_life`).
    pub fn at(self, enemy_turn: u32, skip: u32, pool_turns: u32) -> (usize, u32) {
        let step = enemy_turn.saturating_sub(1) / pool_turns.max(1) + skip;
        match self {
            Rotation::Once => (step.min(2) as usize, 0),
            Rotation::Loop { .. } => ((step % 3) as usize, step / 3),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyDef {
    /// Folder name under data/enemies/ (filled in by the loader).
    #[serde(default)]
    pub id: String,
    pub life_points: i32,
    /// Pools for the enemy's turns 1–3, 4–6 and 7+ (with its biome's `pool_turns`: 3).
    pub pools: [Pool; 3],
    /// Whether it stays on pool 3 or starts over.
    #[serde(default)]
    pub rotation: Rotation,
    /// Design only, not played: the pools once every draft card is implemented.
    /// The generated docs show them; the engine only uses `pools`.
    #[serde(default)]
    pub planned_pools: Option<[Pool; 3]>,
    #[serde(default)]
    pub design_doc: Option<String>,
    /// Monsters that battled return to the pool at the end of the turn (Ringborn).
    /// Without it they stay on the field (The Gleaners).
    #[serde(default = "yes")]
    pub tag_out: bool,
    /// It summons from its pool only while it controls no monster (The Old Stag).
    #[serde(default)]
    pub lone: bool,
    /// Held by the map's boss node only; its life points have their own limits (`boss_life_points`).
    #[serde(default)]
    pub boss: bool,
    /// A manifestation of a Doctrine: its cards keep their flavor text hidden, the boss reveals none of them.
    #[serde(default)]
    pub doctrine: bool,
    /// Its field spell, in play when the fight starts.
    #[serde(default)]
    pub start_field: Option<String>,
    /// It always sets this card in this spell/trap zone, and keeps the zone free for it.
    #[serde(default)]
    pub fixed_zone: Option<FixedZone>,
    /// A boss's acts: each time its life falls to one of these percents of its starting life, its next turn plays
    /// one pool ahead (one more pool a turn at most), on top of the turns. Falling, from 99 to 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acts_at_life: Vec<u32>,
    /// How many monsters its turn summons from its pool (1 when unset). Only a boss may have more:
    /// it fills the stage the way a boss should. Spells and traps stay at one a turn.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub summons_per_turn: u32,
    /// A boss's last act (the last of `acts_at_life`) starts at once, in the player's turn that brings its life to
    /// that percent: its summons and its opening card come before the player acts again. Bosses only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub last_act_at_once: bool,
}

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

/// A card an enemy always sets in the same spell/trap zone (`zone`, from 0).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedZone {
    pub card: String,
    pub zone: usize,
}

fn yes() -> bool {
    true
}
