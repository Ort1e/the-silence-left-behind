//! The book: the one book that every book of the shelf is drawn as. The two-page
//! spread and its spine, the content table the book opens on, and the page turn between pages — the leaving page
//! swings to the spine while the new one settles in. Drawn in code only: the book takes no picture asset (the
//! graphics stay open-sourced and human-made, `docs/DECISIONS.md`).

use crate::layout::{self, sizes};
use crate::look::books::{self, Volume};
use crate::look::icons::Icons;
use crate::look::theme;
use crate::place;
use crate::screens::frame;
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use presenter::BookLocation;

mod contents;
mod controls;
mod turn;

pub use contents::{Row, contents};
pub use controls::{scrollable, viewport};
pub(crate) use turn::Moving;
pub use turn::plugin;
#[cfg(test)]
pub(crate) use turn::{Kind, Turn, pose};

/// The root of an open book on screen.
#[derive(Component)]
pub struct Book;

/// A `layout::book` rect as a child of the spread's root: an absolute child sits at the root's padding box,
/// so the cover's rim and the root's border are taken off.
fn in_book(r: Rect) -> Rect {
    let o = layout::book::SPREAD.min - Vec2::splat(layout::book::COVER - theme::EDGE);
    Rect::new(r.min.x - o.x, r.min.y - o.y, r.max.x - o.x, r.max.y - o.y)
}

/// A part of an open book, for the book's own screen to fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Over the book: its title, counts and hints.
    Head,
    /// The right page of the first spread.
    Contents,
    /// The odd page of an entry.
    Left(usize),
    /// The even page of an entry.
    Right(usize),
}

/// The whole book screen: the ActionBar, and the closed cover or the open spread with its footers. `fill` draws
/// what is this book's own, part by part.
pub fn draw(
    c: &mut ChildSpawnerCommands,
    (f, icons): (&Fight, &Icons),
    title: &str,
    fill: impl Fn(&mut ChildSpawnerCommands, Part),
) {
    let Some(book) = f.open_book() else { return };
    let to = |at| Target::Screen(book.volume.go(at));
    // No Panel: the book lies in the light of the room it was taken from (`look::backdrop`).
    frame::bar_strip(c);
    let (close, contents) = (to(BookLocation::Cover), to(BookLocation::Contents));
    controls::action_bar(c, f, icons, close, contents);
    let (left, right) = match book.at {
        BookLocation::Cover => {
            husk(c, book.volume);
            return cover(c, icons, (book.volume, title), contents);
        }
        BookLocation::Contents => (None, Part::Contents),
        BookLocation::Page(i) => (Some(Part::Left(i)), Part::Right(i)),
    };
    fill(c, Part::Head);
    let turn = |forward| book.turned(forward).map(to);
    let numbers = book.at.numbers();
    spread(c, book.volume, (Book, Moving::Spread), |c| {
        page(c, layout::book::left_page(), Moving::LeftSide).with_children(|c| {
            if let Some(part) = left {
                fill(c, part);
            }
            controls::footer(c, icons, numbers.0, true, turn(false));
        });
        page(c, layout::book::right_page(), Moving::Still).with_children(|c| {
            fill(c, right);
            controls::footer(c, icons, numbers.1, false, turn(true));
        });
    });
}

/// The title over an open book.
pub fn title(c: &mut ChildSpawnerCommands, words: &str) {
    c.spawn(theme::text(words, theme::SCREEN, theme::PAGE_HEAD));
}

/// The open book with blank pages, drawn under its cover only while it closes (`turn`).
fn husk(c: &mut ChildSpawnerCommands, volume: Volume) {
    spread(c, volume, (Moving::Husk, Visibility::Hidden), |c| {
        page(c, layout::book::left_page(), Moving::LeftSide);
        page(c, layout::book::right_page(), Moving::Still);
    });
}

