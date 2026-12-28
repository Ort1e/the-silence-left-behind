//! Archetype powers earned during the run (docs/design/game-design.md, "Rewards & powers").

use super::{Run, RunState};
use crate::content::Content;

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
