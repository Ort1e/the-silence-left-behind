//! The run menu: what stays at hand during a whole run, behind one button. The fight waits while it is
//! open; picking a tool, Esc or a click beside it closes it.

use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use presenter::nav::Sheet;
use presenter::text::{Help, Hud, Menu, Options, Report, Route};
use presenter::{Destination, Screen};

impl Fight {
    /// Is there a run-menu button here?
    pub(crate) fn run_menu_at_hand(&self) -> bool {
        match self.session.screen {
            Screen::Fight => !self.broken(),
            Screen::Map
            | Screen::Traveler
            | Screen::Event
            | Screen::Chest
            | Screen::Rest
            | Screen::Shop => true,
            // The menu role is on every screen of a run.
            Screen::Reward
            | Screen::Upgrade
            | Screen::Gear
            | Screen::Inventory
            | Screen::RunOver => self.session.flow.run().is_some(),
            _ => false,
        }
    }

    /// The panel is open over the screen.
    pub fn run_menu_over(&self) -> bool {
        self.session.nav.has(Sheet::RunMenu) && self.run_menu_at_hand()
    }

    /// The panel's buttons: only what does something here.
    pub fn run_menu_items(&self) -> Vec<(Destination, String, Target)> {
        let s = &self.session;
        let relics = s.flow.run().map_or(0, |r| r.relics.len());
        let all = [
            (
                Destination::Resume,
                s.say(Options::Resume),
                Target::Screen(Go::Over(OverGo::RunMenu)),
            ),
            (
                Destination::Relics,
                s.say(Hud::RelicsCount { n: relics }),
                Target::Screen(Go::Over(OverGo::Relics)),
            ),
            (
                Destination::Powers,
                s.say(Route::Inventory),
                Target::Screen(Go::Run(RunGo::Inventory)),
            ),
            // The run bar shows it by its icon alone.
            (
                Destination::Help,
                s.say(Help::Open),
                Target::Screen(Go::Nav(NavGo::Guide)),
            ),
            (
                Destination::Options,
                s.say(Menu::Options),
                Target::Screen(Go::Nav(NavGo::Options)),
            ),
            (
                Destination::Report,
                s.say(Report::Open),
                Target::Screen(Go::Over(OverGo::Report)),
            ),
            (
                Destination::Home,
                s.say(Route::ToMenu),
                Target::Screen(Go::Nav(NavGo::Menu)),
            ),
            (
                Destination::Abandon,
                s.say(Route::Abandon),
                Target::Screen(Go::Over(OverGo::Abandon)),
            ),
        ];
        // Out of a fight the run bar already has the relics and the powers: not twice.
        let on_bar = |t: Target| {
            let Target::Screen(go) = t else {
                return false;
            };
            match go {
                Go::Over(OverGo::Relics) | Go::Run(RunGo::Inventory) => s.screen != Screen::Fight,
                _ => false,
            }
        };
        let items = all
            .into_iter()
            .filter(|&(_, _, t)| self.answers(t) && !on_bar(t))
            .filter(|&(_, _, t)| relics > 0 || t != Target::Screen(Go::Over(OverGo::Relics)));
        items.collect()
    }

    pub(crate) fn close_run_menu(&mut self) {
        if self.session.nav.close(Sheet::RunMenu) {
            self.touched();
        }
    }
}
