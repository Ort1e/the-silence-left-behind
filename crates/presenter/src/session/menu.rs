//! The start menu and what it opens.

use super::{Screen, Session};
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

    /// Every card seen so far, from its first page.
    pub fn open_collection(&mut self) {
        self.turn_collection(0);
        self.screen = Screen::Collection;
    }

    /// The gear found, on the traveler of the last run set up.
    pub fn open_binder(&mut self) {
        let travelers = crate::view::playable(self);
        let last = travelers.iter().position(|a| a.id == self.setup.archetype);
        self.turn_binder(last.unwrap_or(0));
        self.screen = Screen::Binder;
    }

    /// Asks before the progression is erased.
    pub fn ask_reset(&mut self) {
        self.screen = Screen::ResetProgress;
    }

    /// Back from the question to the options.
    pub fn keep_progress(&mut self) {
        self.screen = Screen::Options;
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
