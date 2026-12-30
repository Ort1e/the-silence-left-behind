//! The run menu's plumbing and Abandon's question. The menu is the run menu (`run_menu.rs`); an overlay
//! opened from it returns to it on Back; Abandon asks first, with a `ConfirmDialog` (Cancel focused, Esc
//! cancels).

use super::Fight;
use crate::layout::confirm_dialog::Answer;
use crate::look::confirm_dialog::ConfirmDialog;
use crate::target::{Go, Key, NavGo, OverGo};
use presenter::Screen;
use presenter::nav::{Overlay, Sheet};

impl Fight {
    /// Something is open over the screen that Back closes.
    pub fn any_overlay(&self) -> bool {
        let screen = matches!(
            self.session.screen,
            Screen::Options | Screen::Guide | Screen::Help
        );
        let open = [
            Sheet::Deck,
            Sheet::Log,
            Sheet::Relics,
            Sheet::Traveler,
            Sheet::Report,
            Sheet::Abandon,
        ];
        open.iter().any(|&l| self.nav.has(l)) || screen
    }

    /// After a click: an overlay opened from the open menu returns to it once it is closed.
    pub(super) fn menu_return(&mut self, go: Go, menu_was_open: bool) {
        let opens = matches!(
            go,
            Go::Over(OverGo::Deck)
                | Go::Over(OverGo::Log)
                | Go::Over(OverGo::Relics)
                | Go::Over(OverGo::Traveler)
                | Go::Over(OverGo::Report)
                | Go::Nav(NavGo::Options)
                | Go::Nav(NavGo::Guide)
                | Go::Over(OverGo::Abandon)
        );
        if menu_was_open && opens && self.any_overlay() {
            self.nav.open(Overlay::BackToMenu);
        } else if !self.any_overlay()
            && self.nav.close(Sheet::BackToMenu)
            && self.run_menu_at_hand()
        {
            self.nav.open(Overlay::RunMenu);
        }
    }

    /// The menu role (Start, M): closes what is open over the screen, then the menu opens, or closes.
    pub(super) fn menu_role(&mut self) {
        if self.run_menu_over() {
            return self.go(Go::Over(OverGo::RunMenu));
        }
        self.nav.close_reading();
        self.nav.close(Sheet::Report);
        self.nav.close(Sheet::BackToMenu);
        self.menu_key();
        self.touched();
    }

    /// Abandon's question, while it is open.
    pub fn confirm_dialog(&self) -> Option<ConfirmDialog> {
        let asked = self.nav.has(Sheet::Abandon);
        asked.then(|| ConfirmDialog::new(true))
    }

    /// The keys while Abandon asks: Esc cancels, Enter takes the focused button (Cancel at first).
    pub(super) fn confirm_key(&mut self, d: ConfirmDialog, k: Key) {
        let answer = match k {
            Key::Cancel => d.escape(),
            Key::Enter => d.enter(),
            _ => return,
        };
        self.go(match answer {
            Answer::Cancel => Go::Over(OverGo::AbandonNo),
            Answer::Action => Go::Over(OverGo::AbandonYes),
        });
    }
}
