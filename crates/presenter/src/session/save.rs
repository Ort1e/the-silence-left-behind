//! The save: the run is kept each time it is back on the map, and once it goes to a node.

use super::Session;
use super::journal::End;
use crate::save::{Keeper, Store};
use duel_core::RunResult;
use duel_core::run::{NodeRef, RunSave, RunState, unlock};

impl Session {
    /// Reads the save kept there, and keeps this session's progress there from now on.
    pub fn keep_in(&mut self, store: Store) {
        self.keeper = Keeper::open(store);
        self.speed = self.keeper.save.settings.speed;
        self.keeper.upgrade(&self.content);
        // Unlocks this data doesn't know any more are left out.
        let progress = &mut self.keeper.save.progress;
        progress.unlocked = unlock::known_unlocks(&self.content, &progress.unlocked);
        let saved = self
            .keeper
            .save
            .run
            .as_ref()
            .map(|r| r.restore(&self.content));
        if let Some(Err(why)) = &saved {
            self.keeper.run_lost(why);
        }
        self.see_saved(saved.and_then(Result::ok).as_ref());
    }

    /// The run to continue from the menu.
    pub fn saved_run(&self) -> Option<&RunSave> {
        self.keeper.save.run.as_ref()
    }

    /// Goes on with the saved run, from the map.
    pub fn resume(&mut self) {
        let Some(saved) = self.saved_run() else {
            return;
        };
        match saved.restore(&self.content) {
            Ok(run) => {
                self.seed = run.seed;
                self.bout.set_archetype(run.archetype.clone());
                let save = &self.keeper.save.challenge;
                self.flow
                    .resume(run, save.racing.clone(), save.trail.clone());
                self.bout.close();
                self.bout.forget_record();
                self.pages.set_inventory(None);
                self.error = None;
                self.screen = self.map_screen();
                self.see_run();
                self.resume_journal();
            }
            Err(why) => self.keeper.run_lost(&why),
        }
    }

    /// Keeps the run as it is on the map, and its journal. Anywhere else the last save stays.
    pub(super) fn keep_run(&mut self) {
        // The bot's run, watched: never kept.
        if self.mirror.detached() {
            return;
        }
        if let Some(save) = self.flow.run().and_then(|r| r.save()) {
            self.put_run(save);
            self.journal_to_save();
            self.keeper.write();
        }
    }

    /// The run as it is on the map, about to go to `node`.
    pub(super) fn before(&self, node: NodeRef) -> Option<RunSave> {
        let mut save = self.flow.run()?.save()?;
        save.commit(node);
        Some(save)
    }

    /// The run went to a node: `before` tells where it was. The journal of the map stays: a run resumed
    /// from here goes to that node again, and writes it once.
    pub(super) fn keep_gone(&mut self, before: Option<RunSave>) {
        if let Some(save) = before.filter(|_| !self.mirror.detached()) {
            self.put_run(save);
            self.keeper.write();
        }
    }

    /// The saved run, and what it races against.
    fn put_run(&mut self, run: RunSave) {
        self.keeper.save.run = Some(run);
        self.keeper.save.challenge.racing = self.flow.challenge().cloned();
        self.keeper.save.challenge.trail = self.flow.trail().to_vec();
    }

    /// The run is over: a won one reveals flavor texts and unlocks the next thing.
    pub(super) fn end_run(&mut self) {
        let won = self.flow.run().is_some_and(|r| r.state == RunState::Won);
        let closed = self.close_journal(&if won { End::Won } else { End::Lost });
        // A cheated run (the console) records, reveals and unlocks nothing.
        let honest = self.flow.run().is_some_and(|r| !r.cheated);
        if let Some(result) = self.flow.run().and_then(RunResult::of) {
            self.record_race(result, if won { "won" } else { "lost" });
        }
        let won = self
            .flow
            .run()
            .filter(|r| r.state == RunState::Won && honest);
        let progress = &mut self.keeper.save.progress;
        let revealed = won.map_or(vec![], |r| r.reveal(&self.content, &progress.revealed));
        let cards = &self.content.cards;
        let ids = revealed.iter().map(|&c| cards.get(c).id.clone());
        progress.revealed.extend(ids.clone());
        // The story may tell of a card never met: the collection turns it up, or its text couldn't be read.
        progress.seen.extend(ids);
        // Won or lost, a first run opens its Doctrines; then a win unlocks its own thing.
        let mut unlocked = match honest {
            true => unlock::run_end_unlocks(&self.content, &progress.unlocked),
            false => Vec::new(),
        };
        progress.unlocked.extend(unlocked.clone());
        let next =
            won.and_then(|r| unlock::next_unlock(&self.content, &r.archetype, &progress.unlocked));
        progress.unlocked.extend(next.clone());
        unlocked.splice(0..0, next);
        if let Some(run) = self.flow.run().filter(|_| honest)
            && let Some(result) = RunResult::of(run)
        {
            progress.keep_best(&run.archetype, result);
        }
        self.flow.set_prizes(revealed, unlocked);
        let saved = self.keeper.save.run.take();
        if saved.is_some()
            || closed
            || !self.flow.revealed().is_empty()
            || !self.flow.unlocked().is_empty()
        {
            self.keeper.write();
        }
    }

    /// The run is given up or lost: nothing to continue.
    pub(super) fn forget_run(&mut self) {
        if self.keeper.save.run.take().is_some() {
            self.keeper.write();
        }
    }
}
