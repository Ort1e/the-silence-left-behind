//! The Reminder: a shelf of cards and a relic with their prices; a card removal shows the deck.

use super::{cards, detail_box, fit_detail, frame, scene};
use crate::input::scroll::Memory;
use crate::layout::cards::{PHONE_GRID, detail};
use crate::layout::{Layout, action_bar, sizes};
use crate::look::button::button;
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
use presenter::Icon;
use presenter::text::CardVerb;
use presenter::view::{ShopItem, ShopView, StopView};

/// The most room a slot takes across.
const SLOT: f32 = 310.0;
const CARD: Vec2 = Vec2::new(200.0, 270.0);
const TAG: f32 = 34.0;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = ShopView::of(&f.session) else {
        return;
    };
    let (picture, title, line, cards_on, relic, items, remove, leave, buy) = match view {
        ShopView::Removal { title, pick } => {
            let on = cards::Shown { f, icons };
            let card = StopView::Pick(pick);
            cards::draw_stop(c, on, &title, (&card, CardVerb::Remove), at);
            return;
        }
        ShopView::Shelves {
            scene,
            title,
            line,
            cards,
            relic,
            items,
            remove,
            leave,
            buy,
        } => (scene, title, line, cards, relic, items, remove, leave, buy),
    };
    scene::behind(c, f, &picture);
    frame::bar_strip(c, f);
    frame::heading(c, f, &title, &line);
    let layout = f.layout;
    let slots = slots(layout, items.len());
    for (i, (&r, item)) in slots.iter().zip(&items).enumerate() {
        let go = Go::Run(RunGo::Shelf(i));
        match cards_on.get(i) {
            Some(offered) => {
                cards::face(c, f, icons, &offered.view, (r, go));
                if !layout.compact() {
                    let mut words = c.spawn(super::column(words_area(r)));
                    words.with_children(|c| {
                        let about = &offered.about;
                        let color = theme::rarity_color(about.rarity);
                        c.spawn(centered(about.name.clone(), theme::BODY, color));
                        c.spawn(centered(about.line.clone(), theme::NOTE, theme::MUTED));
                        let size = (theme::BODY_S, theme::TEXT);
                        terms::rules(c, f.session.voice(), &about.text, false, size);
                    });
                }
            }
            None => {
                if let Some((name, words)) = &relic {
                    relic_tile(c, f, icons, name, (r, go));
                    if !layout.compact() {
                        c.spawn(super::column(words_area(r))).with_children(|c| {
                            c.spawn(centered(name.clone(), theme::BODY, theme::TEXT));
                            c.spawn(text(words.clone(), theme::BODY_S, theme::TEXT));
                        });
                    }
                }
            }
        }
        tag(c, r, item);
    }
    if layout.compact() {
        fit_detail(detail_box(c, layout), detail(layout, false));
    }
    removal_button(c, f, &remove);
    frame::run_bar(c, f, icons);
    let main = f
        .can(Go::Run(RunGo::Buy))
        .then_some((buy, Target::Screen(Go::Run(RunGo::Buy))));
    let back = (leave, Target::Screen(Go::Run(RunGo::LeaveShop)));
    frame::action_bar_as(c, f, icons, back, main);
}

/// Where the `n` things on sale stand, in a row.
fn slots(layout: Layout, n: usize) -> Vec<Rect> {
    let count = n.max(1) as f32;
    let (size, step, left, top) = if layout.compact() {
        let area = PHONE_GRID;
        let step = area.width() / count;
        let width = (step - sizes::SPACE_M)
            .min((area.height() - TAG) * 3.0 / 4.0)
            .min(230.0)
            .floor();
        let size = Vec2::new(width, (width * 4.0 / 3.0).round());
        let top = area.min.y + (area.height() - size.y - TAG) / 2.0;
        (size, step, area.min.x, top)
    } else {
        let screen = layout.screen().x;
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

/// A wide screen's words under a slot.
fn words_area(r: Rect) -> Rect {
    let x = r.center().x;
    let top = r.max.y + TAG + sizes::SPACE_M;
    Rect::new(x - SLOT / 2.0 + 8.0, top, x + SLOT / 2.0 - 8.0, 900.0)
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
    name: &str,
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
        c.spawn(icons.node(Icon::Gems, r.width() * 0.4, theme::GLOW));
        c.spawn(centered(name.to_owned(), theme::BODY, theme::TEXT));
        if chosen {
            cards::picked_badge(c, icons, r.size());
        }
    });
}

/// "Remove a card", in the middle of the ActionBar.
fn removal_button(c: &mut ChildSpawnerCommands, f: &Fight, words: &str) {
    let area = action_bar::middle(f.layout);
    let width = area.width().min(460.0);
    let x = area.center().x;
    let r = Rect::new(x - width / 2.0, area.min.y, x + width / 2.0, area.max.y);
    let go = Go::Run(RunGo::RemoveForShards);
    let node = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..place(r)
    };
    c.spawn((node, Pickable::IGNORE)).with_children(|c| {
        button(c, words, Target::Screen(go), theme::BODY);
    });
}
