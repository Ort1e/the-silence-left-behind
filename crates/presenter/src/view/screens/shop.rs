//! The Reminder: its shelves with their prices, the card removal, or the deck to pick the card removed.

use super::cards::{DeckPick, OfferCard, deck_views};
use super::scene::SceneView;
use crate::Session;
use crate::scene::moments;
use crate::text::Stop;
use crate::view::relic_text;
use duel_core::run::{Refusal, Run, RunState, ShopStock};

/// One slot of the shelves (`Session::pick_shelf`).
pub struct ShopItem {
    pub price: String,
    /// Said if it can't be bought now.
    pub refusal: Option<String>,
}

pub enum ShopView {
    Shelves {
        scene: SceneView,
        title: String,
        /// What to do, or what is picked.
        line: String,
        cards: Vec<OfferCard>,
        /// The relic on sale: its name and text.
        relic: Option<(String, String)>,
        /// The cards' prices, then the relic's.
        items: Vec<ShopItem>,
        remove: String,
        leave: String,
        /// The main action.
        buy: String,
    },
    /// The deck, to pick the card to remove.
    Removal { title: String, pick: DeckPick },
}

impl ShopView {
    pub fn of(s: &Session) -> Option<ShopView> {
        let run = s.flow.run()?;
        let RunState::Shop(stock) = &run.state else {
            return None;
        };
        let title = s.say(Stop::Reminder);
        Some(match s.flow.removing() {
            true => ShopView::Removal {
                pick: DeckPick {
                    hint: s.say(Stop::PickRemove),
                    deck: deck_views(s, &s.run_deck()),
                    can: run.removable(&s.content).into_iter().collect(),
                },
                title,
            },
            false => shelves(s, run, stock, title),
        })
    }
}

fn shelves(s: &Session, run: &Run, stock: &ShopStock, title: String) -> ShopView {
    let ids: Vec<_> = stock.cards.iter().map(|c| c.card).collect();
    let cards = OfferCard::of(s, &ids);
    let relic = stock.relic.as_ref().and_then(|(id, _)| {
        let r = s.content.relic(&run.archetype, id)?;
        Some((s.voice().relic(r), relic_text(s.voice(), r)))
    });
    let prices = stock.cards.iter().map(|c| c.price);
    let prices = prices.chain(stock.relic.iter().map(|r| r.1));
    let prices: Vec<u32> = prices.collect();
    let item = |(slot, &n): (usize, &u32)| ShopItem {
        price: s.say(Stop::Price { n }),
        refusal: s.shelf_refusal(slot).map(|why| {
            s.say(match why {
                Refusal::Shards => Stop::NotEnoughShards,
                Refusal::VestigesFull => Stop::VestigesFull,
            })
        }),
    };
    let items: Vec<ShopItem> = prices.iter().enumerate().map(item).collect();
    let picked = s.flow.picked().first().and_then(|&slot| {
        let name = match cards.get(slot) {
            Some(card) => card.about.name.clone(),
            None => relic.as_ref()?.0.clone(),
        };
        Some((slot, name, *prices.get(slot)?))
    });
    let (line, buy) = match picked {
        Some((slot, name, price)) => {
            let line = items.get(slot).and_then(|i| i.refusal.clone());
            let relic_line = || match &relic {
                Some((name, text)) if slot == cards.len() => Some(s.say(Stop::RelicLine {
                    name: name.clone(),
                    text: text.clone(),
                })),
                _ => None,
            };
            let line = line.or_else(relic_line);
            let line = line.unwrap_or_else(|| s.say(Stop::ShopHint));
            (line, s.say(Stop::Buy { name, price }))
        }
        None => (s.say(Stop::ShopHint), String::new()),
    };
    ShopView::Shelves {
        scene: SceneView::of(s, moments::SHOP),
        title,
        line,
        cards,
        relic,
        items,
        remove: s.say(Stop::RemoveForShards {
            price: run.removal_price(&s.content),
        }),
        leave: s.say(Stop::Leave),
        buy,
    }
}
