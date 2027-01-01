//! What covers the board, among what is open (`presenter::nav`) and the session's screen.

use super::Fight;
use presenter::Screen;
use presenter::nav::Overlay;

/// The one thing covering the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Covering {
    /// Nothing drawn: the finished fight\'s board is looked at.
    Board,
    Report,
    Log,
    Relics,
    Traveler,
    Deck,
    Options,
    Help,
    Guide,
    Screen(Screen),
}

impl Fight {
    /// The highest of the stack that shows here, else the screen itself. `None`: the fight shows
    /// (or, when it is `broken`, only its error). The run menu, a pile and Abandon's question are
    /// drawn over it, not in its place.
    pub fn cover(&self) -> Option<Covering> {
        let open = self.session.nav.top_down().find_map(|o| match o {
            Overlay::Report(_) => Some(Covering::Report),
            Overlay::Log(_) => self.log_over().then_some(Covering::Log),
            Overlay::Relics => self.relics_over().then_some(Covering::Relics),
            Overlay::Traveler => self.traveler_over().then_some(Covering::Traveler),
            Overlay::Deck => self.deck_over().then_some(Covering::Deck),
            Overlay::Board => Some(Covering::Board),
            Overlay::Options => Some(Covering::Options),
            Overlay::Help => Some(Covering::Help),
            Overlay::Guide => Some(Covering::Guide),
            Overlay::Abandon
            | Overlay::RunMenu
            | Overlay::OptionsPick(_)
            | Overlay::Drawer(_)
            | Overlay::BackToMenu => None,
        });
        open.or_else(|| self.screen().map(Covering::Screen))
    }

    /// The options setting whose choice list is open, if any (drawn over the options screen).
    pub fn options_pick(&self) -> Option<presenter::intent::OptionPick> {
        self.session.nav.top_down().find_map(|o| match o {
            Overlay::OptionsPick(p) => Some(*p),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::test_content;
    use presenter::nav::{ReportPanel, Sheet};

    #[test]
    fn report_over_journal_over_relics_over_deck_over_screen() {
        let mut f = Fight::open(test_content().clone(), true).instant();
        assert_eq!(f.cover(), Some(Covering::Screen(Screen::Menu)));
        f.session.setup.seed = "7".to_owned();
        f.session.start_run();
        assert_eq!(f.cover(), Some(Covering::Screen(Screen::Map)));
        f.session.nav.open(Overlay::Deck);
        assert_eq!(f.cover(), Some(Covering::Deck));
        f.session.nav.open(Overlay::Relics);
        assert_eq!(f.cover(), Some(Covering::Relics));
        f.session.nav.open(Overlay::Log(None));
        assert_eq!(f.cover(), Some(Covering::Log));
        f.session.nav.open(Overlay::Report(ReportPanel::default()));
        assert_eq!(f.cover(), Some(Covering::Report));
        f.session.nav.close(Sheet::Report);
        f.session.nav.close(Sheet::Log);
        assert_eq!(f.cover(), Some(Covering::Relics));
    }
}
