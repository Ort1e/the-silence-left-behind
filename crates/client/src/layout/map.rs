//! Where the parts of the map screen sit: the Panel's content between the bars.

use crate::layout::part::rect;
use crate::layout::{action_bar, detail_box, panel};
use bevy::math::{Rect, Vec2};

/// The title, over the nodes.
pub fn title() -> Rect {
    rect(340.0, 72.0, 760.0, 40.0)
}

/// The Doctrine's line (or the biome's), under the title.
pub fn intro() -> Rect {
    rect(340.0, 112.0, 760.0, 34.0)
}

/// What the nodes mean: a column at the left of the Panel.
pub fn legend() -> Rect {
    rect(24.0, 88.0, 296.0, 392.0)
}

/// Room before the first floor and after the last one, in the scrolled map.
const END: f32 = 70.0;

/// What of the map is in sight: it scrolls in here.
pub fn view() -> Rect {
    rect(330.0, 154.0, 920.0, 786.0)
}

/// From a floor to the next.
fn step() -> f32 {
    130.0
}

/// The size of the whole map, and in it the rect the centers of the nodes lie in (their discs and names reach
/// out of it). Floors go bottom to top.
pub fn content(floors: usize) -> (Vec2, Rect) {
    let view = view();
    let long = floors.saturating_sub(1) as f32 * step();
    {
        let size = Vec2::new(view.width(), long + 2.0 * END);
        // Room at the right for the names of the last column.
        (size, rect(40.0, END, 700.0, long))
    }
}

/// How far the map is scrolled when it opens on `floor`: that floor near the start of the view, the way on
/// ahead of it.
pub fn start(floor: usize, floors: usize) -> f32 {
    let (size, area) = content(floors);
    let way = floor as f32 * step();
    let view = view();
    let (at, max) = {
        (
            area.max.y - way - (view.height() - END),
            size.y - view.height(),
        )
    };
    at.clamp(0.0, max.max(0.0))
}

/// What the challenge says about giving up: the room between Back and the main action.
pub fn hint() -> Rect {
    action_bar::middle()
}

/// Every part that stays in place, by name.
pub fn fixed() -> Vec<(&'static str, Rect)> {
    let mut parts = vec![
        ("title", title()),
        ("intro", intro()),
        ("legend", legend()),
        ("hint", hint()),
    ];
    parts.push(("detail", detail_box::area()));
    parts
}

/// The room of the Panel that is for the map itself.
pub fn room() -> Rect {
    panel::inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn nothing_fixed_overlaps_and_all_is_in_the_panel() {
        let parts = fixed();
        for (n, (name, a)) in parts.iter().enumerate() {
            if *name != "hint" {
                let p = panel::area();
                assert!(p.contains(a.min) && p.contains(a.max), "{name}");
            }
            for (other, b) in &parts[n + 1..] {
                assert!(!overlap(*a, *b), "{name} and {other}");
            }
        }
    }

    #[test]
    fn the_nodes_leave_the_fixed_parts_free() {
        let a = view();
        assert!(room().contains(a.min) && room().contains(a.max),);
        for (name, r) in fixed() {
            assert!(!overlap(a, r), "the nodes under {name}");
        }
    }
}
