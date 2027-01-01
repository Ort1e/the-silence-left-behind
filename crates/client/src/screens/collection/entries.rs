//! The collection's powers and relics: a box each, at a size that reads; a long page scrolls
//! (`input::scroll`).

use super::GAP;
use crate::input::Clickable;
use crate::input::scroll::{self, Memory, ScrollKey, Scrollable};
use crate::layout::book;
use crate::look::hit_box;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::screens::setup::label;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{Entry, Page};

/// The page's entry lists, filling the book's even page. `key` is the scroll memory key.
pub fn list(c: &mut ChildSpawnerCommands, page: &Page, at: &Memory, key: usize) {
    let page_w = book::left_page().width() - 2.0 * book::PAGE_PAD;
    // Two entries a row, with the bar beside the list.
    let width = (panel::filled_inner(page_w - scroll::BAR - GAP) - 10.0) / 2.0;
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
            panel::scrolling_fill(),
            ScrollPosition(Vec2::new(0.0, top)),
            ScrollKey(key),
            Scrollable,
        ));
        let list_id = list.id();
        list.with_children(|c| {
            let mut offset = 0;
            for (heading, entries) in &page.lists {
                if !heading.is_empty() {
                    label(c, heading.clone());
                }
                grid(c, |c| {
                    for (i, e) in entries.iter().enumerate() {
                        entry(c, e, offset + i, width);
                    }
                });
                offset += entries.len();
            }
        });
        scroll::bar_in(c, list_id);
    });
}

fn grid(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    c.spawn((
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(10.0),
            row_gap: px(10.0),
            margin: UiRect::bottom(px(14.0)),
            // A scrolled column must not squeeze its rows.
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(fill);
}

/// A power or relic: its name and whether it is had; pointed at, its text.
fn entry(c: &mut ChildSpawnerCommands, e: &Entry, i: usize, width: f32) {
    let color = if e.on { theme::TEXT } else { theme::MUTED };
    let name = theme::TITLE;
    let line = theme::BODY_S;
    c.spawn((
        Node {
            width: px(width),
            min_height: px(84.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(12.0), px(6.0)),
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        },
        BackgroundColor(if e.on {
            theme::PAGE_CARD
        } else {
            theme::PAGE_CARD_DIM
        }),
        BorderColor::all(theme::PAGE_EDGE),
        hit_box::Edge(theme::PAGE_EDGE),
        Clickable(Target::Screen(Go::Nav(NavGo::Entry(i)))),
    ))
    .with_children(|c| {
        c.spawn(text(e.name.clone(), name, color));
        c.spawn(text(e.line.clone(), line, theme::MUTED));
        if let Some(new) = &e.new {
            c.spawn(text(new.clone(), theme::NOTE, theme::GLOW));
        }
    });
}
