//! Where the parts of the guide sit.

use bevy::math::{Rect, Vec2};

pub(crate) const SECTIONS: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(400.0, 890.0),
};
/// The page, 838 by 740 pixels, where the section shown scrolls.
pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(430.0, 150.0),
    max: Vec2::new(1268.0, 890.0),
};
