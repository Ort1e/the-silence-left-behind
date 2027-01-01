//! The run's relics (the RunBar's chip), over every screen of a run: only read, the screen waits under it.

use crate::state::Fight;
use crate::target::{Go, Key, OverGo};
use presenter::nav::{Overlay, Sheet};

impl Fight {
    /// Can the relics be opened (or closed) here? Where the journal can.
    pub(crate) fn relics_at_hand(&self) -> bool {
        self.log_at_hand()
    }

    /// The relics cover the whole screen.
    pub fn relics_over(&self) -> bool {
        self.session.nav.has(Sheet::Relics) && self.relics_at_hand()
    }

    /// Opens or closes them; the deck and the journal close.
    pub(crate) fn toggle_relics(&mut self) {
        self.session.nav.toggle_reading(Overlay::Relics);
        self.picking.take_drag();
    }

    /// The keys while the relics are over the screen: Esc closes them, the sound can be cut.
    pub(crate) fn relics_key(&mut self, k: Key) {
        match k {
            Key::Cancel => self.go(Go::Over(OverGo::Relics)),
            Key::Mute => self.toggle_mute(),
            _ => {}
        }
    }
}
