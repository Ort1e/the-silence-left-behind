//! Where the button leads, and the page read over another screen.

use crate::state::Fight;
use crate::target::{Go, Key, OverGo};
use presenter::Screen;
use presenter::nav::{Overlay, Sheet};

impl Fight {
    /// Does the button do something here? On the run's screens, as the run menu.
    pub(crate) fn traveler_at_hand(&self) -> bool {
        self.session.flow.run().is_some() && self.run_menu_at_hand()
    }

    /// The page, only read, covers the screen.
    pub fn traveler_over(&self) -> bool {
        self.session.nav.has(Sheet::Traveler) && self.traveler_at_hand()
    }

    /// The button and its key: opens the page or leaves it. Read over a screen, its branches close first.
    pub(crate) fn toggle_traveler(&mut self) {
        match self.session.screen {
            _ if self.traveler_over() => {
                if self.session.pages.tree().is_some() {
                    self.session.close_tree();
                } else {
                    self.session.nav.close(Sheet::Traveler);
                }
            }
            // A run watched is only read.
            Screen::Map if !self.session.mirror.watching() => {
                self.session.nav.close_reading();
                self.session.open_traveler();
            }
            Screen::Traveler => self.session.leave_traveler(),
            _ => {
                self.session.close_tree();
                self.session.nav.toggle_reading(Overlay::Traveler);
                self.picking.take_drag();
            }
        }
    }

    /// The keys while it is read: T or Esc goes back, the sound can be cut.
    pub(crate) fn traveler_key(&mut self, k: Key) {
        match k {
            Key::Traveler | Key::Cancel => self.go(Go::Over(OverGo::Traveler)),
            Key::Mute => self.toggle_mute(),
            _ => {}
        }
    }
}
