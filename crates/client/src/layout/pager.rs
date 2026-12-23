//! The Pager, in the ActionBar's middle: older / newer and "n / m" (the page itself is the screen's own
//! state). LB / RB, PgUp / PgDn and the wheel turn it too.

use crate::layout::part::rect;
use crate::layout::{Layout, action_bar};
use bevy::math::Rect;

fn sizes(l: Layout) -> (f32, f32, f32) {
    // Button width, label width, gap.
    l.pick((180.0, 160.0, 16.0), (120.0, 120.0, 8.0))
}

/// The label, in the middle of the ActionBar.
pub fn label(l: Layout) -> Rect {
    let m = action_bar::middle(l);
    let (_, lw, _) = sizes(l);
    rect(m.center().x - lw / 2.0, m.min.y, lw, m.height())
}

pub fn older(l: Layout) -> Rect {
    let (bw, _, gap) = sizes(l);
    let t = label(l);
    rect(t.min.x - gap - bw, t.min.y, bw, t.height())
}

pub fn newer(l: Layout) -> Rect {
    let (bw, _, gap) = sizes(l);
    let t = label(l);
    rect(t.max.x + gap, t.min.y, bw, t.height())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(older(Layout::Wide), rect(684.0, 985.0, 180.0, 76.0));
        assert_eq!(newer(Layout::Wide), rect(1056.0, 985.0, 180.0, 76.0));
        assert_eq!(older(Layout::Compact), rect(397.0, 486.0, 120.0, 44.0));
        assert_eq!(newer(Layout::Compact), rect(653.0, 486.0, 120.0, 44.0));
        for l in [Layout::Wide, Layout::Compact] {
            let m = action_bar::middle(l);
            for r in [older(l), label(l), newer(l)] {
                assert!(m.contains(r.min) && m.contains(r.max), "{l:?} {r:?}");
            }
            assert!(!overlap(older(l), label(l)) && !overlap(label(l), newer(l)));
        }
    }
}
