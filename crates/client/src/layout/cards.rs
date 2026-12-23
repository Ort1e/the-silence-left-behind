//! Where the run's cards sit: the deck on a wide screen, and the phone's grid of whole cards,
//! shared by the deck views and the offers.

use crate::layout::{Layout, detail_box};
use bevy::math::{Rect, Vec2};

pub(crate) const DECK: Rect = Rect {
    min: Vec2::new(60.0, 200.0),
    max: Vec2::new(1268.0, 920.0),
};
/// The phone's card grid: under the heading and the RunBar chip, above the ActionBar. The detail
/// box floats over it, to the side away from the finger.
pub(crate) const PHONE_GRID: Rect = Rect {
    min: Vec2::new(16.0, 76.0),
    max: Vec2::new(1154.0, 470.0),
};
/// Whole 3:4 cards a row on the phone.
pub(crate) const PHONE_PER_ROW: usize = 5;

/// The DetailBox of a card list: on a phone it leaves the run chip in sight.
pub(crate) fn detail(l: Layout, on_left: bool) -> Rect {
    let bottom = detail_box::area(l, on_left).max.y;
    detail_box::between(l, on_left, PHONE_GRID.min.y, bottom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn a_phones_detail_box_leaves_the_run_chip_in_sight() {
        let chip = crate::layout::run_bar::bar(Layout::Compact);
        for on_left in [false, true] {
            assert!(!overlap(detail(Layout::Compact, on_left), chip));
        }
    }
}
