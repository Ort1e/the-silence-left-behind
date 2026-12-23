//! What the state puts on screen besides the board: shelf, picker, drawers, buttons. The question bar is in `question.rs`.

use super::Fight;
use crate::layout::Layout;
use crate::target::{Pile, Target};
use presenter::nav::Sheet;
use presenter::text::Ask;
use presenter::{CardId, Item, Verb};

pub use presenter::view::ShelfCard;

/// A line of text to choose (the next power).
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub title: String,
    pub text: String,
    pub target: Target,
}

impl Fight {
    /// Everything to highlight.
    pub fn next_picks(&self) -> Vec<Item> {
        self.asked(|a| a.next_picks())
    }

    /// `item` is in the list, itself or as a card to choose (`Asking::among`).
    pub(super) fn among(&self, item: Item, list: &[Item]) -> bool {
        self.asked(|a| a.among(item, list))
    }

    /// Can this be clicked to go on?
    pub fn glows(&self, t: Target) -> bool {
        let next = self.next_picks();
        t.item(self.session.bout.table())
            .is_some_and(|i| self.among(i, &next))
    }

    /// It glows because it can attack: a monster to pick first, with an attack among its actions.
    pub fn can_attack(&self, t: Target) -> bool {
        let at_rest = self
            .picking
            .selection()
            .is_none_or(|s| s.source().is_none());
        let Some(item) = t.item(self.session.bout.table()) else {
            return false;
        };
        at_rest
            && self.glows(t)
            && self
                .intents()
                .iter()
                .any(|i| i.source == item && i.verb == Verb::Attack)
    }

    /// Does a click on this do something now?
    pub fn answers(&self, t: Target) -> bool {
        match t {
            Target::Screen(go) => self.can(go),
            Target::Mute => !self.nav.has(Sheet::Abandon),
            Target::Cancel => !self.frozen() && self.can_cancel(),
            // The screen hides it.
            _ if self.frozen() => false,
            // Watched, the board is only read.
            _ if self.session.mirror.watching() => matches!(t, Target::Pile(_)),
            Target::Next | Target::Skip => self.session.bout.busy() || self.playback.playing(),
            Target::Look(_)
            | Target::Played(..)
            | Target::Row(..)
            | Target::Life(_)
            | Target::Relic(_)
            | Target::Relics => false,
            t if t.item(self.session.bout.table()).is_some() => self.glows(t),
            _ => !matches!(t, Target::Hand(_) | Target::Field(..)),
        }
    }

    /// The tribute order of the monster at `t` (`Picking::tribute_order`).
    pub fn tribute_order(&self, t: Target) -> Option<(usize, usize)> {
        let item = t.item(self.session.bout.table())?;
        self.picking.tribute_order(item)
    }

    /// Held, or already picked.
    pub fn selected(&self, t: Target) -> bool {
        if self.picking.held() == Some(t) {
            return true;
        }
        let picks = self.picking.selection().map_or(&[][..], |s| s.picks());
        t.item(self.session.bout.table())
            .is_some_and(|i| self.among(i, picks))
    }

    /// Cards of the piles that can be played or chosen, beside the hand.
    pub fn shelf(&self) -> Vec<ShelfCard> {
        self.asked(|a| a.shelf())
    }

    /// Cards that are nowhere on screen (deck picks).
    pub fn picker(&self) -> Vec<ShelfCard> {
        self.asked(|a| a.picker())
    }

    /// The powers to choose from, with their text.
    pub fn choices(&self) -> Vec<Choice> {
        let choices = self.asked(|a| a.choices()).into_iter();
        let choice = |c: presenter::view::ChoiceView| Choice {
            title: c.title,
            text: c.text,
            target: Target::Card(c.item),
        };
        choices.map(choice).collect()
    }

    /// The cards of an open drawer, and how many copies each stands for.
    pub fn drawer_cards(&self, p: Pile) -> Vec<(CardId, usize)> {
        let mut out: Vec<(CardId, usize)> = Vec::new();
        for c in self.pile(p) {
            match out.last_mut() {
                Some((same, n)) if p == Pile::Deck && *same == c => *n += 1,
                _ => out.push((c, 1)),
            }
        }
        out
    }

    /// The cards of a pile, the last one sent first. The deck is sorted: its order is hidden.
    pub fn pile(&self, p: Pile) -> Vec<CardId> {
        self.session.bout.table().map_or(vec![], |g| g.pile(p))
    }

    /// A card of an open drawer, as something to click. The deck is only read.
    pub fn drawer_target(p: Pile, c: CardId) -> Target {
        Target::Card(match p {
            Pile::Deck => return Target::Look(c),
            Pile::Graveyard => Item::Graveyard(c),
            Pile::Banished => Item::Banished(c),
            Pile::Extra => Item::Extra(c),
            Pile::EnemyGraveyard | Pile::EnemyBanished => Item::Card(c),
        })
    }

    /// Buttons next to the held card: its verbs when there are several.
    pub fn verb_buttons(&self) -> Vec<(String, Target)> {
        let Some(s) = self.picking.selection() else {
            return vec![];
        };
        let verbs = s.verbs();
        if verbs.is_empty()
            || (verbs.len() < 2 && !self.picking.asking())
            || self.picking.dragging().is_some()
        {
            return vec![];
        }
        verbs
            .into_iter()
            .map(|v| (self.session.say(Ask::verb(v)), Target::Verb(v)))
            .collect()
    }

    /// What is shown over the held card: its verbs, and on the wide screen a Cancel (the phone's button grid has its
    /// own).
    pub fn held_buttons(&self) -> Vec<(String, Target)> {
        let mut out = self.verb_buttons();
        let held = self.picking.held().is_some() && self.picking.dragging().is_none();
        if held && self.layout == Layout::Wide {
            out.push((self.session.say(Ask::Cancel), Target::Cancel));
        }
        out
    }
}
