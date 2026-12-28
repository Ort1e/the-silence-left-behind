//! Finding relics: the chest floor (docs/design/game-design.md, "Run structure") and the events.

use super::{NodeKind, NodeRef, Run, RunState};
use crate::content::{ArchetypeDef, Content, RelicDef};

/// The relics a chest or a Reminder draws from: the class's, then the generic ones.
pub(super) fn relics_to_find(c: &Content, a: &ArchetypeDef) -> Vec<RelicDef> {
    // The starter relic is owned from the start: a save made before it still never finds it.
    let class = a.relics.iter().filter(|r| r.id != a.starter_relic);
    class.chain(&c.relics).cloned().collect()
}

impl Run {
    /// Goes to the chest `node` and opens it: one random class or neutral relic not owned yet
    /// (drafts and event relics never drop), offered, not owned. Then `take_chest_relic` to keep it, or `leave_chest` to refuse it.
    pub fn open_chest(&mut self, c: &Content, node: NodeRef) -> Result<(), String> {
        if !self.choices().contains(&node) {
            return Err(format!("node {node:?} can't be reached from here"));
        }
        if self.map.node(node).map(|n| n.kind) != Some(NodeKind::Chest) {
            return Err(format!("node {node:?} isn't a chest"));
        }
        self.scope(node);
        let a = c
            .archetype(&self.archetype)
            .ok_or(format!("unknown archetype '{}'", self.archetype))?;
        let found = self.pick_relic(&relics_to_find(c, a));
        self.go_to(node);
        self.state = RunState::Chest(found);
        Ok(())
    }

    /// Keeps the relic the open chest offers, then back to the map.
    pub fn take_chest_relic(&mut self) -> Result<(), String> {
        let RunState::Chest(Some(id)) = self.state.clone() else {
            return Err("no relic offered".to_owned());
        };
        if !self.relics.contains(&id) {
            self.relics.push(id);
        }
        self.state = RunState::Map;
        Ok(())
    }

    /// Closes the chest screen: back to the map. An offered relic is refused and stays in the pool.
    pub fn leave_chest(&mut self) -> Result<(), String> {
        if !matches!(self.state, RunState::Chest(_)) {
            return Err("no chest open".to_owned());
        }
        self.state = RunState::Map;
        Ok(())
    }

    /// A random generic relic not owned yet, owned at once; `None` if none is left.
    pub(crate) fn find_generic_relic(&mut self, c: &Content) -> Option<String> {
        let id = self.pick_relic(&c.relics)?;
        self.relics.push(id.clone());
        Some(id)
    }

    /// The relic an event names, owned at once; `None` if it is owned already.
    pub(crate) fn find_named_relic(&mut self, id: &str) -> Option<String> {
        if self.relics.iter().any(|r| r == id) {
            return None;
        }
        self.relics.push(id.to_owned());
        Some(id.to_owned())
    }

    /// A random relic from `relics` not owned yet, not owned here; `None` if none is left.
    pub(super) fn pick_relic(&mut self, relics: &[RelicDef]) -> Option<String> {
        let mut left = relics.to_vec();
        left.retain(|r| r.implemented() && !r.event_only && !self.relics.contains(&r.id));
        if left.is_empty() {
            return None;
        }
        Some(left.swap_remove(self.rng.below(left.len())).id)
    }
}
