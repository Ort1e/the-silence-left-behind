//! From one biome to the next (docs/design/game-design.md, "Run structure"): beating a boss leads to the next
//! biome's map, with life back on arrival; beating the last one wins the run.

use super::{Map, Run, RunState};
use crate::content::Content;

impl Run {
    /// The boss is beaten (its upgrade taken, if one was offered): the next biome, on its map, or the run is won
    /// after the last one. Arriving, the starting life goes up to `life.biome_heal_percent` of the maximum.
    pub(super) fn after_boss(&mut self, c: &Content) -> Result<RunState, String> {
        if c.last_biome(self.biome) {
            self.temper_on_win();
            return Ok(RunState::Won);
        }
        let next = self.biome + 1;
        self.map = Map::generate_biome(c, self.seed, next)?;
        self.biome = next;
        self.path.clear();
        self.committed = None;
        self.renew_free_removal();
        let max = self.max_life(c);
        let healed = max * c.rules.life.biome_heal_percent as i32 / 100;
        self.start_life = self.start_life.max(healed.min(max));
        Ok(RunState::Map)
    }

    /// Floor `floor` of the current biome counted from the start of the run: every biome before it counts whole
    /// (its boss floor included; all biomes have the same layout). The same as `floor` in the first biome.
    pub fn run_floor(&self, floor: usize) -> usize {
        self.biome * self.map.floors.len() + floor
    }

    /// `floors_cleared`, counted from the start of the run.
    pub fn run_floors_cleared(&self) -> usize {
        self.run_floor(self.floors_cleared())
    }
}
