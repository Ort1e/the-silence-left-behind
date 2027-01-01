//! What the game waits for, in words and marks: `presenter::view::Asking` says it, from what is held here.

use super::Fight;
use crate::target::{Go, NavGo, OverGo, Pile, RunGo, Target};
use presenter::view::{Asking, Press, PromptView};
use presenter::{CardId, Item, Zone};

pub use presenter::view::Tone;

/// The bar between the two sides.
pub type Prompt = PromptView<Target>;

fn target(p: Press) -> Target {
    match p {
        Press::Respond(i) => Target::Respond(i),
        Press::Answer(b) => Target::Answer(b),
        Press::Monster(z) => Target::Field(presenter::Who::Player, Zone::Monster(z)),
        Press::Banished(c) => Target::Card(Item::Banished(c)),
        Press::Confirm => Target::Confirm,
        Press::Continue => Target::Screen(Go::Run(RunGo::Continue)),
        Press::Menu => Target::Screen(Go::Nav(NavGo::Menu)),
        Press::NewFight => Target::NewFight,
        Press::Replay => Target::Replay,
        Press::Read => Target::TutorialRead,
        Press::Result => Target::Screen(Go::Over(OverGo::Board)),
        Press::Help(id) => Target::Screen(Go::Nav(NavGo::GuideAt(id))),
    }
}

impl Fight {
    /// Asks the presenter a question, with what is held here.
    pub(super) fn asked<T>(&self, ask: impl FnOnce(&Asking) -> T) -> T {
        let shown = |i| self.playback.stage().card(Self::place_of(i)?)?.view.card;
        ask(&Asking {
            session: &self.session,
            selection: self.picking.selection(),
            holding: self.picking.held().is_some(),
            asking: self.picking.asking(),
            playing: self.playback.playing(),
            shown_card: &shown,
        })
    }

    /// A response window waits, and no card is taken for it yet.
    pub fn responding(&self) -> bool {
        self.asked(|a| a.responding())
    }

    /// Something must be chosen among the cards that glow.
    pub fn choosing(&self) -> bool {
        self.asked(|a| a.choosing())
    }

    /// The cards that can answer the window, one per card and place.
    pub fn answers_now(&self) -> Vec<Item> {
        self.asked(|a| a.answers_now())
    }

    /// Is a card to answer with, or to choose, in this pile?
    pub fn pile_glows(&self, p: Pile) -> bool {
        self.asked(|a| a.pile_glows(p))
    }

    /// Where an item is on the board or the shelf.
    fn place_of(item: Item) -> Option<Target> {
        if let Some((who, zone)) = Asking::place(item) {
            return Some(Target::Field(who, zone));
        }
        Some(match item {
            Item::Graveyard(_) | Item::Banished(_) | Item::Extra(_) => Target::Card(item),
            Item::Power => Target::Power,
            _ => return None,
        })
    }

    /// The card that stands for an item, for its name and its preview.
    pub(super) fn card_of(&self, item: Item) -> Option<CardId> {
        self.asked(|a| a.card_of(item))
    }

    /// An answer button: takes the card and plays it, or waits for its target. It says what it
    /// does, so it isn't asked again.
    pub(super) fn answer_with(&mut self, item: Item) {
        let Some(t) = Self::place_of(item).filter(|_| self.responding()) else {
            return;
        };
        self.cancel_selection();
        if self.pick(t, item) {
            self.finish();
        }
    }

    pub fn prompt(&self) -> Prompt {
        let ended = self.end_dismissed || self.session.nav.has(presenter::nav::Sheet::Board);
        let p = self.asked(|a| a.prompt(|| self.telling(), ended));
        p.map(target)
    }

    /// What comes after the fight.
    pub fn end_buttons(&self) -> Vec<(String, Target)> {
        let buttons = self.asked(|a| a.end_buttons());
        buttons.into_iter().map(|(l, p)| (l, target(p))).collect()
    }
}
