//! The places of the selection screen: a card a traveler, the closed ones a dark shape.

use crate::look::button::button_node;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::target::{Go, SetupGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::view::TravelerView;

/// Sizes of a card's parts.
struct Sizes {
    medal: f32,
    title: f32,
    body: f32,
    gap: f32,
}

pub(super) fn cards(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    area: Rect,
    places: &[TravelerView],
) {
    let sizes = Sizes {
        medal: 180.0,
        title: theme::TITLE,
        body: theme::BODY_S,
        gap: 10.0,
    };
    let mut row = panel::node(area);
    row.column_gap = px(24.0);
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for place in places {
            card(c, icons, place, &sizes);
        }
    });
}

fn card(c: &mut ChildSpawnerCommands, icons: &Icons, v: &TravelerView, s: &Sizes) {
    let frame = Node {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        flex_basis: px(0),
        align_items: AlignItems::Center,
        row_gap: px(s.gap),
        padding: px(s.gap + 6.0).all(),
        border: px(3.0).all(),
        border_radius: BorderRadius::all(px(12.0)),
        overflow: Overflow::clip(),
        ..default()
    };
    match v.class {
        Some(i) => {
            let target = Target::Screen(Go::Setup(SetupGo::Class(i)));
            let mut card = c.spawn(button_node(target));
            card.entry::<Node>().and_modify(move |mut n| *n = frame);
            card.with_children(|c| open(c, icons, v, s));
        }
        None => {
            let closed = (
                frame,
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::PANEL_EDGE),
                Pickable::IGNORE,
            );
            c.spawn(closed).with_children(|c| {
                medal(c, icons, v.portrait, s.medal, Color::BLACK);
                c.spawn(text("?", s.title, theme::MUTED));
                if let Some(hint) = &v.hint {
                    line(c, hint, s.body, theme::MUTED);
                }
            });
        }
    }
}

fn open(c: &mut ChildSpawnerCommands, icons: &Icons, v: &TravelerView, s: &Sizes) {
    let [r, g, b] = v.tint;
    let color = Color::srgb_u8(r, g, b);
    let names = |c: &mut ChildSpawnerCommands| {
        line(c, &v.title, s.title, theme::GLOW);
        line(c, &v.doctrine, s.body, theme::MUTED);
    };
    medal(c, icons, v.portrait, s.medal, color);
    names(c);
    line(c, &v.presentation, s.body, theme::TEXT);
    line(c, &v.power, s.body, theme::MUTED);
    if !v.best.is_empty() {
        line(c, &v.best, s.body, theme::MUTED);
    }
}

/// The portrait in its round frame.
pub(super) fn medal(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    portrait: Icon,
    size: f32,
    color: Color,
) {
    let ring = (
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: px(3.0).all(),
            border_radius: BorderRadius::all(px(size / 2.0)),
            ..default()
        },
        BackgroundColor(theme::BUTTON),
        BorderColor::all(theme::PANEL_EDGE),
        Pickable::IGNORE,
    );
    c.spawn(ring).with_children(|c| {
        c.spawn(icons.node(portrait, size * 0.66, color));
    });
}

/// A centered line that wraps inside the card.
fn line(c: &mut ChildSpawnerCommands, words: &str, size: f32, color: Color) {
    c.spawn((
        text(words, size, color),
        TextLayout::justify(Justify::Center),
        Node {
            max_width: percent(100),
            ..default()
        },
    ));
}
