//! The cards of the run screens.

use crate::Session;
use crate::text::Stop;
use crate::view::{CardView, card_text, rarity};
use duel_core::{CardId, Rarity};

/// A card as its detail panel reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct CardAbout {
    pub name: String,
    /// Type line (and the card an upgrade replaces).
    pub line: String,
    pub text: String,
    pub rarity: Option<Rarity>,
}

impl CardAbout {
    pub fn of(s: &Session, id: CardId) -> CardAbout {
        let cards = &s.content.cards;
        let d = cards.get(id);
        let (mut line, text) = card_text(s.voice(), d);
        let base = d.upgrade_of.as_ref().and_then(|b| cards.find(b));
        if let Some(base) = base {
            let name = s.voice().card(base);
            line.push_str(&format!("\n{}", s.say(Stop::Replaces { name })));
        }
        CardAbout {
            name: s.voice().card(id),
            line,
            text,
            rarity: rarity(d),
        }
    }
}

/// A card outside a fight: printed stats.
pub fn card_view(s: &Session, id: CardId) -> CardView {
    CardView::of_def(s.content.cards.get(id), id)
}

/// A list of cards with how many each stands for.
pub fn deck_views(s: &Session, deck: &[(CardId, usize)]) -> Vec<CardView> {
    let view = |&(id, n): &(CardId, usize)| CardView {
        copies: n,
        ..card_view(s, id)
    };
    deck.iter().map(view).collect()
}

/// A card offered, with its text under it.
#[derive(Debug, Clone, PartialEq)]
pub struct OfferCard {
    pub id: CardId,
    pub view: CardView,
    pub about: CardAbout,
    pub flavor: Option<String>,
}

impl OfferCard {
    pub(super) fn of(s: &Session, offer: &[CardId]) -> Vec<OfferCard> {
        let card = |&id: &CardId| OfferCard {
            id,
            view: card_view(s, id),
            about: CardAbout::of(s, id),
            flavor: s.flavor(id),
        };
        offer.iter().map(card).collect()
    }
}

/// The run's deck, to pick the card to remove or swap.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckPick {
    /// What to do.
    pub hint: String,
    pub deck: Vec<CardView>,
    /// The cards that can be picked; the others are only read.
    pub can: Vec<CardId>,
}
