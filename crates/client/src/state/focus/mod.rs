//! Where a controller's focus goes: only geometry, over the boxes of what can be clicked.

mod start;
#[cfg(test)]
mod tests;

pub use start::Context;

use bevy::math::{Rect, Vec2};

/// A direction of the pad or of the stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    fn way(self) -> Vec2 {
        match self {
            Dir::Up => Vec2::NEG_Y,
            Dir::Down => Vec2::Y,
            Dir::Left => Vec2::NEG_X,
            Dir::Right => Vec2::X,
        }
    }
}

/// Centers closer than this along an axis are level: neither is that way from the other.
const LEVEL: f32 = 4.0;
/// Two boxes that share this much of the smaller one along an axis are side by side across it.
const SIDE_BY_SIDE: f32 = 0.6;

/// How bad `to` is as the next box from `from` this way; `None` if it isn't that way.
fn score(from: Rect, to: Rect, dir: Dir) -> Option<f32> {
    let way = dir.way();
    let across = way.perp().abs();
    let delta = to.center() - from.center();
    let along = delta.dot(way);
    if along < LEVEL {
        return None;
    }
    // The room between the two boxes, ahead and sideways: nothing when they face each other.
    let reach = (from.half_size() + to.half_size()).dot(way.abs());
    let ahead = (along - reach).max(0.0);
    let aside = delta.dot(across).abs();
    // Beside it more than ahead, and mostly side by side: level too. Cards of a hand sit a little
    // higher or lower than each other, the focused one above all.
    let size = from.half_size().min(to.half_size()).dot(way.abs()) * 2.0;
    if aside > along && reach - along > SIDE_BY_SIDE * size {
        return None;
    }
    let apart = (aside - (from.half_size() + to.half_size()).dot(across)).max(0.0);
    Some(ahead + 0.2 * along + 3.0 * apart + 0.4 * aside)
}

/// The box to go to from `from` in this direction, among `boxes`.
pub fn next(from: Rect, boxes: &[Rect], dir: Dir) -> Option<usize> {
    let scored = boxes.iter().enumerate();
    let scored = scored.filter_map(|(i, &b)| score(from, b, dir).map(|s| (i, s)));
    scored.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
}

/// The box whose center is the closest to `at`.
pub fn nearest(at: Vec2, boxes: impl IntoIterator<Item = (usize, Rect)>) -> Option<usize> {
    let far = |r: &Rect| r.center().distance_squared(at);
    let found = boxes.into_iter();
    let found = found.min_by(|a, b| far(&a.1).total_cmp(&far(&b.1)));
    found.map(|(i, _)| i)
}

/// Boxes whose centers are this close in height are on one row.
const ROW: f32 = 24.0;

/// The first box in reading order: the leftmost of the highest row.
pub fn first(boxes: impl IntoIterator<Item = (usize, Rect)>) -> Option<usize> {
    let boxes: Vec<(usize, Rect)> = boxes.into_iter().collect();
    let top = boxes
        .iter()
        .map(|b| b.1.center().y)
        .min_by(f32::total_cmp)?;
    let row = boxes.iter().filter(|b| b.1.center().y < top + ROW);
    let found = row.min_by(|a, b| a.1.center().x.total_cmp(&b.1.center().x));
    found.map(|b| b.0)
}
