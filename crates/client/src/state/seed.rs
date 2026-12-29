//! Buttons for what only a keyboard does: the digits of the seed, for a controller.

use super::Fight;
use presenter::Screen;

/// A u64 has 20 digits at most.
const SEED_DIGITS: usize = 20;

impl Fight {
    /// Is the seed typed with buttons? Once a controller has been used.
    pub fn digit_pad(&self) -> bool {
        self.controller
    }

    /// One more digit of the seed (the keys and the on-screen digits).
    pub(super) fn type_seed(&mut self, digit: u8) {
        let seed = &mut self.session.setup.seed;
        if seed.len() < SEED_DIGITS {
            seed.push_str(&digit.to_string());
        }
    }

    pub(super) fn erase_seed(&mut self) {
        let _ = self.session.setup.seed.pop();
    }

    /// Can a digit, or the erase button, do something?
    pub(super) fn seed_open(&self) -> bool {
        self.session.screen == Screen::Setup || self.setting_run()
    }
}
