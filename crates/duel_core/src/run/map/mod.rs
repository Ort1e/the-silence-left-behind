//! The run map (docs/design/game-design.md, "Run structure"): floors of nodes linked upward,
//! one boss on top. Numbers in `data/rules.ron` (`map`).

mod elites;
mod enemies;
mod events;
mod kinds;
mod paths;
mod reminders;

use crate::content::Content;
use crate::rng::{Rng, mix};
use serde::{Deserialize, Serialize};

/// What a node holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Fight,
    /// A harder fight, against an enemy wearing a piece of gear; not always avoidable (`rules.map.elites`).
    Elite,
    /// No fight; a floor can hold events and fights (`rules.map.events`).
    Event,
    /// A relic, no fight (every node of `rules.map.chest_floor`).
    Chest,
    /// Gives back starting life, no fight (every node of `rules.map.rest_floor`).
    Rest,
    /// No fight; a shop where memory shards buy cards, a relic and a removal (`rules.map.reminders`).
    Reminder,
    Boss,
}

impl NodeKind {
    /// An enemy is fought there.
    pub fn fights(self) -> bool {
        matches!(self, NodeKind::Fight | NodeKind::Elite | NodeKind::Boss)
    }
}

/// A node: (floor, index in that floor).
pub type NodeRef = (usize, usize);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub kind: NodeKind,
    /// The enemy fought there; empty on any node without a fight.
    pub enemy: String,
    /// The event there (`Content::event`); empty on any other node.
    pub event: String,
    /// Column in the map grid (0 = left), for drawing.
    pub column: usize,
    /// Indexes of the nodes it leads to, in the next floor.
    pub next: Vec<usize>,
}

/// `floors[0]` is the bottom (where the run starts); the last floor holds the boss alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Map {
    pub floors: Vec<Vec<Node>>,
    /// Columns of the grid.
    pub width: usize,
}

impl Map {
    /// The first biome's map.
    pub(crate) fn generate(c: &Content, seed: u64) -> Result<Map, String> {
        Map::generate_biome(c, seed, 0)
    }

