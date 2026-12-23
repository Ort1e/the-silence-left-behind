//! The credits screen: one page, from the menu; Back returns to it.

use super::{Screen, Session};

impl Session {
    pub fn open_credits(&mut self) {
        self.screen = Screen::Credits;
    }
}
