//! The DetailBox's rect: the right third of the Panel on the wide frame; on the phone it floats over the
//! Panel on the side away from the finger, as the fight's card preview does.

use crate::layout::part::rect;
use crate::layout::{Layout, panel, sizes};
use bevy::math::Rect;

/// `on_left`: the pointer is on the left half of the screen (the phone's box then goes right).
pub fn area(l: Layout, on_left: bool) -> Rect {
    let p = panel::inner(l);
    match l {
        Layout::Wide => {
            let w = (p.width() - 2.0 * sizes::SPACE_L) / 3.0;
            Rect::new(p.max.x - w, p.min.y, p.max.x, p.max.y)
        }
        Layout::Compact => {
            let w = 430.0;
            let x = if on_left { p.max.x - w } else { p.min.x };
            rect(x, p.min.y, w, p.height())
        }
    }
}

/// The phone's box kept between `top` and `bottom`, clear of what a screen always shows; the wide
/// frame's is where it always is.
pub fn between(l: Layout, on_left: bool, top: f32, bottom: f32) -> Rect {
    let r = area(l, on_left);
    match l {
        Layout::Wide => r,
        Layout::Compact => Rect::new(r.min.x, top, r.max.x, bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_in_both_frames() {
        let wide = area(Layout::Wide, false);
        assert_eq!(wide, Rect::new(1288.0, 88.0, 1896.0, 942.0));
        assert_eq!(area(Layout::Wide, true), wide);
        assert_eq!(area(Layout::Compact, false), rect(16.0, 16.0, 430.0, 454.0));
        assert_eq!(area(Layout::Compact, true), rect(724.0, 16.0, 430.0, 454.0));
        for l in [Layout::Wide, Layout::Compact] {
            let p = panel::area(l);
            for r in [area(l, false), area(l, true)] {
                assert!(p.contains(r.min) && p.contains(r.max), "{l:?} {r:?}");
            }
        }
    }
}
