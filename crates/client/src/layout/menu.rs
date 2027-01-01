//! Where the parts of the start menu sit.

use crate::look::books::Volume;
use bevy::math::{Rect, Vec2};

/// A column of buttons as wide as each other, in the middle: the confirm screens (reset, records,
/// the tutorial offer) keep their buttons here.
pub(crate) const BUTTONS: Rect = Rect {
    min: Vec2::new(560.0, 320.0),
    max: Vec2::new(1360.0, 960.0),
};
/// Where the column of a confirm screen's buttons is.
pub fn area() -> Rect {
    BUTTONS
}

/// The start menu's own buttons, in a column on the left.
pub(crate) const COLUMN: Rect = Rect {
    min: Vec2::new(120.0, 320.0),
    max: Vec2::new(720.0, 940.0),
};
/// Where the start menu's column of buttons is.
pub fn left_column() -> Rect {
    COLUMN
}

/// The shelf of books: the right of the menu, across from the buttons.
pub(crate) const BOOKSHELF: Rect = Rect {
    min: Vec2::new(940.0, 410.0),
    max: Vec2::new(1800.0, 930.0),
};
/// Where the start menu's bookshelf stands.
pub fn bookshelf_at() -> Rect {
    BOOKSHELF
}

pub(crate) const INTRO: Rect = Rect {
    min: Vec2::new(160.0, 256.0),
    max: Vec2::new(1760.0, 296.0),
};

/// The thickness of the shelf's boards: the plank under the books, the top and the sides.
pub(crate) const PLANK: f32 = 22.0;
/// Between two spines.
pub(crate) const SPINE_GAP: f32 = 10.0;
/// How far a pointed spine rises out of the row.
pub(crate) const SPINE_RISE: f32 = 22.0;

/// The room for a book inside the shelf: between the top board and the plank.
pub fn book_room() -> f32 {
    BOOKSHELF.height() - 2.0 * PLANK
}

/// Where a book's spine stands, the whole row centered: where it leaves the shelf from.
pub fn spine(book: Volume) -> Rect {
    let wide = |v: Volume| v.look().spine.x;
    let gaps = SPINE_GAP * (Volume::ALL.len() - 1) as f32;
    let row: f32 = Volume::ALL.map(wide).iter().sum::<f32>() + gaps;
    let before = Volume::ALL.into_iter().take_while(|&v| v != book);
    let left = BOOKSHELF.center().x - row / 2.0 + before.map(|v| wide(v) + SPINE_GAP).sum::<f32>();
    let foot = BOOKSHELF.max.y - PLANK;
    let size = book.look().spine;
    Rect::new(left, foot - size.y, left + size.x, foot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_books_fit_the_shelf_even_risen() {
        let books = Volume::ALL.map(|v| v.look().spine);
        let wide: f32 = books.iter().map(|b| b.x + SPINE_GAP).sum();
        assert!(wide < BOOKSHELF.width() - 2.0 * PLANK, "{wide}");
        for b in books {
            assert!(b.x < b.y, "spine out: {b:?}");
            assert!(b.y + SPINE_RISE < book_room(), "under the top board: {b:?}");
        }
    }

    #[test]
    fn the_shelf_leaves_the_buttons_and_the_intro_alone() {
        let (shelf, buttons) = (bookshelf_at(), left_column());
        assert!(shelf.min.x > buttons.max.x && shelf.min.y > INTRO.max.y);
    }
}
