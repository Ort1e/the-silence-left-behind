//! The cards and powers shown to be chosen, beside the board.

use super::Asking;
use crate::Item;
use crate::view::CardView;
use duel_core::describe::actions_text;
use duel_core::{Game, Prompt as Asked, Who};

/// A card of a pile shown next to the hand (or in the picker).
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfCard {
    pub item: Item,
    pub view: CardView,
    /// The held card, a chosen material or target.
    pub selected: bool,
}

/// A power to choose, with its text.
pub struct ChoiceView {
    pub item: Item,
    pub title: String,
    pub text: String,
}

impl Asking<'_> {
    fn picked(&self) -> Vec<Item> {
        self.selection.map_or(vec![], |s| {
            s.source()
                .into_iter()
                .chain(s.picks().iter().copied())
                .collect()
        })
    }

    /// Cards of the piles that can be played or chosen, beside the hand.
    pub fn shelf(&self) -> Vec<ShelfCard> {
        self.cards(on_shelf)
    }

    /// Cards that are nowhere on screen (deck picks).
    pub fn picker(&self) -> Vec<ShelfCard> {
        self.cards(|g, i| matches!(i, Item::Card(_)) && !on_shelf(g, i))
    }

    fn cards(&self, keep: impl Fn(&Game, Item) -> bool) -> Vec<ShelfCard> {
        let Some(g) = self.game() else { return vec![] };
        let picked = self.picked();
        let mut out: Vec<ShelfCard> = Vec::new();
        for item in picked.iter().copied().chain(self.next_picks()) {
            if keep(g, item)
                && out.iter().all(|s| s.item != item)
                && let Some(c) = item.card()
            {
                out.push(ShelfCard {
                    item,
                    view: CardView::of(g, c),
                    selected: picked.contains(&item),
                });
            }
        }
        out
    }

    /// The powers to choose from, with their text.
    pub fn choices(&self) -> Vec<ChoiceView> {
        let Some(g) = self.game() else { return vec![] };
        let voice = self.session.voice();
        self.next_picks()
            .into_iter()
            .filter_map(|i| match i {
                Item::PowerSlot(s) => g.powers().get(s).map(|p| ChoiceView {
                    item: i,
                    title: voice.power(p),
                    text: actions_text(voice.language(), &p.actions),
                }),
                _ => None,
            })
            .collect()
    }
}

/// An effect takes a card from the deck: the cards to choose are there.
pub(super) fn from_deck(g: &Game) -> bool {
    matches!(g.prompt(), Some(Asked::Pick { .. }))
}

/// A card of a visible pile.
pub(super) fn on_shelf(g: &Game, i: Item) -> bool {
    match i {
        Item::Graveyard(_) | Item::Extra(_) | Item::Banished(_) => true,
        Item::Card(c) => {
            !from_deck(g)
                && [Who::Player, Who::Enemy].iter().any(|&w| {
                    let s = g.side(w);
                    [&s.graveyard, &s.banished, &s.vestiges]
                        .iter()
                        .any(|pile| pile.contains(&c))
                })
        }
        _ => false,
    }
}
