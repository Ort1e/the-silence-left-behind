//! Memory shards: the amounts are drawn from the run's seed.

use super::Run;
use crate::rng::{Rng, mix};

/// Tells this draw apart from the next one of the run's rng.
const SALT: u64 = 0x5348_4152_4453;

impl Run {
    /// A number from `range` (min, max, both included; a max below the min counts as the min).
    /// Drawn from a copy of the run's rng that doesn't advance it, so a reward offer, which draws
    /// next, is the same as if no shards existed.
    pub(crate) fn roll_shards(&self, range: (u32, u32)) -> u32 {
        let (min, max) = (range.0, range.1.max(range.0));
        let mut rng = Rng::new(mix(self.rng.clone().next_u64() ^ SALT));
        min + rng.below((max - min) as usize + 1) as u32
    }
}
