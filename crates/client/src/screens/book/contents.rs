//! The content table of a book: a line per entry, its name on the left and its page on the right.

use super::scrollable;
use crate::input::Clickable;
use crate::input::scroll::{self, Memory};
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::new_mark;
use crate::look::theme::{self, text};
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;

/// A line of the content table.
pub enum Row {
    /// What the entries under it have in common.
    Label(String),
    Entry {
        name: String,
        icon: Option<Icon>,
        /// Something on its page was not looked at yet.
        new: bool,
        /// The page it starts on.
        page: Option<usize>,
        target: Target,
    },
}

/// The content table, under its heading, filling its page down to the footer; a long one scrolls.
pub fn contents(
    c: &mut ChildSpawnerCommands,
    (icons, at): (&Icons, &Memory),
    heading: &str,
    rows: Vec<Row>,
) {
    c.spawn(theme::centered(heading, theme::HEADING, theme::PAGE_HEAD));
    let key = scroll::CONTENTS;
    scrollable(c, key, at.get(key), |c| {
        for row in rows {
            line(c, icons, row);
        }
    });
}

fn line(c: &mut ChildSpawnerCommands, icons: &Icons, row: Row) {
    let (name, icon, new, page, target) = match row {
        Row::Label(words) => {
            let node = Node {
                margin: UiRect::top(px(8.0)),
                flex_shrink: 0.0,
                ..default()
            };
            c.spawn((node, Pickable::IGNORE))
                .with_child(text(words, theme::BODY_S, theme::MUTED));
            return;
        }
        Row::Entry {
            name,
            icon,
            new,
            page,
            target,
        } => (name, icon, new, page, target),
    };
    let rest = theme::PAGE_EDGE.with_alpha(0.45);
    c.spawn((
        Node {
            width: percent(100.0),
            min_height: px(46.0),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            column_gap: px(12.0),
            padding: UiRect::axes(px(14.0), px(4.0)),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            ..default()
        },
        BackgroundColor(theme::PAGE_BOX.with_alpha(0.55)),
        BorderColor::all(rest),
        hit_box::Edge(rest),
        Clickable(target),
    ))
    .with_children(|c| {
        if let Some(icon) = icon {
            c.spawn(icons.node(icon, 26.0, theme::PAGE_HEAD));
        }
        let room = Node {
            flex_grow: 1.0,
            flex_shrink: 1.0,
            min_width: px(0.0),
            ..default()
        };
        c.spawn((room, Pickable::IGNORE))
            .with_child(text(name, theme::BODY, theme::TEXT));
        if let Some(page) = page {
            c.spawn(text(page.to_string(), theme::BODY_S, theme::MUTED));
        }
        if new {
            new_mark::in_line(c);
        }
    });
}
