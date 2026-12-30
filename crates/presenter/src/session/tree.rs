//! The traveler's second page: the Power tree. A power is shown, a branch (or its root) picked, then confirmed.

use super::Session;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::{Run, Stat};

/// What the page shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TreePage {
    /// The power shown, by its place among the run's.
    pub power: usize,
    /// The place picked, waiting to be confirmed: 0 the root, then the branches.
    pub pick: Option<usize>,
}

impl Session {
    /// Traveler page: shows the Power tree.
    pub fn open_tree(&mut self) {
        self.forget_traveler_picks();
        self.pages.set_tree(Some(TreePage::default()));
    }

    /// Back to the first page, nothing picked.
    pub fn close_tree(&mut self) {
        self.forget_traveler_picks();
        self.pages.set_tree(None);
    }

    /// Shows the tree of the run's power at `i`.
    pub fn show_tree_power(&mut self, i: usize) {
        let owned = self.flow.run().map_or(0, |r| r.powers.len());
        if i < owned {
            self.pages.set_tree(Some(TreePage {
                power: i,
                pick: None,
            }));
        }
    }

    /// The branch at `slot` of the power shown: `Some(None)` is its root, `None` no such place.
    fn branch_at(&self, run: &Run, slot: usize) -> Option<(String, Option<Stat>)> {
        let id = run.powers.get(self.pages.tree()?.power)?;
        let a = self.content.archetype(&run.archetype)?;
        let power = a.powers.iter().find(|p| &p.id == id)?;
        let stat = match slot.checked_sub(1) {
            None => None,
            Some(b) => Some(power.branches.get(b)?.stat),
        };
        Some((id.clone(), stat))
    }

    /// `true` if the place `slot` can be chosen now: not the one chosen, and its points are there.
    pub fn can_choose(&self, slot: usize) -> bool {
        let Some(run) = self.flow.run() else {
            return false;
        };
        let Some((id, stat)) = self.branch_at(run, slot) else {
            return false;
        };
        run.branches.get(&id).copied() != stat
            && stat.is_none_or(|s| run.steps_reached(&self.content, s) > 0)
    }

    /// Picks the place `slot`, or unpicks it.
    pub fn pick_branch(&mut self, slot: usize) {
        if !self.can_choose(slot) {
            return;
        }
        if let Some(mut page) = self.pages.tree() {
            page.pick = (page.pick != Some(slot)).then_some(slot);
            self.pages.set_tree(Some(page));
        }
    }

    /// Chooses what is picked.
    pub fn choose_branch(&mut self) {
        let Some(mut page) = self.pages.tree() else {
            return;
        };
        let pick = self
            .flow
            .run()
            .and_then(|run| self.branch_at(run, page.pick?));
        let Some((id, stat)) = pick else {
            return;
        };
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        match run.choose_branch(&self.content, &id, stat) {
            Ok(()) => {
                self.trace(TrailStep::Do(Choice::Branch(id, stat)));
                page.pick = None;
                self.pages.set_tree(Some(page));
            }
            Err(e) => self.error = Some(e),
        }
    }
}
