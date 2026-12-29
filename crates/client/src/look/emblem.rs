//! A card's own picture while it has no artwork: its icon in its family's color, and a smaller mark over the
//! lower right corner that says what it does, in its kind's color.

use crate::look::icons::Icons;
use crate::look::theme;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::CardView;

/// The mark's side, as a share of the icon's.
const MARK: f32 = 0.45;
/// Under this, the mark would be a speck.
const SMALLEST: f32 = 30.0;

/// A card's picture's color.
pub fn color(v: &CardView) -> Color {
    v.tint.map_or_else(
        || theme::kind_color(v.kind),
        |[r, g, b]| Color::srgb_u8(r, g, b),
    )
}

/// The icon and its mark, `side` square.
pub fn spawn(c: &mut ChildSpawnerCommands, icons: &Icons, v: &CardView, side: f32, alpha: f32) {
    let mark = v.mark.filter(|_| side >= SMALLEST);
    c.spawn((
        Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        c.spawn(icons.node(v.icon, side, color(v).with_alpha(alpha)));
        let Some(mark) = mark else { return };
        let small = side * MARK;
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(-small / 3.0),
                bottom: px(-small / 4.0),
                padding: px(small / 10.0).all(),
                border_radius: BorderRadius::all(px(small / 4.0)),
                ..default()
            },
            BackgroundColor(theme::PANEL.with_alpha(0.95)),
            Pickable::IGNORE,
        ))
        .with_child(icons.node(mark, small, theme::kind_color(v.kind).with_alpha(alpha)));
    });
}
