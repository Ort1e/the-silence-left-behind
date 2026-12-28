//! The settings and the options screen: every change is kept in the save at once.

use super::{Answers, Screen, Session, Speed};
use crate::analytics::new_secret;
use crate::save::{AnalyticsConsent, Settings, TextSize};

impl Session {
    pub fn settings(&self) -> Settings {
        self.keeper.save.settings
    }

    fn change(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.settings();
        change(&mut self.keeper.save.settings);
        if self.settings() != before {
            self.keeper.write();
        }
    }

    pub fn toggle_mute(&mut self) {
        self.change(|s| s.muted = !s.muted);
    }

    /// Unmutes too: a volume picked is meant to be heard.
    pub fn set_volume(&mut self, volume: u8) {
        self.change(|s| {
            *s = s.with_volume(volume);
            s.muted = false;
        });
    }

    /// Unmutes too: a level picked is meant to be heard.
    pub fn set_music(&mut self, music: u8) {
        self.change(|s| {
            *s = s.with_music(music);
            s.muted = false;
        });
    }

    /// The pace of this fight and of the next ones.
    pub fn set_speed(&mut self, speed: Speed) {
        self.speed = speed;
        self.change(|s| s.speed = speed);
    }

    /// The HUD button: the next pace, kept for the next fights.
    pub fn next_speed(&mut self) {
        self.set_speed(self.speed.next());
    }

    /// When the fight stops to let you answer; the windows open now are kept as they are.
    pub fn set_answers(&mut self, answers: Answers) {
        self.change(|s| s.answers = answers);
    }

    /// The HUD button: the next setting.
    pub fn next_answers(&mut self) {
        self.set_answers(self.settings().answers.next());
    }

    /// The long-press hint is due: never shown yet.
    pub fn touch_hint_due(&self) -> bool {
        !self.settings().touch_hint
    }

    /// The long-press hint was shown: never again.
    pub fn saw_touch_hint(&mut self) {
        self.change(|s| s.touch_hint = true);
    }

    pub fn set_show_mirror(&mut self, show: bool) {
        self.change(|s| s.show_mirror = show);
    }

    pub fn set_colorblind(&mut self, on: bool) {
        self.change(|s| s.colorblind = on);
    }

    pub fn set_reduced_motion(&mut self, on: bool) {
        self.change(|s| s.reduced_motion = on);
    }

    pub fn set_text_size(&mut self, size: TextSize) {
        self.change(|s| s.text_size = size);
    }

    pub fn toggle_fullscreen(&mut self) {
        self.change(|s| s.fullscreen = !s.fullscreen);
    }

    /// Sets whether anonymous balance analytics are sent after a finished run.
    /// A player who accepts gets the secret their ID is made from; one who does not has no secret, and nothing
    /// kept waiting to be sent.
    pub fn set_analytics(&mut self, consent: AnalyticsConsent) {
        self.change(|s| s.analytics = consent);
        let save = &mut self.keeper.save;
        if consent == AnalyticsConsent::Accepted {
            if save.analytics_secret.is_none() {
                save.analytics_secret = new_secret();
                self.keeper.write();
            }
            return;
        }
        let waiting = !save.analytics_queue.is_empty();
        if waiting || save.analytics_secret.is_some() {
            save.analytics_queue.clear();
            save.analytics_secret = None;
            self.analytics_revision += u64::from(waiting);
            self.keeper.write();
        }
    }

    /// True until the player has answered the one-time analytics consent prompt.
    pub fn analytics_unasked(&self) -> bool {
        self.settings().analytics == AnalyticsConsent::Unasked
    }

    /// Opens the options over the screen in use (a fight or the map: the game waits meanwhile).
    pub fn open_options(&mut self) {
        if self.screen != Screen::Options {
            self.pages.open_options(self.screen);
            self.screen = Screen::Options;
        }
    }

    /// Back to where the options were opened from.
    pub fn close_options(&mut self) {
        if self.screen == Screen::Options {
            self.screen = self.pages.options_from();
        }
    }

    /// The options are open over a fight or the map: they pause it.
    pub fn paused(&self) -> bool {
        self.screen == Screen::Options && self.pages.options_from() != Screen::Menu
    }
}
