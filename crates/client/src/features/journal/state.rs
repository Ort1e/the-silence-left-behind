//! The run's journal (key L or the Log button), over every screen: read by pages, and a fight waits
//! under it. A single fight shows its own log the same way. On a wide window the keyboard types into the
//! console under it (`presenter::session::console`), on any screen: Esc or the button closes it.

use crate::state::Fight;
use crate::target::{Go, Key, OverGo};
use presenter::Screen;
use presenter::nav::{Overlay, Sheet};
use presenter::session::ConsoleEffect;
use presenter::session::journal::{self, Row};

/// The rows of a page, and of a phone's (the wide page leaves room for the console).
pub const LOG_ROWS: usize = 20;
const PHONE_ROWS: usize = 17;

impl Fight {
    /// Can the journal be opened (or closed) here? Everywhere: the console runs from any screen.
    pub(crate) fn log_at_hand(&self) -> bool {
        let s = &self.session;
        match s.screen {
            Screen::Fight => !self.broken(),
            _ => true,
        }
    }

    /// The journal covers the whole screen.
    pub fn log_over(&self) -> bool {
        self.nav.has(Sheet::Log) && self.log_at_hand()
    }

    /// What the journal shows: in a fight, only the lines the board has shown.
    pub fn log_rows(&self) -> Vec<Row> {
        self.session.journal_rows(self.playback.stage().log)
    }

    /// The rows a page has room for.
    pub fn page_rows(&self) -> usize {
        self.layout.pick(LOG_ROWS, PHONE_ROWS)
    }

    /// The page shown (0 = the oldest), and how many there are: the newest one first.
    pub fn log_page(&self) -> (usize, usize) {
        let pages = journal::pages(self.log_rows().len(), self.page_rows());
        let page = self.nav.log_page().map_or(pages - 1, |p| p.min(pages - 1));
        (page, pages)
    }

    /// Opens or closes it, on its newest page; the deck closes.
    pub(crate) fn toggle_log(&mut self) {
        self.nav.toggle_reading(Overlay::Log(None));
        self.picking.take_drag();
    }

    /// Is the keyboard the console's? Only where there is a keyboard to type with: a wide window.
    pub fn typing(&self) -> bool {
        self.log_over() && !self.layout.compact()
    }

    /// Text typed while `typing`.
    pub fn type_text(&mut self, text: &str) {
        if self.typing() {
            text.chars().for_each(|c| self.session.console_type(c));
            self.touched();
        }
    }

    /// Runs the line typed, and follows what the command did to the screens.
    fn console_enter(&mut self) {
        self.touched();
        match self.session.console_submit(self.over()) {
            ConsoleEffect::Nothing => {}
            // The run moved on: the journal stays open on its newest page, with the answer.
            ConsoleEffect::Won => {
                self.opened();
                self.nav.open(Overlay::Log(None));
                self.playback.cut();
            }
            ConsoleEffect::Left => {
                self.opened();
                self.playback.cut();
                // The run is left for the single fight's setup: the journal closes.
                self.nav.close(Sheet::Log);
            }
        }
    }

    /// The keys while the journal is over the screen: Esc closes it (L too, where nothing is typed), the
    /// arrows turn the pages, Enter runs the console's line.
    pub(crate) fn log_key(&mut self, k: Key) {
        let (page, pages) = self.log_page();
        let typing = self.typing();
        match k {
            Key::Log | Key::Cancel => self.go(Go::Over(OverGo::Log)),
            Key::Enter if typing => self.console_enter(),
            Key::Erase if typing => {
                self.session.console_erase();
                self.touched();
            }
            Key::Older if page > 0 => self.go(Go::Over(OverGo::LogPage(page - 1))),
            Key::Newer if page + 1 < pages => self.go(Go::Over(OverGo::LogPage(page + 1))),
            Key::Mute => self.toggle_mute(),
            _ => {}
        }
    }
}
