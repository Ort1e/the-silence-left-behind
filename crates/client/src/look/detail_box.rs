//! The DetailBox: what is pointed or focused, told in full. It never takes the click. Where it is:
//! `layout/detail_box.rs`.

use crate::layout::sizes;
use crate::look::theme;
use crate::place;
use bevy::prelude::*;

/// Its node: drawn like a box, and not pickable, so the click goes to what is under it.
pub fn bundle(r: Rect) -> impl Bundle {
    (
        Node {
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            padding: UiRect::all(px(sizes::SPACE_M)),
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            ..place(r)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        Pickable::IGNORE,
    )
}
