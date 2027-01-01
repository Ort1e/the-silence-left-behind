//! The book (collection and gear screens): the page turn, and its instant form under reduced motion.

use super::{app, fight, test_content};
use crate::layout::book as lb;
use crate::look::books::Volume;
use crate::screens::book::{Kind, Moving, Turn, pose};
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, Target};
use crate::tests::kit::go;
use bevy::prelude::*;
use presenter::BookLocation;

/// Opens the collection on its first page, then turns to the second.
fn turned_page(reduced: bool) -> App {
    let mut f = Fight::open(test_content().clone(), false).instant();
    f.session.set_reduced_motion(reduced);
    let mut app = app(f);
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
    // Let the watch system record the first page.
    app.update();
    // A page open, the table's buttons are gone: the page turns by key.
    fight(&mut app).key(Key::Newer);
    app
}

#[test]
fn a_page_turn_plays_when_motion_is_not_reduced() {
    let mut app = turned_page(false);
    app.update();
    let turn = app.world().resource::<Turn>();
    assert_eq!(
        turn.playing(),
        Some(Kind::Page { forward: true }),
        "the page turn starts"
    );
}

#[test]
fn with_reduced_motion_the_page_is_there_at_once() {
    let mut app = turned_page(true);
    app.update();
    let turn = app.world().resource::<Turn>();
    assert_eq!(turn.playing(), None, "no page turn under reduced motion");
}

/// Left and right walk the physical spreads, including the cover and the blank contents page.
#[test]
fn left_and_right_walk_cover_contents_and_entries() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    let key = |app: &mut App, key| {
        fight(app).key(key);
        app.update();
    };
    go(&mut app, Go::Nav(NavGo::Collection));
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Cover
    );
    key(&mut app, Key::Older);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Cover,
        "left on the cover does nothing"
    );
    key(&mut app, Key::Newer);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    key(&mut app, Key::Newer);
    assert_eq!(fight(&mut app).session.pages.collection_page(), Some(0));
    key(&mut app, Key::Older);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    key(&mut app, Key::Older);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Cover
    );

    go(&mut app, Go::Nav(NavGo::Back));
    go(&mut app, Go::Nav(NavGo::Binder));
    key(&mut app, Key::Newer);
    assert_eq!(
        fight(&mut app).session.pages.binder_location(),
        BookLocation::Contents
    );
    key(&mut app, Key::Newer);
    assert_eq!(fight(&mut app).session.pages.binder_page(), Some(0));
    key(&mut app, Key::Older);
    assert_eq!(
        fight(&mut app).session.pages.binder_location(),
        BookLocation::Contents
    );

    assert_eq!(BookLocation::Contents.numbers(), (Some(1), Some(2)));
    assert_eq!(BookLocation::Page(0).numbers(), (Some(3), Some(4)));
    assert_eq!(BookLocation::Page(1).numbers(), (Some(5), Some(6)));
}

/// A new app on the start menu, drawn once.
fn menu(reduced: bool) -> App {
    let mut f = Fight::open(test_content().clone(), false).instant();
    f.session.set_reduced_motion(reduced);
    let mut app = app(f);
    app.update();
    app
}

fn playing(app: &App) -> Option<Kind> {
    app.world().resource::<Turn>().playing()
}

/// Every book of the shelf slides out on its cover, opens, turns and closes, by its own keys and buttons.
#[test]
fn every_book_is_taken_opened_turned_and_closed() {
    for volume in Volume::ALL {
        let mut app = menu(false);
        let step = |app: &mut App, want: Kind, to: BookLocation| {
            app.update();
            assert_eq!(playing(app), Some(want), "{volume:?}");
            let book = fight(app).open_book().expect("a book");
            assert_eq!((book.volume, book.at), (volume, to));
        };
        fight(&mut app).click(Target::Screen(Go::Nav(volume.take())));
        step(&mut app, Kind::Take(volume), BookLocation::Cover);
        fight(&mut app).key(Key::Newer);
        step(&mut app, Kind::Open(volume), BookLocation::Contents);
        fight(&mut app).key(Key::Newer);
        step(
            &mut app,
            Kind::Page { forward: true },
            BookLocation::Page(0),
        );
        assert!(fight(&mut app).chosen(volume.go(BookLocation::Page(0))));
        fight(&mut app).key(Key::Older);
        step(
            &mut app,
            Kind::Page { forward: false },
            BookLocation::Contents,
        );
        fight(&mut app).click(Target::Screen(volume.go(BookLocation::Cover)));
        step(&mut app, Kind::Close(volume), BookLocation::Cover);
        assert!(fight(&mut app).chosen(volume.go(BookLocation::Cover)));
    }
}

