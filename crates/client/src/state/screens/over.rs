//! The clicks that open and close what is over a screen (deck, journal, relics, report, run menu),
//! and Abandon's question.

use super::super::Fight;
use super::{Act, when};
use crate::features::report::Export;
use crate::target::{Go, OverGo, Target};
use presenter::Screen;
use presenter::nav::{Overlay, Sheet};

impl Fight {
    /// Is there a finished fight to look at behind this screen? None after a saved run is resumed.
    pub fn board_at_hand(&self) -> bool {
        let result = matches!(
            self.session.screen,
            Screen::Reward | Screen::Upgrade | Screen::Gear | Screen::RunOver
        );
        let table = self.session.bout.table();
        result && table.is_some_and(|g| g.outcome().is_some())
    }

    pub(super) fn over_action(&self, go: OverGo) -> Option<Act> {
        let s = &self.session;
        let asked = self.session.nav.has(Sheet::Abandon);
        match go {
            OverGo::RunMenu => when(self.run_menu_at_hand(), |f| {
                f.session.nav.toggle(Overlay::RunMenu);
                f.picking.take_drag();
            }),
            OverGo::Deck => when(self.deck_at_hand(), |f| {
                f.session.nav.toggle_reading(Overlay::Deck);
                // A card dragged when D was pressed stays where it was.
                f.picking.take_drag();
            }),
            OverGo::Log => when(self.log_at_hand(), |f| f.toggle_log()),
            OverGo::LogPage(p) => when(self.log_over(), move |f| {
                f.session.nav.open(Overlay::Log(Some(p)))
            }),
            OverGo::Relics => when(self.relics_at_hand(), |f| f.toggle_relics()),
            OverGo::Traveler => when(self.traveler_at_hand(), |f| f.toggle_traveler()),
            OverGo::Look(c) => {
                let target = Target::Screen(Go::Over(OverGo::Look(c)));
                when(true, move |f| {
                    if f.picking.pinned() == Some(target) {
                        f.picking.pin(None);
                    } else {
                        f.picking.pin(Some(target));
                    }
                })
            }
            OverGo::Board => when(self.board_at_hand(), |f| {
                f.session.nav.toggle(Overlay::Board)
            }),
            OverGo::Report => when(self.report_at_hand(), |f| f.toggle_report()),
            OverGo::CopyReport => self.export_action(Export::Copy),
            OverGo::SaveReport => self.export_action(Export::Save),
            OverGo::SendReport => self.export_action(Export::Send),
            OverGo::Abandon => {
                let run = s.flow.run().is_some() && s.screen != Screen::RunOver;
                when(run && self.run_menu_at_hand(), |f| {
                    f.session.nav.open(Overlay::Abandon);
                })
            }
            OverGo::AbandonYes => when(asked, |f| {
                f.session.nav.close(Sheet::Abandon);
                f.session.abandon();
            }),
            OverGo::AbandonNo => when(asked, |f| {
                f.session.nav.close(Sheet::Abandon);
            }),
            OverGo::OptionsPick(p) => when(s.nav.has(Sheet::Options), move |f| {
                let open = f.options_pick();
                f.session.nav.close(Sheet::OptionsPick);
                if open != Some(p) {
                    f.session.nav.open(Overlay::OptionsPick(p));
                }
            }),
        }
    }

    fn export_action(&self, export: Export) -> Option<Act> {
        when(self.session.nav.has(Sheet::Report), move |f| {
            f.ask_export(export)
        })
    }
}
