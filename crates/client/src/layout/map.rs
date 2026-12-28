//! Where the parts of the map screen sit, in each frame: the Panel's content between the bars.

use crate::layout::part::rect;
use crate::layout::{Layout, action_bar, detail_box, panel};
use bevy::math::{Rect, Vec2};

/// The title, over the nodes: beside the run chip on a phone.
pub fn title(l: Layout) -> Rect {
    l.pick(
        rect(340.0, 72.0, 760.0, 40.0),
        rect(228.0, 8.0, 876.0, 34.0),
    )
}

/// The Doctrine's line (or the biome's), under the title.
pub fn intro(l: Layout) -> Rect {
    l.pick(
        rect(340.0, 112.0, 760.0, 34.0),
        rect(228.0, 42.0, 876.0, 32.0),
    )
}

/// What the nodes mean: a column at the left of the Panel; a row under the map on a phone.
pub fn legend(l: Layout) -> Rect {
    l.pick(
        rect(24.0, 88.0, 296.0, 392.0),
        rect(12.0, 402.0, 1146.0, 36.0),
    )
}

/// Room before the first floor and after the last one, in the scrolled map.
const END: f32 = 70.0;

/// What of the map is in sight: it scrolls in here.
pub fn view(l: Layout) -> Rect {
    l.pick(
        rect(330.0, 154.0, 920.0, 786.0),
        rect(16.0, 78.0, 1138.0, 304.0),
    )
}

/// From a floor to the next.
fn step(l: Layout) -> f32 {
    l.pick(130.0, 150.0)
}

/// The size of the whole map, and in it the rect the centers of the nodes lie in (their discs and names reach
/// out of it). Floors go bottom to top, or left to right on a phone.
pub fn content(l: Layout, floors: usize) -> (Vec2, Rect) {
    let view = view(l);
    let long = floors.saturating_sub(1) as f32 * step(l);
    if l.compact() {
        let size = Vec2::new(long + 2.0 * END, view.height());
        (size, rect(END, 32.0, long, 240.0))
    } else {
        let size = Vec2::new(view.width(), long + 2.0 * END);
        // Room at the right for the names of the last column.
        (size, rect(40.0, END, 700.0, long))
    }
}

/// How far the map is scrolled when it opens on `floor`: that floor near the start of the view, the way on
/// ahead of it.
pub fn start(l: Layout, floor: usize, floors: usize) -> f32 {
    let (size, area) = content(l, floors);
    let way = floor as f32 * step(l);
    let view = view(l);
    let (at, max) = if l.compact() {
        (area.min.x + way - END, size.x - view.width())
    } else {
        (
            area.max.y - way - (view.height() - END),
            size.y - view.height(),
        )
    };
    at.clamp(0.0, max.max(0.0))
}

/// Where the DetailBox is while it shows something: on a phone it leaves the run chip, the title,
/// the biome's line and the legend in sight.
pub fn detail(l: Layout, on_left: bool) -> Rect {
    detail_box::between(l, on_left, 76.0, legend(l).min.y - 4.0)
}

/// What the challenge says about giving up: the room between Back and the main action.
pub fn hint(l: Layout) -> Rect {
    action_bar::middle(l)
}

/// Every part that stays in place, by name (the DetailBox of a phone floats over them).
pub fn fixed(l: Layout) -> Vec<(&'static str, Rect)> {
    let mut parts = vec![
        ("title", title(l)),
        ("intro", intro(l)),
        ("legend", legend(l)),
        ("hint", hint(l)),
    ];
    if !l.compact() {
        parts.push(("detail", detail(l, false)));
    }
    parts
}

/// The room of the Panel that is for the map itself.
pub fn room(l: Layout) -> Rect {
    panel::inner(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn nothing_fixed_overlaps_and_all_is_in_the_panel() {
        for l in [Layout::Wide, Layout::Compact] {
            let parts = fixed(l);
            for (n, (name, a)) in parts.iter().enumerate() {
                if *name != "hint" {
                    let p = panel::area(l);
                    assert!(p.contains(a.min) && p.contains(a.max), "{l:?} {name}");
                }
                for (other, b) in &parts[n + 1..] {
                    assert!(!overlap(*a, *b), "{l:?}: {name} and {other}");
                }
            }
        }
    }

    #[test]
    fn a_phones_detail_box_leaves_the_fixed_parts_in_sight() {
        let chip = crate::layout::run_bar::bar(Layout::Compact);
        for on_left in [false, true] {
            let d = detail(Layout::Compact, on_left);
            assert!(!overlap(d, chip), "the run chip");
            for (name, r) in fixed(Layout::Compact) {
                assert!(name == "hint" || !overlap(d, r), "{name}");
            }
        }
    }

    #[test]
    fn the_nodes_leave_the_fixed_parts_free() {
        for l in [Layout::Wide, Layout::Compact] {
            let a = view(l);
            assert!(room(l).contains(a.min) && room(l).contains(a.max), "{l:?}");
            for (name, r) in fixed(l) {
                assert!(!overlap(a, r), "{l:?}: the nodes under {name}");
            }
        }
    }
}
