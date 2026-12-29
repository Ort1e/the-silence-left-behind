//! The traveler's page: the run's stats, and placing a point on the map. A stat is picked first and then confirmed,
//! since a point can't be taken back.

use super::{Screen, Session};
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::Stat;

impl Session {
    /// Map: opens the traveler's page.
    pub fn open_traveler(&mut self) {
        if self.flow.run().is_none() {
            return;
        }
        self.pages.set_tree(None);
        self.show_traveler(Screen::Traveler);
    }

    /// The stat picked, waiting to be confirmed.
    pub fn stat_pick(&self) -> Option<Stat> {
        self.pages.stat_pick()
    }

    /// `true` if a point can be put in `stat` now.
    pub fn can_raise(&self, stat: Stat) -> bool {
        let run = self.flow.run();
        run.is_some_and(|r| r.stats.points > 0 && r.can_raise(&self.content, stat))
    }

    /// Picks `stat`, or unpicks it.
    pub fn pick_stat(&mut self, stat: Stat) {
        if !self.can_raise(stat) {
            return;
        }
        let pick = (self.stat_pick() != Some(stat)).then_some(stat);
        self.forget_traveler_picks();
        self.pages.set_stat_pick(pick);
    }

    /// Puts the point in the picked stat.
    pub fn place_point(&mut self) {
        let Some(stat) = self.stat_pick() else {
            return;
        };
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        match run.raise(&self.content, stat) {
            Ok(()) => {
                self.trace(TrailStep::Do(Choice::Raise(stat)));
                self.pages.set_stat_pick(None);
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// From the Power tree back to the stats, else back to the map, nothing picked left.
    pub fn leave_traveler(&mut self) {
        if self.pages.tree().is_some() {
            self.pages.set_tree(None);
            return;
        }
        self.show_traveler(Screen::Map);
    }
}
