//! A run kept between two sessions (docs/design/game-design.md, "Saved progress"): always as it was on the map.
//! What is read back may come from other game data or an edited file: `restore` checks everything a run relies on.

use super::{Map, NodeKind, NodeRef, Run, RunState, TrailStep};
use crate::Setup;
use crate::content::Content;
use serde::{Deserialize, Serialize};

/// Cards gone from the game that a saved run may hold, each with the card it now holds instead.
const REPLACED: &[(&str, &str)] = &[("long_wake", "barred_way")];

/// A saved run: only `restore` gives it back.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RunSave(Run);

impl Run {
    /// The run to keep; `None` unless it is on the map.
    pub fn save(&self) -> Option<RunSave> {
        (self.state == RunState::Map).then(|| RunSave(self.clone()))
    }
}

impl RunSave {
    /// The run went to `node` since: once restored, it can't go anywhere else.
    pub fn commit(&mut self, node: NodeRef) {
        self.0.committed = Some(node);
    }

    pub fn archetype(&self) -> &str {
        &self.0.archetype
    }

    /// Floors cleared, and floors in all.
    pub fn floors(&self) -> (usize, usize) {
        (self.0.floors_cleared(), self.0.map.floors.len())
    }

    /// The run, if it can go on with this content.
    pub fn restore(&self, c: &Content) -> Result<Run, String> {
        let mut run = self.0.clone();
        // Only `cards`: `removed` names starter cards, and none of these was one.
        for id in &mut run.cards {
            if let Some((_, new)) = REPLACED.iter().find(|(old, _)| old == id) {
                *id = (*new).to_owned();
            }
        }
        if c.biome(run.biome).is_none() {
            return Err(format!("biome {} isn't in data/biomes.ron", run.biome));
        }
        check_map(&run.map, c)?;
        check_path(&run)?;
        if !run.rng.is_valid() {
            return Err("its random numbers are damaged".to_owned());
        }
        let full = run.max_life(c);
        if !(1..=full).contains(&run.start_life) {
            return Err(format!("{} life points, not 1 to {full}", run.start_life));
        }
        check_powers(&run, c)?;
        check_fight(&run, c)?;
        Ok(run)
    }

    /// The run with the `steps` done since it was saved on the map applied on it, so a game closed in the
    /// middle of a node comes back there. The steps must be of the content's data hash (they hold card
    /// numbers); whether they were is the caller's check. A going to a fight node is not a step, its end
    /// is: the committed node's fight is entered first, not played. `Err`: a step is refused — `restore`
    /// alone is the run then.
    pub fn restore_steps(&self, c: &Content, steps: &[TrailStep]) -> Result<Run, String> {
        let mut run = self.restore(c)?;
        if steps.is_empty() {
            return Ok(run);
        }
        if matches!(steps.first(), Some(TrailStep::Fought { .. })) {
            let node = run.committed.ok_or("a fight's end without its node")?;
            run.enter(c, node, false)?;
        }
        run.committed = None;
        for step in steps {
            step.apply(c, &mut run).map(|_| ())?;
        }
        Ok(run)
    }
}

/// Every node leads somewhere and holds something that exists.
fn check_map(map: &Map, c: &Content) -> Result<(), String> {
    let Some((top, floors)) = map.floors.split_last() else {
        return Err("its map is empty".to_owned());
    };
    let boss = |n: &super::Node| n.kind == NodeKind::Boss;
    if top.len() != 1 || !boss(&top[0]) || floors.iter().flatten().any(boss) {
        return Err("its map needs one boss, at the top".to_owned());
    }
    for (f, floor) in map.floors.iter().enumerate() {
        let above = map.floors.get(f + 1).map_or(0, Vec::len);
        if floor.is_empty() {
            return Err(format!("floor {f} of its map is empty"));
        }
        for n in floor {
            let ends = n.next.is_empty() && above > 0;
            if ends || n.column >= map.width || n.next.iter().any(|&i| i >= above) {
                return Err(format!("floor {f} of its map is damaged"));
            }
            match n.kind {
                kind if kind.fights() && c.enemy(&n.enemy).is_none() => {
                    return Err(format!("unknown enemy '{}'", n.enemy));
                }
                NodeKind::Event if c.event(&n.event).is_none() => {
                    return Err(format!("unknown event '{}'", n.event));
                }
                _ => {}
            }
        }
    }
    Ok(())
}

/// The nodes visited follow the links of the map, and the boss is still to come.
fn check_path(run: &Run) -> Result<(), String> {
    let mut walk = run.clone();
    walk.path.clear();
    for &node in &run.path {
        if !walk.linked().contains(&node) {
            return Err(format!("its path can't go to {node:?}"));
        }
        walk.path.push(node);
    }
    let left = walk.linked();
    if left.is_empty() {
        return Err("it is over".to_owned());
    }
    match run.committed {
        Some(node) if !left.contains(&node) => Err(format!("it can't go to {node:?}")),
        _ => Ok(()),
    }
}

fn check_powers(run: &Run, c: &Content) -> Result<(), String> {
    let a = c
        .archetype(&run.archetype)
        .ok_or(format!("unknown archetype '{}'", run.archetype))?;
    let unknown = |id: &&String| !a.powers.iter().any(|p| p.id == **id);
    if let Some(id) = run.powers.iter().chain(&run.unlockable).find(unknown) {
        return Err(format!("unknown power '{id}'"));
    }
    if let Some(id) = run
        .last_power
        .as_ref()
        .filter(|id| !run.powers.contains(id))
    {
        return Err(format!("its last power '{id}' is not owned"));
    }
    let no_branch = |(id, stat): &(&String, &crate::run::Stat)| {
        let power = a.powers.iter().find(|p| p.id == **id);
        !run.powers.contains(id) || power.and_then(|p| p.branch(**stat)).is_none()
    };
    if let Some((id, stat)) = run.branches.iter().find(no_branch) {
        return Err(format!("power '{id}' can't have its {stat:?} branch"));
    }
    // The rules of the powers screen.
    run.clone().equip(c, &run.equipped)
}

/// A fight starts with its deck, powers and relics.
fn check_fight(run: &Run, c: &Content) -> Result<(), String> {
    let setup = Setup {
        add: run.cards.clone(),
        remove: run.removed.clone(),
        powers: run.equipped.clone(),
        branches: run.active_branches(c),
        relics: run.relics.clone(),
        ..Setup::default()
    };
    let boss = &run.map.floors[run.map.boss_floor()][0].enemy;
    crate::fight_with(c, &run.archetype, boss, run.seed, &setup).map(|_| ())
}
