//! Gear outside the fights: the boss's choice, and wearing on the traveler's page.

use super::{Screen, Session};
use duel_core::content::Slot;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::Run;

impl Session {
    /// The pieces on offer, the run's first or a boss's: takes the one picked, or none.
    pub fn take_gear(&mut self) {
        let slot = self.flow.picked().first().copied();
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        match run.take_gear(&self.content, slot) {
            Ok(()) => {
                self.flow.clear_picked();
                self.trace(TrailStep::Do(Choice::TakeGear(slot)));
                self.error = None;
                self.show_run();
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Is a choice of pieces on screen?
    pub fn gear_offered(&self) -> bool {
        let run = self.flow.run();
        run.is_some_and(|r| r.gear_offered().is_some())
    }

    /// The piece at `place` of the traveler's page: the three slots, then the bag.
    pub fn piece_at(&self, place: usize) -> Option<String> {
        let run = self.flow.run()?;
        match Slot::ALL.get(place) {
            Some(&slot) => run.gear.in_slot(&self.content, slot).map(|g| g.id.clone()),
            None => run.gear.bag.get(place - Slot::ALL.len()).cloned(),
        }
    }

    /// The piece picked on the traveler's page, waiting to be confirmed.
    pub fn piece_pick(&self) -> Option<&str> {
        self.pages.piece_pick()
    }

    /// Picks the piece at `place`, or unpicks it.
    pub fn pick_piece(&mut self, place: usize) {
        let Some(id) = self.piece_at(place) else {
            return;
        };
        let pick = (self.piece_pick() != Some(id.as_str())).then_some(id);
        self.forget_traveler_picks();
        self.pages.set_piece_pick(pick);
    }

    /// The run once the picked piece is worn, or taken off if it is; why not, if it can't be.
    pub(crate) fn with_piece_changed(&self) -> Option<Result<Run, String>> {
        let mut run = self.flow.run()?.clone();
        let id = self.piece_pick()?;
        let done = match run.gear.worn.iter().any(|x| x == id) {
            true => run.take_off(&self.content, id),
            false => run.wear(&self.content, id),
        };
        Some(done.map(|()| run))
    }

    pub fn can_change_gear(&self) -> bool {
        matches!(self.with_piece_changed(), Some(Ok(_)))
    }

    /// Wears the picked piece, or takes it off.
    pub fn change_gear(&mut self) {
        let Some(id) = self.piece_pick().map(str::to_owned) else {
            return;
        };
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        let choice = match run.gear.worn.contains(&id) {
            true => Choice::TakeOff(id),
            false => Choice::Wear(id),
        };
        match choice.apply(&self.content, run) {
            Ok(_) => {
                self.trace(TrailStep::Do(choice));
                self.pages.set_piece_pick(None);
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Nothing of the traveler's page is picked.
    pub(super) fn forget_traveler_picks(&mut self) {
        self.pages.set_stat_pick(None);
        self.pages.set_piece_pick(None);
    }

    /// The Traveler page, opened or left.
    pub(super) fn show_traveler(&mut self, screen: Screen) {
        self.forget_traveler_picks();
        self.error = None;
        self.screen = screen;
    }
}
