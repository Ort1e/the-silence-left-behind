//! The run's deck, open over the map, a stop of the run or a run fight (key D or the button): only
//! read, and the fight waits under it. The reward screen shows it in place of its offer instead.

use super::Fight;
use crate::target::{Go, Key, OverGo};
use presenter::Screen;
use presenter::nav::Sheet;

impl Fight {
    /// Can the run's deck be opened (or closed) here?
    pub(super) fn deck_at_hand(&self) -> bool {
        let s = &self.session;
        s.flow.run().is_some()
            && match s.screen {
                Screen::Map
                | Screen::Inventory
                | Screen::Traveler
                | Screen::Event
                | Screen::Chest
                | Screen::Rest
                | Screen::Shop
                | Screen::Reward => true,
                Screen::Fight => !self.broken(),
                _ => false,
            }
    }

    /// The run's deck covers the whole screen.
    pub fn deck_over(&self) -> bool {
        let open = self.session.nav.has(Sheet::Deck);
        open && self.session.screen != Screen::Reward && self.deck_at_hand()
    }

    /// Nothing of the fight answers: a screen, the deck, the journal, the help or the run menu are over it.
    pub fn frozen(&self) -> bool {
        let over =
            self.deck_over() || self.log_over() || self.relics_over() || self.run_menu_over();
        let over = over || self.traveler_over();
        let over =
            over || self.session.nav.has(Sheet::Report) || self.session.nav.has(Sheet::Abandon);
        self.screen().is_some() || over
    }

    /// The keys while the deck is over the screen: D or Esc closes it, the sound can be cut.
    pub(super) fn deck_key(&mut self, k: Key) {
        match k {
            Key::Deck | Key::Cancel => self.go(Go::Over(OverGo::Deck)),
            Key::Mute => self.toggle_mute(),
            _ => {}
        }
    }
}
