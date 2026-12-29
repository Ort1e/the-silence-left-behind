//! The event screen's rects (`docs/design/ui/system.md` section 6): the scene over the whole screen, the words at
//! the top, the choices as cards along the bottom.

use crate::layout;
use crate::layout::part::rect;
use crate::layout::{action_bar, sizes};
use bevy::math::{Rect, Vec2};
use presenter::scene as parts;

/// Where the subject stands on the canvas, from its top.
const SUBJECT: f32 = 0.6;

/// The scene's picture, over more than the screen: its subject in the free middle. A page deeper, closer.
pub fn scene(depth: usize) -> Rect {
    let screen = layout::TABLE.screen;
    let w = screen.x * (1.06 + 0.1 * depth as f32);
    let h = w / (parts::CANVAS.0 / parts::CANVAS.1);
    let top = (screen.y * 0.45 - SUBJECT * h).min(0.0);
    rect((screen.x - w) / 2.0, top, w, h)
}

/// The title and the story.
pub fn head() -> Rect {
    rect(260.0, 80.0, 1400.0, 210.0)
}

/// How large the subject stands, and where on the canvas.
pub fn subject() -> (f32, f32) {
    (1.0, parts::GROUND)
}

/// Under the subject, down to the ActionBar: what a screen with no choice cards says and offers.
pub fn foot() -> Rect {
    let picture = scene(0);
    let ground = subject().1 / parts::CANVAS.1;
    let top = picture.min.y + ground * picture.height() + sizes::SPACE_XS;
    let bottom = action_bar::bar().min.y - sizes::SPACE_XS;
    let side = sizes::SPACE_L;
    Rect::new(side, top, layout::TABLE.screen.x - side, bottom)
}

/// Who an ending brings: beside the subject, so that the words keep their room.
pub fn arrival() -> Rect {
    rect(1220.0, 340.0, 360.0, 260.0)
}

/// The room of the cards: above the ActionBar.
fn row() -> Rect {
    let bottom = action_bar::bar().min.y - sizes::SPACE_M;
    let height = 245.0;
    let side = sizes::SPACE_L;
    Rect::new(side, bottom - height, layout::TABLE.screen.x - side, bottom)
}

/// The card of the choice `i` of `count`: in a row.
pub fn choice(i: usize, count: usize) -> Rect {
    let area = row();
    let gap = sizes::SPACE_L;
    let columns = count.max(1);
    let w = ((area.width() - gap * (columns - 1) as f32) / columns as f32).min(560.0);
    let h = area.height();
    let left = area.center().x - (w * columns as f32 + gap * (columns - 1) as f32) / 2.0;
    let at = Vec2::new(left + i as f32 * (w + gap), area.min.y);
    Rect::from_corners(at, at + Vec2::new(w, h))
}

/// What an ending shows, between the words and the ActionBar.
pub fn result() -> Rect {
    let top = head().max.y + sizes::SPACE_S;
    let bottom = action_bar::bar().min.y - sizes::SPACE_S;
    Rect::new(head().min.x, top, head().max.x, bottom)
}

/// The card won, in the spotlight.
pub fn prize() -> Vec2 {
    Vec2::new(300.0, 436.0)
}

/// The bar of a roll, in the middle.
pub fn roll() -> Rect {
    let screen = layout::TABLE.screen;
    let size = Vec2::new(1100.0, 200.0);
    let top = row().max.y - size.y;
    rect((screen.x - size.x) / 2.0, top, size.x, size.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn the_cards_fit_between_the_words_and_the_bar() {
        let screen = Rect::from_corners(Vec2::ZERO, layout::TABLE.screen);
        for count in 2..=4 {
            let cards: Vec<Rect> = (0..count).map(|i| choice(i, count)).collect();
            for (i, a) in cards.iter().enumerate() {
                assert!(screen.contains(a.min) && screen.contains(a.max), "{a:?}");
                assert!(!overlap(*a, head()), "{count}");
                assert!(!overlap(*a, action_bar::bar()), "{count}");
                assert!(cards[i + 1..].iter().all(|b| !overlap(*a, *b)));
            }
        }
    }

    #[test]
    fn who_arrives_covers_no_words() {
        for words in [head(), foot()] {
            assert!(!overlap(arrival(), words), "{words:?}");
        }
    }

    #[test]
    fn the_scene_covers_the_top_and_both_sides() {
        for depth in 0..3 {
            let s = scene(depth);
            assert!(s.min.x <= 0.0 && s.min.y <= 0.0 && s.max.x >= layout::TABLE.screen.x);
        }
    }
}
