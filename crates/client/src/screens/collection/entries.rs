//! The collection's powers and relics: a box each, at a size that reads; a long page scrolls
//! (`input::scroll`).

use super::GAP;
use crate::input::Clickable;
use crate::input::scroll::{self, Memory, Reveals, Scrollable};
use crate::layout::collection::GRID;
use crate::look::hit_box;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::screens::setup::label;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::math::Rect;
use bevy::prelude::*;
use presenter::view::{Entry, Page};

/// The page's titled entry lists.
pub fn list(c: &mut ChildSpawnerCommands, (number, page): (usize, &Page), at: &Memory) {
    let width = 420.0;
    let room = GRID;
    let area = Rect::new(
        room.min.x,
        room.min.y,
        room.max.x - scroll::BAR - GAP,
        room.max.y,
    );
    let top = if at.0 == number { at.1 } else { 0.0 };
    let mut list = c.spawn((
        panel::scrolling(area),
        ScrollPosition(Vec2::new(0.0, top)),
        Scrollable,
        Reveals,
    ));
    let list_id = list.id();
    list.with_children(|c| {
        let mut offset = 0;
        for (heading, entries) in &page.lists {
            label(c, heading.clone());
            grid(c, |c| {
                for (i, e) in entries.iter().enumerate() {
                    entry(c, e, offset + i, width);
                }
            });
            offset += entries.len();
        }
    });
    scroll::bar(c, area, list_id);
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
        BackgroundColor(if e.on { theme::CARD } else { theme::CARD_DIM }),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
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