/// Put back open, a book is taken from the shelf closed.
#[test]
fn the_shelf_gives_a_book_on_its_cover() {
    for volume in Volume::ALL {
        let mut app = menu(false);
        for _ in 0..2 {
            go(&mut app, Go::Nav(volume.take()));
            let at = fight(&mut app).open_book().map(|b| b.at);
            assert_eq!(at, Some(BookLocation::Cover), "{volume:?}");
            fight(&mut app).key(Key::Newer);
            go(&mut app, Go::Nav(NavGo::Back));
        }
    }
}

#[test]
fn reduced_motion_plays_nothing() {
    let mut app = menu(true);
    go(&mut app, Go::Nav(NavGo::Powers));
    assert_eq!(playing(&app), None);
    fight(&mut app).key(Key::Newer);
    app.update();
    assert_eq!(playing(&app), None);
}

/// Every part ends where it is drawn with nothing playing: no jump at the end of a motion.
#[test]
fn a_motion_ends_at_rest() {
    let kinds = [
        Kind::Page { forward: true },
        Kind::Page { forward: false },
        Kind::Open(Volume::Gear),
        Kind::Close(Volume::Powers),
        Kind::Take(Volume::Help),
    ];
    for kind in kinds {
        for part in [
            Moving::Spread,
            Moving::Cover,
            Moving::LeftSide,
            Moving::Face,
        ] {
            let (near, end) = (pose(part, kind, 0.999), pose(part, kind, 1.0));
            assert!(end.shown && near.shown, "{kind:?} {part:?}");
            assert!((near.shift - end.shift).length() < 2.0, "{kind:?} {part:?}");
            assert!(
                (near.scale - end.scale).length() < 0.01,
                "{kind:?} {part:?}"
            );
        }
        assert!(!pose(Moving::Leaf, kind, 1.0).shown);
        assert!(!pose(Moving::Veil, kind, 1.0).shown);
    }
}

/// The leaf starts flat on one page, stands on the spine, and lands on the other.
#[test]
fn the_leaf_crosses_the_spread() {
    let leaf = |forward, k| {
        pose(Moving::Leaf, Kind::Page { forward }, k)
            .sheet
            .expect("drawn")
            .0
    };
    let (left, right) = (lb::left_page(), lb::right_page());
    assert_eq!(leaf(true, 0.0), right);
    assert_eq!(leaf(true, 0.9), left);
    assert_eq!(leaf(false, 0.0), left);
    assert_eq!(leaf(false, 0.9), right);
    for forward in [true, false] {
        let standing = leaf(forward, 0.4);
        assert!(standing.width() < right.width() * 0.05, "{standing:?}");
    }
}

/// The board goes back from the left to the right over a blank book, then the cover is there alone.
#[test]
fn a_book_closes_as_it_opened() {
    let close = Kind::Close(Volume::Gear);
    let board = |k| pose(Moving::Leaf, close, k).sheet.expect("drawn").0;
    assert!(board(0.05).max.x <= lb::board(true).max.x);
    assert!(board(0.8).min.x >= lb::board(false).min.x);
    for (k, shut) in [(0.0, false), (0.5, false), (0.9, true), (1.0, true)] {
        assert_eq!(pose(Moving::Cover, close, k).shown, shut, "{k}");
        assert_eq!(pose(Moving::Husk, close, k).shown, !shut, "{k}");
    }
}

/// A book leaves the shelf from its own spine, where the shelf draws it.
#[test]
fn a_book_leaves_from_its_spine() {
    use crate::tests::pad::{laid_out_in, walk};
    let f = Fight::open(test_content().clone(), false).instant();
    let (mut app, _) = laid_out_in(f, (1920, 1080));
    let spots = walk::spots(&mut app);
    for volume in Volume::ALL {
        let target = Target::Screen(Go::Nav(volume.take()));
        let drawn = spots.iter().find(|s| s.target == target).expect("a spine");
        let want = crate::layout::menu::spine(volume);
        let off = (drawn.rect.min - want.min).abs() + (drawn.rect.max - want.max).abs();
        assert!(
            off.max_element() < 2.0,
            "{volume:?}: {:?} {want:?}",
            drawn.rect
        );
    }
}