/// The open book: on each side its board and the leaves under the page, the spine between them, the pages `fill`
/// draws, and over them the leaf that a turn moves.
fn spread(
    c: &mut ChildSpawnerCommands,
    volume: Volume,
    root: impl Bundle,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let look = volume.look();
    c.spawn((
        root,
        Node {
            // Kept for its width: `in_book` counts it.
            border: px(theme::EDGE).all(),
            ..place(layout::book::SPREAD.inflate(layout::book::COVER))
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let (left, right) = (layout::book::left_page(), layout::book::right_page());
        side(c, (volume, true), left, Moving::LeftSide);
        side(c, (volume, false), right, Moving::Still);
        c.spawn((
            place(in_book(layout::book::spine())),
            BackgroundColor(look.shade),
            Pickable::IGNORE,
        ));
        fill(c);
        for part in [Moving::Veil, Moving::Leaf] {
            c.spawn((
                part,
                Node {
                    border: px(theme::EDGE).all(),
                    border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                    ..place(in_book(right))
                },
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
        }
    });
}

/// A side of the open book, under its page: the leather board, and two more leaves, each a little further out.
fn side(c: &mut ChildSpawnerCommands, (volume, left): (Volume, bool), page: Rect, part: Moving) {
    let look = volume.look();
    let radius = px(theme::RADIUS_PANEL + layout::book::COVER);
    let shadow = Color::BLACK.with_alpha(0.5);
    c.spawn((
        part,
        Node {
            border_radius: if left {
                BorderRadius::left(radius)
            } else {
                BorderRadius::right(radius)
            },
            ..place(in_book(layout::book::board(left)))
        },
        BackgroundColor(look.leather),
        BoxShadow::new(shadow, px(0.0), px(10.0), px(2.0), px(24.0)),
        Pickable::IGNORE,
    ));
    let out = if left { -1.0 } else { 1.0 } * layout::book::LEAVES;
    for k in [1.0, 0.5] {
        let off = Vec2::X * out * k;
        c.spawn((
            part,
            Node {
                border: px(1.0).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                ..place(in_book(Rect::from_corners(page.min + off, page.max + off)))
            },
            BackgroundColor(theme::PAGE_SHADE),
            BorderColor::all(theme::PAGE_EDGE),
            Pickable::IGNORE,
        ));
    }
}

/// The closed book: leather, a groove along its spine with the bands of the shelf, a gilt frame, its title, and
/// an arrow to the contents.
fn cover(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    (volume, title): (Volume, &str),
    next: Target,
) {
    let look = volume.look();
    let groove = layout::book::GROOVE;
    c.spawn((
        Book,
        Moving::Cover,
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::new(px(groove + 48.0), px(48.0), px(48.0), px(40.0)),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::right(px(theme::RADIUS_PANEL * 2.0)),
            ..place(layout::book::cover())
        },
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::px(look.shade, 0.0),
            ColorStop::px(look.leather, groove * 0.45),
            ColorStop::px(look.shade, groove),
            ColorStop::px(look.leather, groove + 12.0),
            ColorStop::percent(look.leather, 80.0),
            ColorStop::percent(look.shade.mix(&look.leather, 0.5), 100.0),
        ])),
        BorderColor::all(look.shade),
        BoxShadow::new(
            Color::BLACK.with_alpha(0.55),
            px(0.0),
            px(12.0),
            px(4.0),
            px(32.0),
        ),
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        for &at in look.bands {
            books::band(c, at, px(groove));
        }
        // Two gilt lines around the board, one thick and one thin.
        for (inset, line, alpha) in [(22.0, 3.0, 0.8), (32.0, 1.0, 0.55)] {
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(groove + inset),
                    right: px(inset),
                    top: px(inset),
                    bottom: px(inset),
                    border: px(line).all(),
                    border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
                    ..default()
                },
                BorderColor::all(books::GILT.with_alpha(alpha)),
                Pickable::IGNORE,
            ));
        }
        // What is written on it waits for the cover to have its shape (`turn`).
        let face = Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            ..default()
        };
        c.spawn((Moving::Face, face, Pickable::IGNORE))
            .with_children(|c| {
                let middle = Node {
                    flex_grow: 1.0,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                };
                c.spawn((middle, Pickable::IGNORE))
                    .with_child(theme::centered(title, theme::LOGO, books::TITLE));
                controls::footer(c, icons, None, false, Some(next));
            });
    });
}

/// A page of the spread, darker where it turns down into the spine; its content in a column.
fn page<'a>(c: &'a mut ChildSpawnerCommands, r: Rect, part: Moving) -> EntityCommands<'a> {
    c.spawn((
        part,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            padding: px(layout::book::PAGE_PAD).all(),
            overflow: Overflow::clip(),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
            ..place(in_book(r))
        },
        paper(r.center().x < layout::book::spine().center().x),
        BorderColor::all(theme::PAGE_EDGE),
        Pickable::IGNORE,
    ))
}

/// The paper of a page, its shade on the side of the spine.
fn paper(left: bool) -> BackgroundGradient {
    let stops = vec![
        ColorStop::percent(theme::PAGE_SHADE, 0.0),
        ColorStop::percent(theme::PAGE, 9.0),
        ColorStop::percent(theme::PAGE, 100.0),
    ];
    BackgroundGradient::from(if left {
        LinearGradient::to_left(stops)
    } else {
        LinearGradient::to_right(stops)
    })
}
