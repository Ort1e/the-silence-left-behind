//! Where the parts of the collection sit.

use crate::layout::part::corners;
use crate::layout::{Layout, detail_box};
use bevy::math::{Rect, Vec2};

pub(crate) const TABS: Rect = Rect {
    min: Vec2::new(40.0, 180.0),
    max: Vec2::new(330.0, 950.0),
};
pub(crate) const GRID: Rect = Rect {
    min: Vec2::new(350.0, 180.0),
    max: Vec2::new(1268.0, 950.0),
};
/// The title and the counts over the tabs: wide, then phone.
pub(crate) const HEAD: (Rect, Rect) = (
    corners(60.0, 70.0, 1860.0, 172.0),
    corners(10.0, 2.0, 1160.0, 60.0),
);
/// The DetailBox: on a phone it leaves the title and the counts in sight.
pub(crate) fn detail(l: Layout, on_left: bool) -> Rect {
    let bottom = detail_box::area(l, on_left).max.y;
    detail_box::between(l, on_left, PHONE.grid.min.y, bottom)
}
pub(crate) const PER_ROW: usize = 6;
/// The rarity over a row.
pub(crate) const LABEL: f32 = 28.0;

/// Where the collection's parts are.
pub(crate) struct Places {
    pub tabs: Rect,
    pub grid: Rect,
    pub per_row: usize,
    pub label: f32,
}

pub(crate) const WIDE: Places = Places {
    tabs: TABS,
    grid: GRID,
    per_row: PER_ROW,
    label: LABEL,
};
/// A phone's: the tabs two by two, four cards a row.
pub(crate) const PHONE: Places = Places {
    tabs: corners(8.0, 62.0, 308.0, 478.0),
    grid: corners(316.0, 62.0, 836.0, 478.0),
    per_row: 4,
    // No room for the rarities' names: the rows are apart, the names wear the color.
    label: 0.0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn a_phones_detail_box_leaves_the_head_in_sight() {
        for on_left in [false, true] {
            assert!(!overlap(detail(Layout::Compact, on_left), HEAD.1));
        }
    }
}
