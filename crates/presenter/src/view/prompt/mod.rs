//! What the game waits for: what can be answered or chosen, as a front end's selection stands. The
//! question's words are in `words.rs`, the cards shown for it in `shelf.rs`.

mod shelf;
mod words;

pub use shelf::{ChoiceView, ShelfCard};
pub use words::{Press, PromptView, Tone};

use crate::intent::{Pile, Selection};
use crate::{Item, Session};
use duel_core::game::Zone;
use duel_core::{CardId, Game, PlayerAction, Prompt as Asked, Who};

/// The session, and what the front end holds: enough to tell what is asked.
pub struct Asking<'a> {
    pub session: &'a Session,
    pub selection: Option<&'a Selection>,
    /// A card is held.
    pub holding: bool,
    /// The player is asked what to do with the held card.
    pub asking: bool,
    /// Events are still being shown: nothing is asked yet.
    pub playing: bool,
    /// The card shown where an item stands, when the item doesn't name it.
    pub shown_card: &'a dyn Fn(Item) -> Option<CardId>,
}

impl Asking<'_> {
    fn game(&self) -> Option<&Game> {
        self.session.bout.game()
    }

    /// Everything to highlight.
    pub fn next_picks(&self) -> Vec<Item> {
        if self.playing {
            return vec![];
        }
        let picks = self.selection.map_or(vec![], Selection::next_picks);
        self.session.tutorial_narrows(picks)
    }

    /// A response window waits, and no card is taken for it yet.
    pub fn responding(&self) -> bool {
        !self.playing && !self.holding && self.window_asks()
    }

    /// The window stays open while an effect of the answer asks something: that goes first.
    fn window_asks(&self) -> bool {
        let asked = self.game().filter(|_| !self.session.mirror.watching());
        asked.is_some_and(|g| g.window().is_some() && g.prompt().is_none() && !g.choosing_power())
    }

    /// The held card waits for a target or a material.
    fn aiming(&self) -> bool {
        self.holding && !self.asking && !self.next_picks().is_empty()
    }

    /// Something must be chosen among the cards that glow.
    pub fn choosing(&self) -> bool {
        let Some(g) = self.game().filter(|g| g.outcome().is_none()) else {
            return false;
        };
        let asked = matches!(
            g.prompt(),
            Some(
                Asked::Pick { .. }
                    | Asked::DiscardCost { .. }
                    | Asked::Cost { .. }
                    | Asked::Recycle { .. }
                    | Asked::SummonPosition { .. }
            )
        );
        let mine = !self.playing && !self.session.mirror.watching();
        mine && (self.aiming() || asked || self.discarding())
    }

    /// The hand is over its limit.
    fn discarding(&self) -> bool {
        self.game().is_some_and(|g| {
            g.legal_actions()
                .iter()
                .any(|a| matches!(a, PlayerAction::Discard { .. }))
        })
    }

    /// The cards that can answer the window, one per card and place.
    pub fn answers_now(&self) -> Vec<Item> {
        if !self.responding() {
            return vec![];
        }
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for i in self.next_picks() {
            if matches!(i, Item::Button(_)) {
                continue;
            }
            let label = self.answer_label(i);
            if !seen.contains(&label) {
                seen.push(label);
                out.push(i);
            }
        }
        out
    }

    /// Is a card to answer with, or to choose, in this pile?
    pub fn pile_glows(&self, p: Pile) -> bool {
        if !self.responding() && !self.choosing() {
            return false;
        }
        let Some(g) = self.game().filter(|g| !shelf::from_deck(g)) else {
            return false;
        };
        let pile = crate::view::Table::from(g).pile(p);
        let here = |c: CardId| pile.contains(&c);
        self.next_picks().into_iter().any(|i| match i {
            Item::Graveyard(_) => p == Pile::Graveyard,
            Item::Banished(_) => p == Pile::Banished,
            Item::Extra(_) => p == Pile::Extra,
            Item::Card(c) => p != Pile::Deck && shelf::on_shelf(g, i) && here(c),
            _ => false,
        })
    }

    /// `item` is in the list, itself or as a card to choose: one of a visible pile, never of the
    /// hand, and while an effect searches the deck only the picker's.
    pub fn among(&self, item: Item, list: &[Item]) -> bool {
        let deck = self.game().is_some_and(shelf::from_deck);
        let pile = matches!(
            item,
            Item::Graveyard(_) | Item::Banished(_) | Item::Extra(_)
        );
        list.contains(&item)
            || (pile && !deck && item.card().is_some_and(|c| list.contains(&Item::Card(c))))
    }

    /// The card that stands for an item, for its name and its preview.
    pub fn card_of(&self, item: Item) -> Option<CardId> {
        item.card().or_else(|| (self.shown_card)(item))
    }

    /// Where the field zone of an item is, if it stands on the board.
    pub fn place(item: Item) -> Option<(Who, Zone)> {
        Some(match item {
            Item::Monster(w, z) => (w, Zone::Monster(z)),
            Item::SpellTrap(w, z) => (w, Zone::SpellTrap(z)),
            Item::Field(w) => (w, Zone::Field),
            _ => return None,
        })
    }
}
