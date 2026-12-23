//! Where the parts of the map screen sit, in each frame: the Panel's content between the bars.

use crate::layout::part::rect;
use crate::layout::{Layout, action_bar, detail_box, panel};
use bevy::math::Rect;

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
        rect(24.0, 88.0, 296.0, 340.0),
        rect(12.0, 402.0, 1146.0, 36.0),
    )
}

/// The centers of the nodes lie in it (their discs and names reach out of it).
pub fn area(l: Layout) -> Rect {
    l.pick(
        rect(340.0, 210.0, 760.0, 690.0),
        rect(16.0, 100.0, 1138.0, 244.0),
    )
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
            let a = area(l);
            assert!(room(l).contains(a.min) && room(l).contains(a.max), "{l:?}");
            for (name, r) in fixed(l) {
                assert!(!overlap(a, r), "{l:?}: the nodes under {name}");
            }
        }
    }
}
