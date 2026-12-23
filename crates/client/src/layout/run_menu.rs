//! Where the run menu's panel sits.

use bevy::math::{Rect, Vec2};

/// The open panel, under the button.
pub(crate) const PANEL: Rect = Rect {
    min: Vec2::new(1596.0, 84.0),
    max: Vec2::new(1896.0, 494.0),
};
/// Two columns: the run menu has ten buttons, and a phone is 540 high.
pub(crate) const PHONE_PANEL: Rect = Rect {
    min: Vec2::new(640.0, 58.0),
    max: Vec2::new(1164.0, 424.0),
};
