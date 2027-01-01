//! The footer of a physical book page: its arrow and number.

use crate::input::scroll::{self, ScrollKey, Scrollable};
use crate::layout::action_bar as at;
use crate::look::button::{Role, button_node};
use crate::look::icons::Icons;
use crate::look::theme;
use crate::screens::frame;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::text::Book;

/// A scrollable column beside its bar, with an independent saved position.
pub fn scrollable(
    c: &mut ChildSpawnerCommands,
    key: usize,
    top: f32,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(scroll::GAP),
            width: percent(100.0),
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_height: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let mut list = c.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(scroll::GAP),
                width: percent(100.0),
                flex_grow: 1.0,
                flex_basis: px(0.0),
                min_width: px(0.0),
                min_height: px(0.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, top)),
            ScrollKey(key),
            Scrollable,
            Pickable::IGNORE,
        ));
        let id = list.id();
        list.with_children(fill);
        scroll::bar_in(c, id);
    });
}

/// A box that fills the rest of its page and scrolls its own content, with its bar beside it.
/// The bundle scrolls (`detail_box::filling()`); the offset is kept under `key`.
pub fn viewport(c: &mut ChildSpawnerCommands, key: usize, top: f32, bundle: impl Bundle) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(scroll::GAP),
            width: percent(100.0),
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_height: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let list = c.spawn((
            bundle,
            ScrollPosition(Vec2::new(0.0, top)),
            ScrollKey(key),
            Scrollable,
        ));
        let id = list.id();
        scroll::bar_in(c, id);
    });
}

/// The book's ActionBar: Back, Close book, and Contents, always in their fixed places.
pub(super) fn action_bar(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    close: Target,
    contents: Target,
) {
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
    let size = theme::BAR;
    let close_label = f.session.say(Book::Close);
    frame::button_at(
        c,
        (at::book_close(), close),
        Role::Secondary,
        (icons, None),
        Some((&close_label, size)),
    );
    let contents_label = f.session.say(Book::Contents);
    frame::button_at(
        c,
        (at::book_contents(), contents),
        Role::Secondary,
        (icons, None),
        Some((&contents_label, size)),
    );
}

/// The arrow and page number at the bottom of one physical page. The spacer keeps the footer at
/// the bottom when the page's content is short. An unavailable arrow is only drawn, not a dead button.
pub(super) fn footer(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    number: Option<usize>,
    left: bool,
    target: Option<Target>,
) {
    let row = Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        justify_content: if left {
            JustifyContent::FlexStart
        } else {
            JustifyContent::FlexEnd
        },
        column_gap: px(8.0),
        width: percent(100.0),
        height: px(36.0),
        flex_shrink: 0.0,
        margin: UiRect::new(Val::ZERO, Val::ZERO, Val::Auto, Val::ZERO),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        let number = |c: &mut ChildSpawnerCommands| {
            if let Some(n) = number {
                c.spawn(theme::text(n.to_string(), theme::NOTE, theme::MUTED));
            }
        };
        if left {
            arrow(c, icons, target, false);
            number(c);
        } else {
            number(c);
            arrow(c, icons, target, true);
        }
    });
}

/// One footer arrow, using the existing return-arrow picture turned towards the right when needed.
fn arrow(c: &mut ChildSpawnerCommands, icons: &Icons, target: Option<Target>, right: bool) {
    let color = if target.is_some() {
        theme::TEXT
    } else {
        theme::MUTED
    };
    let angle = if right { std::f32::consts::PI } else { 0.0 };
    let icon = (
        icons.node(Icon::ReturnArrow, 22.0, color),
        UiTransform::from_rotation(Rot2::radians(angle)),
    );
    if let Some(target) = target {
        let mut b = c.spawn(button_node(target));
        b.entry::<Node>().and_modify(|mut n| {
            n.width = px(36.0);
            n.height = px(32.0);
            n.padding = UiRect::all(px(2.0));
            n.border = px(0.0).all();
        });
        b.with_child(icon);
    } else {
        c.spawn(icon);
    }
}
