//! Where the focus starts: when what is on screen changes, the thing the player most likely wants.

use super::first;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use bevy::math::Rect;
use presenter::Screen;
use presenter::nav::Sheet;

/// What is on screen, as far as the focus cares: when it changes, the focus finds a new start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    screen: Screen,
    /// The report, the help, the journal, the deck, the run menu, Abandon's question.
    over: [bool; 7],
    /// A pile is open, the end panel is shown, cards wait to be picked.
    open: [bool; 3],
    /// A question: the held card's verbs, an answer to the enemy, a target to choose, an effect's.
    asks: [bool; 4],
    /// The enemy's turn is being stepped through: Next is at hand.
    enemy: bool,
}

impl Context {
    /// Nothing is over the screen: where the focus was is worth coming back to.
    pub fn bare(&self) -> bool {
        !self.over.contains(&true) && !self.open[0]
    }
}

/// Buttons that are around everything: the focus doesn't start on them.
const AROUND: [Target; 12] = [
    Target::Mute,
    Target::Speed,
    Target::Answers,
    Target::Screen(Go::Over(OverGo::RunMenu)),
    Target::Screen(Go::Over(OverGo::Report)),
    Target::Screen(Go::Over(OverGo::Log)),
    Target::Screen(Go::Over(OverGo::Relics)),
    Target::Screen(Go::Over(OverGo::Traveler)),
    Target::Screen(Go::Over(OverGo::Deck)),
    Target::Screen(Go::Nav(NavGo::Back)),
    Target::Screen(Go::Run(RunGo::Inventory)),
    Target::Screen(Go::Nav(NavGo::Guide)),
];

impl Fight {
    pub fn focus_context(&self) -> Context {
        let fight = self.screen().is_none();
        Context {
            screen: self.session.screen,
            over: [
                self.session.nav.has(Sheet::Report),
                self.session.nav.has(Sheet::Help),
                self.log_over(),
                self.deck_over(),
                self.traveler_over(),
                self.run_menu_over(),
                self.session.nav.has(Sheet::Abandon),
            ],
            open: [
                self.session.nav.has(Sheet::Drawer),
                fight && self.over() && !self.playback.playing() && !self.end_dismissed,
                fight && !self.picker().is_empty(),
            ],
            asks: [
                fight && !self.verb_buttons().is_empty(),
                fight && !self.answers_now().is_empty(),
                fight && self.choosing(),
                fight && self.session.bout.table().is_some_and(|g| g.prompting()),
            ],
            enemy: fight && self.session.bout.busy(),
        }
    }

    /// The box to start on, among what can be focused.
    pub fn focus_start(&self, spots: &[(Target, Rect)]) -> Option<usize> {
        let among = |wanted: &dyn Fn(Target) -> bool| {
            let found = spots.iter().enumerate().filter(|(_, s)| wanted(s.0));
            first(found.map(|(i, s)| (i, s.1)))
        };
        let fight = !self.frozen();
        let verb = || among(&|t| matches!(t, Target::Verb(_)));
        // An answer to the enemy, or the buttons of an effect's question.
        let answer = || {
            let asks = fight && self.session.bout.table().is_some_and(|g| g.prompting());
            let asks = asks || self.responding();
            let bar = if asks { self.prompt().buttons } else { vec![] };
            among(&|t| t != Target::Cancel && bar.iter().any(|b| b.1 == t))
        };
        // A card to choose: in the picker, a pile, the hand or on the field.
        let chosen = || among(&|t| fight && self.choosing() && self.glows(t) && !self.selected(t));
        let drawer = || {
            let open = self.session.nav.has(Sheet::Drawer);
            among(&|t| open && matches!(t, Target::Card(_) | Target::Look(_)))
        };
        let next = || among(&|t| fight && t == Target::Next && self.answers(t));
        let playable = || among(&|t| fight && matches!(t, Target::Hand(_)) && self.answers(t));
        let hand = || among(&|t| fight && matches!(t, Target::Hand(_)));
        let button = || among(&|t| self.answers(t) && !AROUND.contains(&t));
        // Abandon's question: Cancel is focused first.
        let ask = || {
            among(&|t| {
                self.session.nav.has(Sheet::Abandon)
                    && t == Target::Screen(Go::Over(OverGo::AbandonNo))
            })
        };
        ask()
            .or_else(verb)
            .or_else(chosen)
            .or_else(answer)
            .or_else(drawer)
            .or_else(next)
            .or_else(playable)
            .or_else(hand)
            .or_else(button)
            .or_else(|| among(&|t| self.answers(t)))
            .or_else(|| among(&|_| true))
    }

    /// The menu role: the run menu where there is one, else the options (and back).
    pub fn menu_key(&mut self) {
        let go = if self.can(Go::Over(OverGo::RunMenu)) {
            Go::Over(OverGo::RunMenu)
        } else if self.session.nav.has(Sheet::Options) {
            Go::Nav(NavGo::Back)
        } else {
            Go::Nav(NavGo::Options)
        };
        self.click(Target::Screen(go));
    }

    /// A controller is in use: the seed gets its buttons.
    pub fn pad_used(&mut self) {
        if !self.controller {
            self.controller = true;
            self.touched();
        }
    }
}
