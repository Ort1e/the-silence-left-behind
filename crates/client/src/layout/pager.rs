//! The Pager, in the ActionBar's middle: older / newer and "n / m" (the page itself is the screen's own
//! state). LB / RB, PgUp / PgDn and the wheel turn it too.

use crate::layout::action_bar;
use crate::layout::part::rect;
use bevy::math::Rect;

fn sizes() -> (f32, f32, f32) {
    // Button width, label width, gap.
    (180.0, 160.0, 16.0)
}

/// The label, in the middle of the ActionBar.
pub fn label() -> Rect {
    let m = action_bar::middle();
    let (_, lw, _) = sizes();
    rect(m.center().x - lw / 2.0, m.min.y, lw, m.height())
}

pub fn older() -> Rect {
    let (bw, _, gap) = sizes();
    let t = label();
    rect(t.min.x - gap - bw, t.min.y, bw, t.height())
}

pub fn newer() -> Rect {
    let (bw, _, gap) = sizes();
    let t = label();
    rect(t.max.x + gap, t.min.y, bw, t.height())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(older(), rect(684.0, 985.0, 180.0, 76.0));
        assert_eq!(newer(), rect(1056.0, 985.0, 180.0, 76.0));
        let m = action_bar::middle();
        for r in [older(), label(), newer()] {
            assert!(m.contains(r.min) && m.contains(r.max), "{r:?}");
        }
        assert!(!overlap(older(), label()) && !overlap(label(), newer()));
    }
}
