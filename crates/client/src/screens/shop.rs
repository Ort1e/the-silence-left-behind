//! The Reminder: a shelf of cards and a relic with their prices; a card removal shows the deck.

use super::gear::{Tile, tile};
use super::{cards, frame, scene};
use crate::input::scroll::Memory;
use crate::layout;
use crate::layout::{action_bar, sizes};
use crate::look::button::button;
use crate::look::card;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::terms;
use crate::look::theme::{self, centered, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::CardVerb;
use presenter::view::{OfferCard, PieceView, ShopItem, ShopView, StopView};
use presenter::{CardId, Icon, Rarity};

/// The most room a slot takes across.
const SLOT: f32 = 310.0;
const CARD: Vec2 = Vec2::new(200.0, 270.0);
const TAG: f32 = 34.0;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    match ShopView::of(&f.session) {
        Some(ShopView::Removal { title, pick }) => {
            let on = cards::Shown { f, icons };
            let card = StopView::Pick(pick);
            cards::draw_stop(c, on, &title, (&card, CardVerb::Remove), at);
        }
        Some(view) => shelves(c, f, icons, view),
        None => {}
    }
}

/// Where a shelf stands, what a click on it does, and where its words go.
type Shelf = (Rect, Go, Option<Rect>);

/// What stands on the shelves, each with its price tag.
struct Stock {
    cards: Vec<OfferCard>,
    relic: Option<(String, String)>,
    gear: Option<PieceView>,
    items: Vec<ShopItem>,
}

/// The shelves, or the bag's pieces to sell.
fn shelves(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, view: ShopView) {
    let ShopView::Shelves {
        scene: picture,
        title,
        line,
        cards,
        relic,
        gear,
        items,
        spares,
        selling,
        bag,
        remove,
        leave,
        buy,
    } = view
    else {
        return;
    };
    let stock = Stock {
        cards,
        relic,
        gear,
        items,
    };
    scene::behind(c, &picture);
    frame::bar_strip(c);
    frame::heading(c, &title, &line);
    if selling {
        spare_row(c, f, icons, stock.items.len(), &spares);
    } else {
        sale_row(c, f, icons, &stock);
    }
    stop_buttons(c, (!selling).then_some(remove.as_str()), bag.as_deref());
    frame::run_bar(c, f, icons);
    let main = f
        .can(Go::Run(RunGo::Buy))
        .then_some((buy, Target::Screen(Go::Run(RunGo::Buy))));
    let back = (leave, Target::Screen(Go::Run(RunGo::LeaveShop)));
    frame::action_bar_as(c, icons, back, main);
}

/// The cards, the relic and the piece of gear in a row, with their words where there is room.
fn sale_row(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, stock: &Stock) {
    let slots = slots(stock.items.len());
    // The piece of gear has the last shelf.
    let gear_slot = stock
        .gear
        .as_ref()
        .map(|_| stock.items.len().saturating_sub(1));
    for (i, (&r, item)) in slots.iter().zip(&stock.items).enumerate() {
        let go = Go::Run(RunGo::Shelf(i));
        let words = Some(words_area(r, &slots));
        match stock.cards.get(i) {
            Some(offered) => card_shelf(c, f, icons, offered, (r, go, words)),
            None if Some(i) == gear_slot => {
                if let Some(piece) = &stock.gear {
                    gear_shelf(c, f, icons, piece, (r, go, words));
                }
            }
            None => {
                if let Some(relic) = &stock.relic {
                    relic_shelf(c, f, icons, relic, (r, go, words));
                }
            }
        }
        tag(c, r, item);
    }
}

/// The card on a slot of the Reminder; `None` for the relic.
pub(super) fn card_on(s: &presenter::Session, slot: usize) -> Option<CardId> {
    match ShopView::of(s)? {
        ShopView::Shelves { cards, .. } => cards.get(slot).map(|c| c.id),
        ShopView::Removal { .. } => None,
    }
}

/// A slot of the Reminder, for the detail box: its card, relic or piece, and the price.
pub(super) fn about(f: &Fight, slot: usize) -> Option<[String; 3]> {
    if let Some(card) = card_on(&f.session, slot) {
        return Some(cards::about(f, card));
    }
    let ShopView::Shelves {
        cards,
        relic,
        gear,
        items,
        spares,
        ..
    } = ShopView::of(&f.session)?
    else {
        return None;
    };
    if let Some((piece, price)) = slot.checked_sub(items.len()).and_then(|k| spares.get(k)) {
        return Some([piece.name.clone(), price.clone(), piece.stats.clone()]);
    }
    let price = items.get(slot)?.price.clone();
    match relic.filter(|_| slot == cards.len()) {
        Some((name, words)) => Some([name, price, words]),
        None => gear.map(|p| {
            let words: Vec<String> = [Some(p.stats), p.worn, p.set]
                .into_iter()
                .flatten()
                .collect();
            [p.name, price, words.join(". ")]
        }),
    }
}

/// Where the `n` things on sale stand, in a row.
fn slots(n: usize) -> Vec<Rect> {
    let count = n.max(1) as f32;
    let (size, step, left, top) = {
        let screen = layout::TABLE.screen.x;
        let step = SLOT.min((screen - 40.0) / count);
        (CARD, step, (screen - step * count) / 2.0, 220.0)
    };
    (0..n)
        .map(|i| {
            let x = left + step * (i as f32 + 0.5) - size.x / 2.0;
            let min = Vec2::new(x.round(), top);
            Rect::from_corners(min, min + size)
        })
        .collect()
}

/// The words under a slot, as wide as the room between two of them.
fn words_area(r: Rect, all: &[Rect]) -> Rect {
    let x = r.center().x;
    let step = match all {
        [a, b, ..] => b.center().x - a.center().x,
        _ => SLOT,
    };
    let half = step / 2.0 - 8.0;
    let top = r.max.y + TAG + sizes::SPACE_M;
    Rect::new(x - half, top, x + half, 900.0)
}