    /// `rules.map.paths` random walks up `rules.map.floors` floors; each step moves at most one
    /// column and never crosses an earlier step. The visited cells become the fight nodes, except
    /// on `rules.map.chest_floor` (all chests) and `rules.map.rest_floor` (all rest sites): whole floors,
    /// so every path meets exactly one of each. Then some fights become
    /// events (`rules.map.events`), each with its own event, and the fights get their enemy: no event and no enemy twice
    /// on a path; the boss node holds a `boss` enemy, the fights never do. The seed alone decides: the class and what happens in the run never change the map.
    /// The `biome`th biome of `data/biomes.ron` gives the enemies, the boss and the events; the layout is the same.
    /// The first biome's map comes from the seed as it always did; each next one from the seed and its index.
    pub fn generate_biome(c: &Content, seed: u64, biome: usize) -> Result<Map, String> {
        let b = c
            .biome(biome)
            .ok_or(format!("no biome {biome} in data/biomes.ron"))?;
        // Mixed first: neighboring run seeds give unrelated maps.
        let biome_seed = seed.wrapping_add((biome as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = Rng::new(mix(biome_seed));
        let rules = &c.rules.map;
        let (floors, width) = (rules.floors.max(1), rules.width.max(1));
        // The biome's ids that name an enemy of that kind (`check` refuses the others), sorted.
        fn ids<'a>(c: &Content, list: &'a [String], boss: bool) -> Vec<&'a str> {
            let of_kind = |id: &&String| c.enemy(id).is_some_and(|e| e.boss == boss);
            let mut ids: Vec<&str> = list.iter().filter(of_kind).map(String::as_str).collect();
            ids.sort_unstable();
            ids
        }
        let (enemies, bosses) = (ids(c, &b.enemies, false), ids(c, &b.bosses, true));
        if enemies.is_empty() || bosses.is_empty() {
            return Err("data/enemies: a run needs an enemy and a boss".to_owned());
        }
        let (visited, steps) = walk_paths(&mut rng, rules.paths, floors, width);
        let mut out: Vec<Vec<Node>> = Vec::with_capacity(floors + 1);
        for (f, row) in visited.iter().enumerate() {
            let cols: Vec<usize> = (0..width).filter(|&x| row[x]).collect();
            let nodes = cols
                .iter()
                .map(|&col| {
                    let mut next: Vec<usize> = if f + 1 < floors {
                        steps[f]
                            .iter()
                            .filter(|s| s.0 == col)
                            // Index in the next floor = visited columns left of the target.
                            .map(|s| visited[f + 1][..s.1].iter().filter(|v| **v).count())
                            .collect()
                    } else {
                        vec![0]
                    };
                    next.sort_unstable();
                    let kind = if rules.chest_floor == Some(f) {
                        NodeKind::Chest
                    } else if rules.rest_floor == Some(f) {
                        NodeKind::Rest
                    } else {
                        NodeKind::Fight
                    };
                    Node {
                        kind,
                        enemy: String::new(),
                        event: String::new(),
                        column: col,
                        next,
                    }
                })
                .collect();
            out.push(nodes);
        }
        out.push(vec![Node {
            kind: NodeKind::Boss,
            enemy: bosses[rng.below(bosses.len())].to_owned(),
            event: String::new(),
            column: width / 2,
            next: Vec::new(),
        }]);
        kinds::place_events(&mut out, rules.events, &mut rng);
        reminders::place_reminders(&mut out, rules.reminders, &mut rng);
        let known = |id: &&String| c.event(id).is_some();
        let mut ids: Vec<&str> = b.events.iter().filter(known).map(String::as_str).collect();
        ids.sort_unstable();
        events::name_events(&mut out, &ids, &mut rng)?;
        enemies::name_enemies(&mut out, &enemies, &mut rng)?;
        let wears = |id: &&str| {
            c.gear
                .iter()
                .any(|g| g.signature_of.as_deref() == Some(*id))
        };
        let wearers: Vec<&str> = enemies.iter().copied().filter(wears).collect();
        let above_chest = rules.chest_floor.map_or(0, |f| f + 1);
        elites::place_elites(&mut out, above_chest, &wearers, rules.elites, &mut rng);
        Ok(Map { floors: out, width })
    }

    pub fn node(&self, at: NodeRef) -> Option<&Node> {
        self.floors.get(at.0).and_then(|f| f.get(at.1))
    }

    /// The boss floor's index.
    pub(crate) fn boss_floor(&self) -> usize {
        self.floors.len() - 1
    }
}

/// `paths` random walks up the floors. Returns visited[floor][column], and steps[floor] = (from column,
/// to column) toward floor + 1.
#[expect(
    clippy::type_complexity,
    reason = "two grids, read once by the map's generation"
)]
fn walk_paths(
    rng: &mut Rng,
    paths: usize,
    floors: usize,
    width: usize,
) -> (Vec<Vec<bool>>, Vec<Vec<(usize, usize)>>) {
    let mut visited = vec![vec![false; width]; floors];
    let mut steps: Vec<Vec<(usize, usize)>> = vec![Vec::new(); floors];
    for _ in 0..paths.max(1) {
        let mut col = rng.below(width);
        visited[0][col] = true;
        for f in 1..floors {
            let mut to = (col + rng.below(3)).saturating_sub(1).min(width - 1);
            // A diagonal step that would cross an earlier one goes straight up instead.
            if to != col && steps[f - 1].contains(&(to, col)) {
                to = col;
            }
            if !steps[f - 1].contains(&(col, to)) {
                steps[f - 1].push((col, to));
            }
            visited[f][to] = true;
            col = to;
        }
    }
    (visited, steps)
}
