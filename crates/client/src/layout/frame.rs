//! Where the words of the run frame's screens sit.

use bevy::math::Rect;

/// Where a screen's one-line title sits (the Guide, the Help, the records), top left of the Panel.
pub fn title_at() -> Rect {
    Rect::new(40.0, 84.0, 1880.0, 142.0)
}

/// Where a beaten elite's piece is told: top right of the reward screen.
pub fn spoils() -> Rect {
    Rect::new(1180.0, 92.0, 1880.0, 190.0)
}

/// Where the words of a confirmation (reset progress, reset records) sit, under its banner.
pub fn confirm_words() -> Rect {
    Rect::new(260.0, 340.0, 1660.0, 480.0)
}
