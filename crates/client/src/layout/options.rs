//! Where the choices of the options sit.

use crate::layout::{Layout, sizes};
use bevy::math::{Rect, Vec2};

pub(crate) const CHOICES: Rect = Rect {
    min: Vec2::new(510.0, 210.0),
    max: Vec2::new(1410.0, 950.0),
};
pub(crate) const PHONE_CHOICES: Rect = Rect {
    min: Vec2::new(10.0, 106.0),
    max: Vec2::new(1160.0, 478.0),
};
/// One box of a volume row: a finger hits it on a phone.
pub(crate) fn level(l: Layout) -> Vec2 {
    l.pick(Vec2::new(30.0, 34.0), Vec2::new(sizes::TOUCH_MIN, 48.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_hits_a_volume_box() {
        assert!(level(Layout::Compact).min_element() >= sizes::TOUCH_MIN);
    }
}
