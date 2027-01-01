//! The DetailBox: what is pointed or focused, told in full. It never takes the click. Where it is:
//! `layout/detail_box.rs`.

use crate::layout::sizes;
use crate::look::theme;
use crate::place;
use bevy::prelude::*;

/// Its node: drawn like a box, and not pickable, so the click goes to what is under it.
pub fn bundle(r: Rect) -> impl Bundle {
    box_node(place(r), (theme::PANEL, theme::PANEL_EDGE))
}

/// The same box filling its parent, as a book page's own detail box: a fixed-height viewport that
/// scrolls its own content when the text is too long to fit.
pub fn filling() -> impl Bundle {
    let node = Node {
        width: percent(100.0),
        flex_grow: 1.0,
        flex_basis: px(0.0),
        min_height: px(0.0),
        overflow: Overflow::scroll_y(),
        ..default()
    };
    box_node(node, (theme::PAGE_BOX, theme::PAGE_EDGE))
}

/// The same box sizing to its content, at the end of a page's scrolling column: it must not be
/// squeezed by the column, or its texts would shrink to fit instead of the column scrolling.
pub fn growing() -> impl Bundle {
    let node = Node {
        width: percent(100.0),
        flex_shrink: 0.0,
        ..default()
    };
    box_node(node, (theme::PAGE_BOX, theme::PAGE_EDGE))
}

fn box_node(node: Node, (fill, edge): (Color, Color)) -> impl Bundle {
    (
        Node {
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            padding: UiRect::all(px(sizes::SPACE_M)),
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            ..node
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        Pickable::IGNORE,
    )
}
