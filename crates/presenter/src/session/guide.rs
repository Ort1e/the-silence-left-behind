//! The help screen ("the guide" in the code, apart from the controls' `Screen::Help`): the sections of
//! `data/help.ron`, one at a time, each one page that scrolls (the wheel or a finger).

use super::{Screen, Session};
use duel_core::content::HelpSection;

/// What the help screen shows.
#[derive(Debug, Clone)]
pub struct Guide {
    pub section: usize,
    /// The screen it was opened from, and goes back to.
    pub(super) from: Screen,
}

impl Default for Guide {
    fn default() -> Guide {
        Guide {
            section: 0,
            from: Screen::Menu,
        }
    }
}

impl Session {
    pub fn open_guide(&mut self) {
        self.pages.open_guide(self.screen);
        self.screen = Screen::Guide;
    }

    /// Opens the help on the section with this id (the first one if there is none).
    pub fn open_guide_at(&mut self, id: &str) {
        self.open_guide();
        let at = self.content.help.sections.iter().position(|s| s.id == id);
        self.pages.show_guide_section(at.unwrap_or(0));
    }

    pub fn close_guide(&mut self) {
        self.screen = self.pages.guide_from();
    }

    /// The section shown, in the player's language.
    pub fn guide_shown(&self) -> Option<HelpSection> {
        let mut sections = self.content.help_sections(self.lang());
        let at = self.pages.guide().section;
        (at < sections.len()).then(|| sections.swap_remove(at))
    }

    /// Can the line `i` of the section shown be shown on the fight screen?
    pub fn can_show_line(&self, i: usize) -> bool {
        let line = self.guide_shown().and_then(|s| s.lines.into_iter().nth(i));
        line.is_some_and(|l| self.can_show(&l.rule))
    }

    /// "Show me" on the line `i` of the section shown.
    pub fn show_guide_line(&mut self, i: usize) {
        let line = self.guide_shown().and_then(|s| s.lines.into_iter().nth(i));
        if let Some(l) = line {
            self.show_me(&l.rule, l.text, l.result);
        }
    }
}
