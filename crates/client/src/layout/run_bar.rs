//! The RunBar, on every run screen: what the run is at (life, floor, relics, powers) on the left, and
//! the buttons of the run (Deck, Log, Help, Menu) on the right. In a fight the enemy's name and life take the place of relics and powers.

use crate::layout::part::rect;
use crate::layout::sizes;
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

/// A button of the run, on the right.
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
    pub fn shown() -> &'static [Action] {
        &Action::ALL
    }
}

const BUTTON_W: f32 = 221.0;
const BUTTON_STEP: f32 = 230.0;
/// Widths of the bar's figures: life, floor, shards, relics, powers.
const INFO_W: [f32; 5] = [170.0, 236.0, 110.0, 170.0, 160.0];

/// The whole bar: `0,0 1920x64`.
pub fn bar() -> Rect {
    rect(0.0, 0.0, 1920.0, sizes::TOP_BAR)
}

/// The figures shown, in order.
pub fn infos(fight: bool) -> &'static [Info] {
    if fight {
        &[Info::Life, Info::Floor, Info::Enemy]
    } else {
        &[
            Info::Life,
            Info::Floor,
            Info::Shards,
            Info::Relics,
            Info::Powers,
        ]
    }
}

/// Where a figure is: side by side from x 24 (the enemy takes the last three).
pub fn info(i: Info) -> Rect {
    {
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
}

/// Where a button is: 221x54 from x 960 to 48 from the right.
pub fn action(a: Action) -> Option<Rect> {
    {
        let n = Action::ALL.iter().position(|&x| x == a)? as f32;
        let right = 1920.0 - sizes::SPACE_XL;
        let x = right - BUTTON_W - (3.0 - n) * BUTTON_STEP;
        Some(rect(x, 5.0, BUTTON_W, 54.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;
    use bevy::math::Vec2;

    #[test]
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(bar(), rect(0.0, 0.0, 1920.0, 64.0));
        assert_eq!(action(Action::Deck), Some(rect(961.0, 5.0, 221.0, 54.0)));
        assert_eq!(action(Action::Menu), Some(rect(1651.0, 5.0, 221.0, 54.0)));
    }

    #[test]
    fn nothing_overlaps_inside() {
        for fight in [false, true] {
            let mut parts: Vec<Rect> = infos(fight).iter().map(|&i| info(i)).collect();
            parts.extend(Action::shown().iter().filter_map(|&a| action(a)));
            let screen = Rect::from_corners(Vec2::ZERO, crate::layout::TABLE.screen);
            for (n, a) in parts.iter().enumerate() {
                assert!(screen.contains(a.min) && screen.contains(a.max), "{a:?}");
                for b in &parts[n + 1..] {
                    assert!(!overlap(*a, *b), "fight {fight}: {a:?} {b:?}");
                }
            }
        }
    }
}
