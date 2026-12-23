//! Where the parts of the guide sit.

use bevy::math::{Rect, Vec2};

pub(crate) const SECTIONS: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(400.0, 890.0),
};
/// The page, 838 by 740 pixels, where the section shown scrolls (and the phone's smaller one).
pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(430.0, 150.0),
    max: Vec2::new(1268.0, 890.0),
};
/// Two columns of buttons: ten sections do not fit in one at a finger's height.
pub(crate) const PHONE_SECTIONS: Rect = Rect {
    min: Vec2::new(10.0, 78.0),
    max: Vec2::new(490.0, 478.0),
};
pub(crate) const PHONE_PAGE: Rect = Rect {
    min: Vec2::new(500.0, 78.0),
    max: Vec2::new(1160.0, 470.0),
};
