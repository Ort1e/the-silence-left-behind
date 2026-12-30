//! The Reminder: its shelves with their prices, the card removal, or the deck to pick the card removed.

use super::cards::{DeckPick, OfferCard, deck_views};
use super::gear::PieceView;
use super::scene::SceneView;
use crate::Session;
use crate::scene::moments;
use crate::session::Shelved;
use crate::text::{Gear, Stop};
use crate::view::relic_text;
use duel_core::run::{Refusal, Run, RunState, ShopStock};

/// One slot of the shelves (`Session::pick_shelf`).
pub struct ShopItem {
    pub price: String,
    /// Said if it can't be bought now.
    pub refusal: Option<String>,
}

#[expect(clippy::large_enum_variant, reason = "one per frame, on the stack")]
pub enum ShopView {
    Shelves {
        scene: SceneView,
        title: String,
        /// What to do, or what is picked.
        line: String,
        cards: Vec<OfferCard>,
        /// The relic on sale: its name and text.
        relic: Option<(String, String)>,
        /// The piece of gear on sale.
        gear: Option<PieceView>,
        /// The cards' prices, then the relic's and the piece's.
        items: Vec<ShopItem>,
        /// The pieces of the bag to sell, with what each fetches: the slots after `items`.
        spares: Vec<(PieceView, String)>,
        /// The bag is shown in place of the shelves.
        selling: bool,
        /// The button that shows the bag or the shelves; none with nothing to sell.
        bag: Option<String>,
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
    let prices = prices.chain(stock.gear.iter().map(|g| g.1));
    let gear = stock
        .gear
        .as_ref()
        .and_then(|(id, _)| PieceView::offered(s, id));
    let spares: Vec<(PieceView, String)> = run
        .gear
        .bag
        .iter()
        .filter_map(|id| {
            let price = run.sell_price(&s.content, id);
            Some((PieceView::find(s, id)?, s.say(Gear::SellTag { price })))
        })
        .collect();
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
    let shown = Shown {
        cards: &cards,
        relic: relic.as_ref(),
        gear: gear.as_ref(),
        items: &items,
    };
    let (line, buy) = shown.picked(s, run);
    ShopView::Shelves {
        scene: SceneView::of(s, moments::SHOP),
        title,
        line,
        cards,
        relic,
        gear,
        items,
        spares,
        selling: s.flow.selling(),
        bag: (s.can_open_bag()).then(|| {
            s.say(match s.flow.selling() {
                true => Gear::Shelves,
                false => Gear::SellGear,
            })
        }),
        remove: s.say(Stop::RemoveForShards {
            price: run.removal_price(&s.content),
        }),
        leave: s.say(Stop::Leave),
        buy,
    }
}

/// A piece's name with what it gives.
fn piece_line(s: &Session, piece: &PieceView) -> String {
    let about = s.say(Gear::About {
        slot: piece.slot.clone(),
        stats: piece.stats.clone(),
    });
    let words: Vec<String> = [Some(about), piece.set.clone()]
        .into_iter()
        .flatten()
        .collect();
    s.say(Gear::Line {
        name: piece.name.clone(),
        text: words.join(" "),
    })
}

/// What the shelves show, to say what is picked.
struct Shown<'a> {
    cards: &'a [OfferCard],
    relic: Option<&'a (String, String)>,
    gear: Option<&'a PieceView>,
    items: &'a [ShopItem],
}

impl Shown<'_> {
    /// The line over the shelves, and the main button's words.
    fn picked(&self, s: &Session, run: &Run) -> (String, String) {
        let picked = s.flow.picked().first().and_then(|&slot| {
            let price = s.shelf_price(slot);
            Some(match s.shelved(slot)? {
                Shelved::Card(i) => {
                    let name = self.cards.get(i)?.about.name.clone();
                    let price = price?;
                    (None, s.say(Stop::Buy { name, price }))
                }
                Shelved::Relic => {
                    let (name, text) = self.relic.cloned()?;
                    let line = s.say(Stop::RelicLine {
                        name: name.clone(),
                        text,
                    });
                    let price = price?;
                    (Some(line), s.say(Stop::Buy { name, price }))
                }
                Shelved::Gear => {
                    let piece = self.gear?;
                    let name = piece.name.clone();
                    let price = price?;
                    (Some(piece_line(s, piece)), s.say(Stop::Buy { name, price }))
                }
                Shelved::Spare(id) => {
                    let piece = PieceView::find(s, &id)?;
                    let price = run.sell_price(&s.content, &id);
                    let line = piece_line(s, &piece);
                    let name = piece.name;
                    (Some(line), s.say(Gear::Sell { name, price }))
                }
            })
        });
        let (line, buy) = match picked {
            Some((line, buy)) => {
                let slot = s.flow.picked().first().copied().unwrap_or_default();
                let refusal = self.items.get(slot).and_then(|i| i.refusal.clone());
                let line = refusal.or(line).unwrap_or_else(|| s.say(Stop::ShopHint));
                (line, buy)
            }
            None => (s.say(Stop::ShopHint), String::new()),
        };
        (line, buy)
    }
}