/// The price under a slot, red when it can't be bought.
fn tag(c: &mut ChildSpawnerCommands, r: Rect, item: &ShopItem) {
    let color = match item.refusal {
        Some(_) => theme::error(),
        None => theme::selected(),
    };
    let area = Rect::new(r.min.x, r.max.y + 4.0, r.max.x, r.max.y + TAG);
    let node = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..place(area)
    };
    c.spawn((node, Shrink, Pickable::IGNORE)).with_child(text(
        item.price.clone(),
        theme::BODY,
        color,
    ));
}

/// The relic on sale, the size of a card.
fn relic_tile(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (name, icon, rarity): (&str, Icon, Option<Rarity>),
    (r, go): (Rect, Go),
) {
    let chosen = f.chosen(go);
    let edge = if chosen {
        theme::selected()
    } else {
        theme::PANEL_EDGE
    };
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(sizes::SPACE_S),
        padding: UiRect::all(px(sizes::SPACE_S)),
        border: px(3.0).all(),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..place(r)
    };
    c.spawn((
        node,
        Shrink,
        BackgroundColor(theme::CARD),
        BorderColor::all(edge),
        hit_box::Edge(edge),
        crate::input::Clickable(Target::Screen(go)),
    ))
    .with_children(|c| {
        // A piece of gear wears its rarity's color and pips; a relic has no rarity.
        let tint = rarity.map_or(theme::GLOW, |r| theme::rarity_color(Some(r)));
        c.spawn(icons.node(icon, r.width() * 0.4, tint));
        c.spawn(centered(name.to_owned(), theme::BODY, theme::TEXT));
        if let Some(rarity) = rarity {
            card::pip_row(c, rarity);
        }
        if chosen {
            cards::picked_badge(c, icons, r.size());
        }
    });
}

/// A card on sale, and its words.
fn card_shelf(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    offered: &OfferCard,
    (r, go, words): Shelf,
) {
    cards::face(c, f, icons, &offered.view, (r, go));
    let Some(words) = words else { return };
    c.spawn(super::column(words)).with_children(|c| {
        let about = &offered.about;
        let color = theme::rarity_color(about.rarity);
        c.spawn(centered(about.name.clone(), theme::BODY, color));
        c.spawn(centered(about.line.clone(), theme::NOTE, theme::MUTED));
        let size = (theme::BODY_S, theme::TEXT);
        terms::rules(c, f.session.voice(), &about.text, false, size);
    });
}

/// The relic on sale, and what it does.
fn relic_shelf(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (name, effect): &(String, String),
    (r, go, words): Shelf,
) {
    relic_tile(c, f, icons, (name, Icon::Gems, None), (r, go));
    let Some(words) = words else { return };
    c.spawn(super::column(words)).with_children(|c| {
        c.spawn(centered(name.clone(), theme::BODY, theme::TEXT));
        c.spawn(text(effect.clone(), theme::BODY_S, theme::TEXT));
    });
}

/// The piece of gear on sale, and where there is room its words under it.
fn gear_shelf(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    piece: &PieceView,
    (r, go, words): Shelf,
) {
    let what = (piece.name.as_str(), piece.icon, Some(piece.rarity));
    relic_tile(c, f, icons, what, (r, go));
    let Some(words) = words else { return };
    c.spawn(super::column(words)).with_children(|c| {
        c.spawn(centered(piece.name.clone(), theme::BODY, theme::TEXT));
        card::rarity_word(c, &piece.rarity_name, piece.rarity);
        c.spawn(centered(piece.slot.clone(), theme::NOTE, theme::MUTED));
        c.spawn(centered(piece.stats.clone(), theme::BODY_S, theme::GLOW));
        if let Some(worn) = &piece.worn {
            c.spawn(centered(worn.clone(), theme::BODY_S, theme::MUTED));
        }
        if let Some(set) = &piece.set {
            c.spawn(centered(set.clone(), theme::BODY_S, theme::MUTED));
        }
    });
}

/// The pieces of the bag, each with what it fetches; `first` is the first of their slots.
fn spare_row(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    first: usize,
    spares: &[(PieceView, String)],
) {
    frame::column(c).with_children(|c| {
        let row = Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            align_self: AlignSelf::Stretch,
            column_gap: px(20.0),
            row_gap: px(8.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            for (k, (piece, price)) in spares.iter().enumerate() {
                let go = Go::Run(RunGo::Shelf(first + k));
                let t = Tile {
                    label: Some(price),
                    icon: piece.icon,
                    piece: Some(piece),
                    empty: "",
                    chosen: f.chosen(go),
                    go: Some(go),
                    width: 300.0,
                    set: false,
                    picture: true,
                };
                tile(c, icons, t);
            }
        });
    });
}

/// "Remove a card" and "Sell gear", in the middle of the ActionBar.
fn stop_buttons(c: &mut ChildSpawnerCommands, remove: Option<&str>, bag: Option<&str>) {
    let area = action_bar::middle();
    let width = area.width().min(if bag.is_some() { 700.0 } else { 460.0 });
    let x = area.center().x;
    let r = Rect::new(x - width / 2.0, area.min.y, x + width / 2.0, area.max.y);
    let node = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(sizes::SPACE_M),
        ..place(r)
    };
    c.spawn((node, Pickable::IGNORE)).with_children(|c| {
        for (words, go) in [(remove, RunGo::RemoveForShards), (bag, RunGo::SellGear)] {
            if let Some(words) = words {
                button(c, words, Target::Screen(Go::Run(go)), theme::BODY);
            }
        }
    });
}
