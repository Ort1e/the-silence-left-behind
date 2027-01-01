//! The help ("the guide" in the code, apart from the controls' help): a book laid over the screen, with a double
//! page per section of `data/help.ron`.

use super::{BookLocation, Session};
use crate::nav::{Overlay, Sheet};
use duel_core::content::HelpSection;

impl Session {
    /// Takes the help from the start menu's shelf: closed, like its other books.
    pub fn take_guide(&mut self) {
        self.pages.show_guide(BookLocation::Cover);
        self.lay_guide();
    }

    /// Opens the help over the screen in use, where it was last read: a question is waiting, so never on the cover.
    pub fn open_guide(&mut self) {
        if self.pages.guide_location() == BookLocation::Cover {
            self.pages.show_guide(BookLocation::Contents);
        }
        self.lay_guide();
    }

    fn lay_guide(&mut self) {
        self.nav.close(Sheet::Options);
        self.nav.close(Sheet::Help);
        self.nav.open(Overlay::Guide);
    }

    /// Opens the help on the section with this id (the first one if there is none).
    pub fn open_guide_at(&mut self, id: &str) {
        let at = self.content.help.sections.iter().position(|s| s.id == id);
        self.pages.show_guide(BookLocation::Page(at.unwrap_or(0)));
        self.lay_guide();
    }

    pub fn close_guide(&mut self) {
        self.nav.close(Sheet::Guide);
    }

    /// The section the help is open on, in the player's language.
    pub fn guide_shown(&self) -> Option<HelpSection> {
        let mut sections = self.content.help_sections(self.lang());
        let BookLocation::Page(at) = self.pages.guide_location() else {
            return None;
        };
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
