//! The start menu and what it opens.

use super::{Screen, Session};
use crate::nav::Sheet;
use crate::text::{Say, Voice};
use duel_core::Lang;
use duel_core::RunResult;

impl Session {
    /// The language of the text.
    pub fn lang(&self) -> Lang {
        self.keeper.save.language
    }

    /// What `t` says, in the language in use.
    pub fn say(&self, t: impl Say) -> String {
        self.voice().say(t)
    }

    pub fn voice(&self) -> Voice<'_> {
        Voice {
            lang: self.lang(),
            content: &self.content,
        }
    }

    /// Switches to the other language, and keeps the choice.
    pub fn switch_language(&mut self) {
        self.keeper.save.language = self.lang().next();
        self.keeper.write();
    }

    /// The start menu. The run in progress is left; it stays the saved one, if it isn't over.
    pub fn open_menu(&mut self) {
        self.drop_watch();
        self.flow.leave();
        self.pages.set_inventory(None);
        self.error = None;
        self.setup.error = None;
        self.bout.close();
        self.screen = Screen::Menu;
    }

    /// Accepts sending anonymous balance analytics.
    pub fn accept_analytics(&mut self) {
        self.set_analytics(crate::save::AnalyticsConsent::Accepted);
    }

    /// Declines sending anonymous balance analytics.
    pub fn decline_analytics(&mut self) {
        self.set_analytics(crate::save::AnalyticsConsent::Declined);
    }

    /// Class and seed of a new run.
    pub fn open_new_run(&mut self) {
        let playable = crate::view::playable(self);
        if !playable.iter().any(|a| a.id == self.setup.archetype)
            && let Some(first) = playable.first().map(|a| a.id.clone())
        {
            self.setup.archetype = first;
            self.setup.load_archetype(&self.content);
        }
        self.setup.seed = self.draw_seed().to_string();
        self.setup.error = None;
        self.screen = match self.tutorial_done() {
            true => Screen::NewRun,
            false => Screen::TutorialOffer,
        };
    }

    /// A single fight, set up by hand.
    pub fn open_setup(&mut self) {
        self.setup.seed = self.draw_seed().to_string();
        self.screen = Screen::Setup;
    }

    /// Every card seen so far: a book taken from the shelf, so on its cover.
    pub fn open_collection(&mut self) {
        self.pages.show_collection_cover();
        self.screen = Screen::Collection;
    }

    /// The gear found: a book taken from the shelf, so on its cover.
    pub fn open_binder(&mut self) {
        self.pages.show_binder_cover();
        self.screen = Screen::Binder;
    }

    /// The powers and the relics: a book taken from the shelf, so on its cover.
    pub fn open_powers(&mut self) {
        self.pages.show_powers_cover();
        self.screen = Screen::Powers;
    }

    /// The starting loadout chosen for `class`: one piece per slot, worn at the start of a run.
    pub fn starting_pieces(&self, class: &str) -> Vec<String> {
        self.keeper
            .save
            .progress
            .binders
            .get(class)
            .map_or_else(Vec::new, |b| b.starting.clone())
    }

    /// Sets `id` as the starting piece of its slot for `class`, replacing the previous one.
    pub fn set_starting_piece(&mut self, class: &str, id: &str) {
        if self.content.piece(id).is_none() {
            return;
        }
        let binder = self
            .keeper
            .save
            .progress
            .binders
            .entry(class.to_owned())
            .or_default();
        binder.set_starting(&self.content, id);
        self.keeper.write();
    }

    /// Removes the starting piece of `slot` for `class`, if any.
    pub fn clear_starting_piece(&mut self, class: &str, slot: duel_core::content::Slot) {
        let Some(binder) = self.keeper.save.progress.binders.get_mut(class) else {
            return;
        };
        if binder.clear_starting(&self.content, slot).is_some() {
            self.keeper.write();
        }
    }

    /// Toggles the piece at `gear_index` as the starting one of its slot, for the traveler shown.
    pub fn toggle_starting_piece(&mut self, gear_index: usize) {
        let Some(page) = self.pages.binder_page() else {
            return;
        };
        let travelers = crate::view::playable(self);
        let Some(a) = travelers.get(page) else {
            return;
        };
        let class = a.id.clone();
        let Some(g) = self.content.gear.get(gear_index) else {
            return;
        };
        let id = g.id.clone();
        let already = self.starting_pieces(&class).contains(&id);
        if already {
            self.clear_starting_piece(&class, g.slot);
        } else {
            self.set_starting_piece(&class, &id);
        }
    }

    /// Asks before the progression is erased (from the start menu's options, which close with it).
    pub fn ask_reset(&mut self) {
        self.nav.close(Sheet::Options);
        self.screen = Screen::ResetProgress;
    }

    /// Back from the question to the menu.
    pub fn keep_progress(&mut self) {
        self.screen = Screen::Menu;
    }

    /// Is there something to erase, and may it be?
    pub fn can_reset(&self) -> bool {
        self.keeper.can_write() && self.keeper.holds_something()
    }

    /// Erases the save: the run in progress and all that was revealed.
    pub fn reset_progress(&mut self) {
        if self.can_reset() {
            self.keeper.reset();
            self.open_menu();
        }
    }

    /// Gives the run up: nothing to continue.
    pub fn abandon(&mut self) {
        // Not the run on screen: the saved one stays.
        if self.mirror.detached() {
            return;
        }
        self.close_journal(&super::journal::End::GivenUp);
        if let Some(run) = self.flow.run() {
            let lost = RunResult::lost(run);
            self.record_race(lost, "abandoned");
        }
        self.forget_run();
        self.open_menu();
    }
}
