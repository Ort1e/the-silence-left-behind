//! What the stage needs of the screen, so it needs no window library: where each place is drawn.

use super::{Who, Zone};
use crate::target::Pile;
use std::fmt::Debug;
use std::ops::Sub;

/// Where the screen puts the cards. The client's `layout::Places` is the one.
pub trait Spots: Copy + Default + Debug + PartialEq {
    type Rect: Copy + Default + Debug + PartialEq;
    type Point: Copy + Debug + PartialEq + Sub<Output = Self::Point>;

    fn pile_rect(self, p: Pile) -> Self::Rect;
    /// Card `i` of a hand of `n`.
    fn hand_rect(self, i: usize, n: usize) -> Self::Rect;
    /// A zone of a row of `zones`.
    fn zone_rect(self, who: Who, z: Zone, zones: usize) -> Self::Rect;
    /// Where a card being played shows.
    fn played_rect(self, who: Who) -> Self::Rect;
    /// Off the board, on `who`'s side.
    fn outside_rect(self, who: Who) -> Self::Rect;
    /// `who`'s life counter.
    fn life_at(self, who: Who) -> Self::Point;
    /// The middle of the screen.
    fn middle(self) -> Self::Point;
    fn center(r: Self::Rect) -> Self::Point;
    /// A bug's message, for the log.
    fn warn(message: &str);
}
