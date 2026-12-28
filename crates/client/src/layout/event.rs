//! The event screen's rects (`docs/design/ui/system.md` section 6): the scene over the whole screen, the words at
//! the top, the choices as cards along the bottom.

use crate::layout::part::rect;
use crate::layout::{Layout, action_bar, sizes};
use bevy::math::{Rect, Vec2};
use presenter::scene as parts;

/// Where the subject stands on the canvas, from its top.
const SUBJECT: f32 = 0.6;

/// The scene's picture, over more than the screen: its subject in the free middle. A page deeper, closer.
pub fn scene(l: Layout, depth: usize) -> Rect {
    let screen = l.screen();
    let w = screen.x * (1.06 + 0.1 * depth as f32);
    let h = w / (parts::CANVAS.0 / parts::CANVAS.1);
    let top = (screen.y * l.pick(0.45, 0.4) - SUBJECT * h).min(0.0);
    rect((screen.x - w) / 2.0, top, w, h)
}

/// The title and the story.
pub fn head(l: Layout) -> Rect {
    l.pick(
        rect(260.0, 80.0, 1400.0, 210.0),
        rect(318.0, 4.0, 776.0, 165.0),
    )
}

/// How large the subject stands, and where on the canvas: smaller and higher on a phone, whose cards are tall.
pub fn subject(l: Layout) -> (f32, f32) {
    l.pick((1.0, parts::GROUND), (0.72, 715.0))
}

/// Under the subject, down to the ActionBar: what a screen with no choice cards says and offers.
pub fn foot(l: Layout) -> Rect {
    let picture = scene(l, 0);
    let ground = subject(l).1 / parts::CANVAS.1;
    let top = picture.min.y + ground * picture.height() + sizes::SPACE_XS;
    let bottom = action_bar::bar(l).min.y - sizes::SPACE_XS;
    let side = l.pick(sizes::SPACE_L, 10.0);
    Rect::new(side, top, l.screen().x - side, bottom)
}

/// The room of the cards: above the ActionBar.
fn row(l: Layout, count: usize) -> Rect {
    let bottom = action_bar::bar(l).min.y - l.pick(sizes::SPACE_M, sizes::SPACE_XS);
    let height = match (l, count) {
        (Layout::Wide, _) => 245.0,
        (Layout::Compact, 4) => 290.0,
        (Layout::Compact, _) => 185.0,
    };
    let side = l.pick(sizes::SPACE_L, 10.0);
    Rect::new(side, bottom - height, l.screen().x - side, bottom)
}

/// The card of the choice `i` of `count`: in a row; on a phone, four make two rows of two.
pub fn choice(l: Layout, i: usize, count: usize) -> Rect {
    let area = row(l, count);
    let gap = l.pick(sizes::SPACE_L, sizes::SPACE_S);
    let (columns, rows) = match l.compact() && count == 4 {
        true => (2, 2),
        false => (count.max(1), 1),
    };
    let widest = match rows {
        2 => area.width(),
        _ => l.pick(560.0, 420.0),
    };
    let w = ((area.width() - gap * (columns - 1) as f32) / columns as f32).min(widest);
    let h = (area.height() - gap * (rows - 1) as f32) / rows as f32;
    let left = area.center().x - (w * columns as f32 + gap * (columns - 1) as f32) / 2.0;
    let cell = Vec2::new((i % columns) as f32, (i / columns) as f32);
    let at = Vec2::new(left, area.min.y) + cell * Vec2::new(w + gap, h + gap);
    Rect::from_corners(at, at + Vec2::new(w, h))
}

/// What an ending shows, between the words and the ActionBar.
pub fn result(l: Layout) -> Rect {
    let top = head(l).max.y + sizes::SPACE_S;
    let bottom = action_bar::bar(l).min.y - sizes::SPACE_S;
    Rect::new(head(l).min.x, top, head(l).max.x, bottom)
}

/// The card won, in the spotlight.
pub fn prize(l: Layout) -> Vec2 {
    l.pick(Vec2::new(300.0, 436.0), Vec2::new(150.0, 218.0))
}

/// The bar of a roll, in the middle.
pub fn roll(l: Layout) -> Rect {
    let screen = l.screen();
    let size = l.pick(Vec2::new(1100.0, 200.0), Vec2::new(900.0, 180.0));
    let top = row(l, 2).max.y - size.y;
    rect((screen.x - size.x) / 2.0, top, size.x, size.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn the_cards_fit_between_the_words_and_the_bar() {
        for l in [Layout::Wide, Layout::Compact] {
            let screen = Rect::from_corners(Vec2::ZERO, l.screen());
            for count in 2..=4 {
                let cards: Vec<Rect> = (0..count).map(|i| choice(l, i, count)).collect();
                for (i, a) in cards.iter().enumerate() {
                    assert!(
                        screen.contains(a.min) && screen.contains(a.max),
                        "{l:?} {a:?}"
                    );
                    assert!(!overlap(*a, head(l)), "{l:?} {count}");
                    assert!(!overlap(*a, action_bar::bar(l)), "{l:?} {count}");
                    assert!(cards[i + 1..].iter().all(|b| !overlap(*a, *b)));
                }
            }
        }
    }

    #[test]
    fn the_scene_covers_the_top_and_both_sides() {
        for l in [Layout::Wide, Layout::Compact] {
            for depth in 0..3 {
                let s = scene(l, depth);
                assert!(s.min.x <= 0.0 && s.min.y <= 0.0 && s.max.x >= l.screen().x);
            }
        }
    }
}
