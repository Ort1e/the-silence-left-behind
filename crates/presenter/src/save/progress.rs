//! What the save keeps of the runs that ended, and what an older save is given.

use super::{Keeper, Progress, VERSION};
use duel_core::Content;
use duel_core::run::challenge::RunResult;
use duel_core::run::unlock::run_end_unlocks;

impl Progress {
    /// Cards and relics seen face up: those never seen before are new.
    pub fn see(&mut self, ids: impl IntoIterator<Item = String>) {
        for id in ids {
            if self.seen.insert(id.clone()) {
                self.fresh.found.insert(id);
            }
        }
    }

    /// Keeps `result` if it beats the class's best: a win over a loss, then the floors cleared.
    pub(crate) fn keep_best(&mut self, archetype: &str, result: RunResult) {
        let better = |old: &RunResult| (result.won, result.floors) > (old.won, old.floors);
        if self.best.get(archetype).is_none_or(better) {
            self.best.insert(archetype.to_owned(), result);
        }
    }
}

impl Keeper {
    /// An older save had every Doctrine a first run opens now: it keeps them, and its records give its bests.
    pub(crate) fn upgrade(&mut self, c: &Content) {
        if self.save.version >= VERSION {
            return;
        }
        self.save.version = VERSION;
        let progress = &mut self.save.progress;
        let kept = run_end_unlocks(c, &progress.unlocked);
        progress.unlocked.extend(kept);
        for record in &self.save.challenge.records {
            progress.keep_best(&record.archetype, record.player);
        }
    }
}
