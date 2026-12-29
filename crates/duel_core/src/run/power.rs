//! Archetype powers earned during the run (docs/design/game-design.md, "Rewards & powers").

use super::{Run, RunState, Stat};
use crate::content::Content;
use std::collections::BTreeMap;

/// The branch chosen for a power, by its id.
pub type Branches = BTreeMap<String, Stat>;

impl Run {
    /// The powers an event can still give: unlocked in the save, not owned by the run yet.
    pub(crate) fn locked_powers(&self, c: &Content) -> Vec<String> {
        let powers = c.archetype(&self.archetype).map(|a| &a.powers);
        powers
            .into_iter()
            .flatten()
            .filter(|p| self.unlockable.contains(&p.id) && !self.powers.contains(&p.id))
            .map(|p| p.id.clone())
            .collect()
    }

    /// Equips these owned powers for the next fights: 1 to `rules.energy.loadout` of them.
    pub fn equip(&mut self, c: &Content, ids: &[String]) -> Result<(), String> {
        if self.state != RunState::Map {
            return Err("powers are chosen between fights".to_owned());
        }
        let max = c.rules.energy.loadout;
        if !(1..=max).contains(&ids.len()) {
            return Err(format!("pick 1 to {max} powers, not {}", ids.len()));
        }
        for (i, id) in ids.iter().enumerate() {
            if !self.powers.contains(id) {
                return Err(format!("power '{id}' isn't owned"));
            }
            if ids[..i].contains(id) {
                return Err(format!("power '{id}' picked twice"));
            }
        }
        self.equipped = ids.to_vec();
        Ok(())
    }

    /// Marks the equipped power the next fights start on. Like the power a fight ended on, it is `last_power`.
    pub fn start_on(&mut self, id: &str) -> Result<(), String> {
        if self.state != RunState::Map {
            return Err("powers are chosen between fights".to_owned());
        }
        if !self.equipped.iter().any(|p| p == id) {
            return Err(format!("power '{id}' isn't equipped"));
        }
        self.last_power = Some(id.to_owned());
        Ok(())
    }

    /// Chooses the branch of an owned power, or its root (`None`). A branch needs its stat at the first step; losing
    /// the points later plays the root and keeps the choice.
    pub fn choose_branch(
        &mut self,
        c: &Content,
        id: &str,
        stat: Option<Stat>,
    ) -> Result<(), String> {
        if self.state != RunState::Map {
            return Err("powers are chosen between fights".to_owned());
        }
        if !self.powers.iter().any(|p| p == id) {
            return Err(format!("power '{id}' isn't owned"));
        }
        let Some(stat) = stat else {
            self.branches.remove(id);
            return Ok(());
        };
        let powers = c.archetype(&self.archetype).map(|a| &a.powers);
        let found = powers.and_then(|p| p.iter().find(|p| p.id == id));
        if found.and_then(|p| p.branch(stat)).is_none() {
            return Err(format!("power '{id}' has no {stat:?} branch"));
        }
        if self.steps_reached(c, stat) == 0 {
            let need = self.steps(c).0;
            return Err(format!("it needs {need} points in {stat:?}"));
        }
        self.branches.insert(id.to_owned(), stat);
        Ok(())
    }

    /// The branch `id` is played as now: the chosen one, if its stat still reaches it.
    pub fn active_branch(&self, c: &Content, id: &str) -> Option<Stat> {
        let stat = *self.branches.get(id)?;
        (self.steps_reached(c, stat) > 0).then_some(stat)
    }

    /// `active_branch` of every power that has one.
    pub fn active_branches(&self, c: &Content) -> Vec<(String, Stat)> {
        let ids = self.branches.keys();
        ids.filter_map(|id| Some((id.clone(), self.active_branch(c, id)?)))
            .collect()
    }

    /// The power the next fight starts on (`crate::starting_power`).
    pub fn starting_power(&self, c: &Content) -> Option<String> {
        let powers = c.archetype(&self.archetype).map(|a| &a.powers);
        let basic = |id: &str| powers.is_some_and(|p| p.iter().any(|x| x.id == id && x.basic));
        let loadout: Vec<(&str, bool)> = self
            .equipped
            .iter()
            .map(|id| (id.as_str(), basic(id)))
            .collect();
        crate::starting_power(&loadout, self.last_power.as_deref()).map(str::to_owned)
    }

    /// Gives one of `locked_powers` at random for the rest of the run, not equipped; `None` if there is none.
    pub fn unlock_power(&mut self, c: &Content) -> Option<String> {
        let mut left = self.locked_powers(c);
        if left.is_empty() {
            return None;
        }
        let id = left.swap_remove(self.rng.below(left.len()));
        self.powers.push(id.clone());
        Some(id)
    }
}
