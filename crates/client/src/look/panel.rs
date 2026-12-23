//! The Panel: the area that holds one screen's content, between the bars. Edge 2, radius 10.

use crate::layout::sizes;
use crate::look::part;
use crate::look::theme;
use bevy::prelude::*;

fn bundle_node(r: Rect) -> Node {
    Node {
        border: px(theme::EDGE).all(),
        border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
        ..part::node(r)
    }
}

/// A Panel's node at a rect (an overlay's Panel is smaller than the screen's).
pub fn bundle(r: Rect) -> impl Bundle {
    (
        bundle_node(r),
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
    )
}

/// Like `padded`, but a long content scrolls (`input::scroll`) instead of shrinking.
pub fn scrolling(r: Rect) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            padding: px(sizes::SPACE_M).all(),
            overflow: Overflow::scroll_y(),
            ..bundle_node(r)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        Pickable::IGNORE,
    )
}

/// A Panel that lays its children out in a column: padded, clipped, and not clickable itself.
pub fn padded(r: Rect) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            padding: px(sizes::SPACE_M).all(),
            overflow: Overflow::clip(),
            ..bundle_node(r)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    )
}
