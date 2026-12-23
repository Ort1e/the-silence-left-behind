//! The RunBar, on every run screen: what the run is at (life, floor, relics, powers) on the left, and
//! the buttons of the run (Deck, Log, Help, Menu) on the right. On the phone it shrinks to a chip (life,
//! floor) and Menu. In a fight the enemy's name and life take the place of relics and powers.

use crate::layout::part::rect;
use crate::layout::{Layout, sizes};
use bevy::math::Rect;

/// A figure of the run, on the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Info {
    Life,
    Floor,
    /// Memory shards held.
    Shards,
    Relics,
    Powers,
    /// In a fight: the enemy's name and life.
    Enemy,
}

/// A button of the run, on the right; the phone has only Menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Deck,
    Log,
    Help,
    Menu,
}

impl Action {
    pub const ALL: [Action; 4] = [Action::Deck, Action::Log, Action::Help, Action::Menu];

    /// Those the frame shows.
    pub fn shown(l: Layout) -> &'static [Action] {
        l.pick(&Action::ALL, &[Action::Menu])
    }
}

const BUTTON_W: f32 = 221.0;
const BUTTON_STEP: f32 = 230.0;
/// Widths of the wide bar's figures: life, floor, shards, relics, powers.
const INFO_W: [f32; 5] = [170.0, 236.0, 110.0, 170.0, 160.0];

/// The whole bar: `0,0 1920x64` wide; on the phone the chip.
pub fn bar(l: Layout) -> Rect {
    match l {
        Layout::Wide => rect(0.0, 0.0, 1920.0, sizes::TOP_BAR),
        Layout::Compact => chip(),
    }
}

/// The phone's chip of life and floor.
fn chip() -> Rect {
    rect(10.0, 10.0, 300.0, sizes::CHIP)
}

/// The figures shown, in order.
pub fn infos(l: Layout, fight: bool) -> &'static [Info] {
    match (l, fight) {
        (Layout::Wide, false) => &[
            Info::Life,
            Info::Floor,
            Info::Shards,
            Info::Relics,
            Info::Powers,
        ],
        (Layout::Wide, true) => &[Info::Life, Info::Floor, Info::Enemy],
        (Layout::Compact, false) => &[Info::Life, Info::Floor, Info::Shards],
        (Layout::Compact, true) => &[Info::Life, Info::Floor, Info::Enemy],
    }
}

/// Where a figure is: side by side from x 24 wide (the enemy takes the last three); in the chip on the
/// phone, the enemy in a chip of its own in the middle.
pub fn info(l: Layout, i: Info) -> Rect {
    match l {
        Layout::Wide => {
            let (n, span) = match i {
                Info::Life => (0, 1),
                Info::Floor => (1, 1),
                Info::Shards => (2, 1),
                Info::Relics => (3, 1),
                Info::Powers => (4, 1),
                Info::Enemy => (2, 3),
            };
            let before: f32 = INFO_W[..n].iter().map(|w| w + sizes::SPACE_M).sum();
            let width: f32 = INFO_W[n..n + span].iter().sum();
            let width = width + (span - 1) as f32 * sizes::SPACE_M;
            rect(sizes::SPACE_L + before, 5.0, width, 54.0)
        }
        Layout::Compact => {
            let c = chip();
            let third = c.width() / 3.0;
            let slot = |n: f32| rect(c.min.x + n * third, c.min.y, third, c.height());
            match i {
                Info::Life | Info::Relics | Info::Powers => slot(0.0),
                Info::Floor => slot(1.0),
                Info::Shards => slot(2.0),
                Info::Enemy => rect(1170.0 / 2.0 - 230.0, 2.0, 460.0, 40.0),
            }
        }
    }
}

/// Where a button is: 221x54 from x 960 to 48 from the right; the phone's Menu in the top-right corner.
pub fn action(l: Layout, a: Action) -> Option<Rect> {
    match l {
        Layout::Wide => {
            let n = Action::ALL.iter().position(|&x| x == a)? as f32;
            let right = 1920.0 - sizes::SPACE_XL;
            let x = right - BUTTON_W - (3.0 - n) * BUTTON_STEP;
            Some(rect(x, 5.0, BUTTON_W, 54.0))
        }
        // The spec's 44x35 is lower than a finger: 44x44.
        Layout::Compact => (a == Action::Menu).then(|| rect(1116.0, 10.0, 44.0, sizes::TOUCH_MIN)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;
    use bevy::math::Vec2;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(bar(Layout::Wide), rect(0.0, 0.0, 1920.0, 64.0));
        assert_eq!(bar(Layout::Compact), rect(10.0, 10.0, 300.0, 40.0));
        assert_eq!(
            action(Layout::Wide, Action::Deck),
            Some(rect(961.0, 5.0, 221.0, 54.0))
        );
        assert_eq!(
            action(Layout::Wide, Action::Menu),
            Some(rect(1651.0, 5.0, 221.0, 54.0))
        );
        assert_eq!(
            action(Layout::Compact, Action::Menu),
            Some(rect(1116.0, 10.0, 44.0, 44.0))
        );
        assert_eq!(action(Layout::Compact, Action::Deck), None);
    }

    #[test]
    fn nothing_overlaps_inside() {
        for l in [Layout::Wide, Layout::Compact] {
            for fight in [false, true] {
                let mut parts: Vec<Rect> = infos(l, fight).iter().map(|&i| info(l, i)).collect();
                parts.extend(Action::shown(l).iter().filter_map(|&a| action(l, a)));
                let screen = Rect::from_corners(Vec2::ZERO, l.screen());
                for (n, a) in parts.iter().enumerate() {
                    assert!(
                        screen.contains(a.min) && screen.contains(a.max),
                        "{l:?} {a:?}"
                    );
                    for b in &parts[n + 1..] {
                        assert!(!overlap(*a, *b), "{l:?} fight {fight}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}
