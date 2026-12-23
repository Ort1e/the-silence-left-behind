//! Where a fight's hint sits.

use bevy::math::{Rect, Vec2};

/// Left, between the card preview and the player's bar: over no card nor button of the fight.
pub(crate) const AREA: Rect = Rect {
    min: Vec2::new(24.0, 630.0),
    max: Vec2::new(444.0, 740.0),
};
/// A phone's: over the board's left, under the preview's title.
pub(crate) const PHONE_AREA: Rect = Rect {
    min: Vec2::new(6.0, 150.0),
    max: Vec2::new(262.0, 270.0),
};
