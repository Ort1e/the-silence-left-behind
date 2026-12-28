//! The run menu: what stays at hand during a whole run, behind one button. The fight waits while it is
//! open; picking a tool, Esc or a click beside it closes it.

use crate::layout::Layout;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use presenter::Screen;
use presenter::nav::Sheet;
use presenter::text::{Hud, Options, Report, Route, Stop};

impl Fight {
    /// Is there a run-menu button here?
    pub(crate) fn run_menu_at_hand(&self) -> bool {
        match self.session.screen {
            Screen::Fight => !self.broken(),
            Screen::Map | Screen::Event | Screen::Chest | Screen::Rest | Screen::Shop => true,
            // The menu role is on every screen of a run.
            Screen::Reward | Screen::Upgrade | Screen::Inventory | Screen::RunOver => {
                self.session.flow.run().is_some()
            }
            _ => false,
        }
    }

    /// The panel is open over the screen.
    pub fn run_menu_over(&self) -> bool {
        self.nav.has(Sheet::RunMenu) && self.run_menu_at_hand()
    }

    /// The panel's buttons: only what does something here.
    pub fn run_menu_items(&self) -> Vec<(String, Target)> {
        let s = &self.session;
        let relics = s.flow.run().map_or(0, |r| r.relics.len());
        let all = [
            (
                s.say(Options::Resume),
                Target::Screen(Go::Over(OverGo::RunMenu)),
            ),
            (s.say(Hud::Log), Target::Screen(Go::Over(OverGo::Log))),
            (
                s.say(Stop::OpenDeck),
                Target::Screen(Go::Over(OverGo::Deck)),
            ),
            (
                s.say(Hud::RelicsCount { n: relics }),
                Target::Screen(Go::Over(OverGo::Relics)),
            ),
            (
                s.say(Route::Inventory),
                Target::Screen(Go::Run(RunGo::Inventory)),
            ),
            (
                s.say(Options::Open),
                Target::Screen(Go::Nav(NavGo::Options)),
            ),
            (s.say(Options::Help), Target::Screen(Go::Nav(NavGo::Guide))),
            (
                s.say(Report::Open),
                Target::Screen(Go::Over(OverGo::Report)),
            ),
            (s.say(Route::ToMenu), Target::Screen(Go::Nav(NavGo::Menu))),
            (
                s.say(Route::Abandon),
                Target::Screen(Go::Over(OverGo::Abandon)),
            ),
        ];
        // On the wide screen the run bar already has Deck, Log and Help, and out of a fight the relics
        // and the powers: not twice.
        let on_bar = |t: Target| {
            let Target::Screen(go) = t else {
                return false;
            };
            self.layout == Layout::Wide
                && match go {
                    Go::Over(OverGo::Deck | OverGo::Log) | Go::Nav(NavGo::Guide) => true,
                    Go::Over(OverGo::Relics) | Go::Run(RunGo::Inventory) => {
                        s.screen != Screen::Fight
                    }
                    _ => false,
                }
        };
        let items = all
            .into_iter()
            .filter(|&(_, t)| self.answers(t) && !on_bar(t))
            .filter(|&(_, t)| relics > 0 || t != Target::Screen(Go::Over(OverGo::Relics)));
        items.map(|(s, t)| (self.keyless(s), t)).collect()
    }

    pub(crate) fn close_run_menu(&mut self) {
        if self.nav.close(Sheet::RunMenu) {
            self.touched();
        }
    }
}
