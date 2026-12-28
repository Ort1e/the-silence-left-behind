//! The patch notes, from the menu: once after an update (what changed since the save's version), or every release
//! from the version button.

use super::{Screen, Session};
use crate::changelog::{self, Release};

/// The patch notes screen: what it lists.
#[derive(Debug, Clone, Default)]
pub struct Notes {
    /// The game's version.
    pub current: String,
    /// Shown once after an update: closing records `current` as seen.
    pub news: bool,
    /// Newest first.
    pub releases: Vec<&'static Release>,
}

impl Session {
    /// On the menu, once after an update of the game (version `current`): what changed since.
    pub fn open_news(&mut self, current: &str) {
        if self.screen != Screen::Menu {
            return;
        }
        let releases = self.keeper.news(current);
        if !releases.is_empty() {
            self.open_notes_of(current, true, releases);
        }
    }

    /// Every release, from the menu.
    pub fn open_notes(&mut self, current: &str) {
        let all = changelog::releases().iter().collect();
        self.open_notes_of(current, false, all);
    }

    fn open_notes_of(&mut self, current: &str, news: bool, releases: Vec<&'static Release>) {
        self.pages.open_notes(current, news, releases);
        self.screen = Screen::Notes;
    }

    /// Back to the menu; the news were seen.
    pub fn close_notes(&mut self) {
        if let Some(current) = self.pages.take_news() {
            self.keeper.saw(current);
            self.keeper.write();
        }
        self.screen = Screen::Menu;
    }
}
