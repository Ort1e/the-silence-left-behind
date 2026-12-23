//! The patch notes, from the menu: once after an update (what changed since the save's version), or every release
//! from the version button.

use super::{Screen, Session};
use crate::changelog::{self, Page, Release};

/// Characters on a row of the notes, and rows on a page (a gap between two lines counts as one): a panel of 1400
/// by 720 pixels at 20 pixels.
const WIDTH: usize = 150;
const ROWS: usize = 36;
/// The same on a phone: a panel of 1150 by 390 pixels.
const SMALL: (usize, usize) = (118, 18);

/// The patch notes screen: what it lists.
#[derive(Debug, Clone, Default)]
pub struct Notes {
    /// The game's version.
    pub current: String,
    /// Shown once after an update: closing records `current` as seen.
    pub news: bool,
    /// Newest first.
    pub releases: Vec<&'static Release>,
    pub page: usize,
    /// A small screen (a phone): shorter pages. The front end says so.
    pub small: bool,
}

impl Notes {
    pub fn pages(&self) -> Vec<Page<'static>> {
        let (width, rows) = if self.small { SMALL } else { (WIDTH, ROWS) };
        changelog::pages(&self.releases, width, rows)
    }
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
