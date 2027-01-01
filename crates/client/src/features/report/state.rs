//! The report over any screen of the game: it only *asks* for the copy or the file (like quitting); the
//! client's export system (`export`) does it and says how it went. So tests need neither clipboard nor disk.

use crate::state::Fight;
use crate::target::{Go, Key, OverGo};
use presenter::Screen;
pub use presenter::nav::{Export, Exported, ReportPanel};
use presenter::nav::{Overlay, Sheet};
use presenter::text::Report;

impl Fight {
    /// Is there a button to open the report here?
    pub(crate) fn report_at_hand(&self) -> bool {
        let screen = self.session.screen == Screen::Menu || self.session.nav.has(Sheet::Options);
        self.session.nav.has(Sheet::Report) || screen || self.broken() || self.run_menu_at_hand()
    }

    pub(crate) fn toggle_report(&mut self) {
        self.session
            .nav
            .toggle(Overlay::Report(ReportPanel::default()));
        self.picking.take_drag();
    }

    /// Asks for the report to be sent, copied or saved.
    pub(crate) fn ask_export(&mut self, export: Export) {
        if let Some(p) = self.session.nav.report_mut() {
            p.asked = Some(export);
            p.done = None;
        }
    }

    /// The export asked for, once.
    pub fn take_export(&mut self) -> Option<Export> {
        self.session.nav.report_mut()?.asked.take()
    }

    /// The export system says how it went.
    pub fn exported(&mut self, done: Exported) {
        if let Some(p) = self.session.nav.report_mut() {
            p.done = Some(done);
            self.touched();
        }
    }

    /// What became of the last export, and whether it failed.
    pub fn export_line(&self) -> Option<(String, bool)> {
        let done = self.session.nav.report()?.done.clone()?;
        let failed = matches!(
            done,
            Exported::Insecure
                | Exported::CopyFailed(_)
                | Exported::SaveFailed(_)
                | Exported::SendFailed(_)
        );
        let line = match done {
            Exported::Sending => Report::Sending,
            Exported::Sent => Report::Sent,
            Exported::SendFailed(e) => Report::SendFailed { e },
            Exported::Copied => Report::Copied,
            Exported::CopiedKeepOpen => Report::CopiedKeepOpen,
            Exported::CopiedWeb => Report::CopiedWeb,
            Exported::Insecure => Report::Insecure,
            Exported::CopyFailed(e) => Report::CopyFailed { e },
            Exported::Saved(path) => Report::Saved { path },
            Exported::Downloaded(name) => Report::Downloaded { name },
            Exported::SaveFailed(e) => Report::SaveFailed { e },
        };
        Some((self.session.say(line), failed))
    }

    /// What the keyboard typed while the report is open, into the player's words.
    pub fn type_report(&mut self, words: &str) {
        if let Some(p) = self.session.nav.report_mut() {
            p.type_in(words);
            self.touched();
        }
    }

    /// The keys while the report is open: Esc closes it; the others write or erase the player's words.
    pub(crate) fn report_key(&mut self, k: Key) {
        match k {
            Key::Cancel => self.go(Go::Over(OverGo::Report)),
            Key::Erase => {
                if let Some(p) = self.session.nav.report_mut() {
                    p.erase();
                    self.touched();
                }
            }
            Key::Enter => self.type_report("\n"),
            _ => {}
        }
    }
}
