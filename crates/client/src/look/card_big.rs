//! The big card: a card at full size (its frame, its picture, its name and numbers) with its text
//! beside or under it. Every place that reads a card in full uses it (`Go::Over(OverGo::Look)`, `Go::Run(RunGo::PickCard)`).

use crate::layout::Layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::{card, card_face, theme};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Voice;
use presenter::view::CardView;

/// The card's size, 3:4 as the artwork: wide, it tops the detail box; on a phone, it stands beside the text.
pub fn size(l: Layout) -> Vec2 {
    let inner =
        crate::layout::detail_box::area(l, false).size() - 2.0 * (theme::EDGE + sizes::SPACE_M);
    let w = l.pick(inner.x.min(330.0), 176.0);
    Vec2::new(w, (w * 4.0 / 3.0).round())
}

/// The node holding the card and its text: a column wide, a row on a phone.
pub fn holder(l: Layout) -> impl Bundle + use<> {
    (
        Node {
            flex_direction: l.pick(FlexDirection::Column, FlexDirection::Row),
            align_items: AlignItems::Center,
            column_gap: px(sizes::SPACE_M),
            row_gap: px(sizes::SPACE_M),
            overflow: Overflow::clip(),
            // `clip` keeps its content's height as its least: the box's height wins.
            min_height: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// The card itself, at `size(l)`.
pub fn spawn(c: &mut ChildSpawnerCommands, icons: &Icons, voice: Voice, v: &CardView, l: Layout) {
    let size = size(l);
    c.spawn(card::flowing(size))
        .with_children(|c| card_face::face(c, icons, voice, v, (size, l)));
}

/// The node for the card's text: it fills what the card leaves.
pub fn words() -> impl Bundle + use<> {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_width: px(0.0),
            // A phone's box is low: the words take its height, and shrink if they are longer.
            align_self: AlignSelf::Stretch,
            min_height: px(0.0),
            ..default()
        },
        Shrink,
        Pickable::IGNORE,
    )
}
