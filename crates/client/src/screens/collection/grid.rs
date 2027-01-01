//! The collection's card grid: the page's cards by rarity, each whole at its 3:4 frame; a page too long
//! for the room scrolls (`input::scroll`).

use super::GAP;
use crate::input::Clickable;
use crate::input::scroll::{self, Memory, ScrollKey, Scrollable};
use crate::layout::book;
use crate::layout::collection::{LABEL, PER_ROW};
use crate::look::card;
use crate::look::card_face;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::new_mark;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Collection;
use presenter::view::{CardView, Page};

/// Room kept around the cards inside the scroll area: their shadow and edge glow stay visible.
const MARGIN: f32 = 10.0;

/// The page's cards, a heading and a wrapped row group per rarity, in a scroll area with its bar, filling the
/// book's even page.
pub fn cards(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (number, page): (usize, &Page),
    at: &Memory,
) {
    let page_w = book::left_page().width() - 2.0 * book::PAGE_PAD;
    let inner = page_w - scroll::BAR - GAP - 2.0 * MARGIN;
    let per_row = PER_ROW;
    // The whole frame, never cropped: 3:4, the height follows the width.
    let width = ((inner - (per_row - 1) as f32 * GAP) / per_row as f32).floor();
    let size = Vec2::new(width, (width * 4.0 / 3.0).round());
    let key = scroll::collection_cards_key(number);
    let top = at.get(key);
    c.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(GAP),
            width: percent(100.0),
            flex_grow: 1.0,
            min_height: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let mut list = c.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(GAP),
                padding: px(MARGIN).all(),
                overflow: Overflow::scroll_y(),
                flex_grow: 1.0,
                min_width: px(0.0),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, top)),
            ScrollKey(key),
            Scrollable,
            Pickable::IGNORE,
        ));
        let list_id = list.id();
        list.with_children(|c| {
            for row in &page.rows {
                if let Some(heading) = row.heading.as_ref() {
                    c.spawn((
                        Node {
                            height: px(LABEL),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_child(text(
                        heading.clone(),
                        theme::BODY_S,
                        theme::rarity_color(row.rarity),
                    ));
                }
                let wrap = Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(GAP),
                    row_gap: px(GAP),
                    flex_shrink: 0.0,
                    margin: UiRect::bottom(px(GAP)),
                    ..default()
                };
                c.spawn((wrap, Pickable::IGNORE)).with_children(|c| {
                    for v in &row.cards {
                        slot(c, f, icons, v, size);
                    }
                });
            }
        });
        scroll::bar_in(c, list_id);
    });
}

/// A card seen (pointed at, it is read), or a face-down slot.
fn slot(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, v: &CardView, size: Vec2) {
    let mut e = c.spawn(card::flowing(size));
    if let Some(id) = v.card {
        e.insert((
            hit_box::Edge(theme::kind_color(v.kind).with_alpha(0.45)),
            Clickable(Target::Screen(Go::Over(OverGo::Look(id)))),
        ));
    }
    let s = &f.session;
    let id = v.card.map(|id| &s.content.cards.get(id).id);
    e.with_children(|c| {
        card_face::face(c, icons, s.voice(), v, size);
        if id.is_some_and(|id| s.marked(id)) {
            new_mark::on_card(c, s.say(Collection::New));
        }
    });
}
