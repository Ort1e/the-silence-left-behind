//! What a phone changes: the layout, and buttons for what only a keyboard does (cancel in a fight, the
//! digits of the seed).

use super::Fight;
use crate::layout::Layout;
use presenter::Screen;

/// A u64 has 20 digits at most.
const SEED_DIGITS: usize = 20;

impl Fight {
    /// The layout for the window as it is now. The single fight's setup (dev builds) has only the wide one.
    pub fn set_layout(&mut self, layout: Layout) {
        let layout = match self.session.screen {
            Screen::Setup => Layout::Wide,
            _ => layout,
        };
        if self.layout != layout {
            self.layout = layout;
            crate::look::theme::set_phone(layout.compact());
            self.playback.set_layout(layout);
            // The notes and the help are cut for the screen: from the first page again.
            self.session.pages.set_small(layout.compact());
            self.touched();
        }
    }

    /// A button's words: a phone has no keyboard, so the key in brackets at their end is dropped.
    pub fn keyless(&self, label: String) -> String {
        match label.rfind(" (") {
            Some(i) if self.layout.compact() && label.ends_with(')') => label[..i].to_owned(),
            _ => label,
        }
    }

    /// Is the seed typed with buttons? On a phone, and wherever a finger or a controller has been used.
    pub fn digit_pad(&self) -> bool {
        self.layout.compact() || self.fingers || self.controller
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
