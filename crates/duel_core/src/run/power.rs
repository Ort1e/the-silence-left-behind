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
