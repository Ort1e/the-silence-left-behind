//! The patch notes: once over the menu after an update, every release from the version button.

use super::kit::{File, screen};
use super::{app, fight, test_content};
use crate::state::Fight;
use crate::target::{Go, Key, NavGo};
use crate::tests::kit::go;
use bevy::prelude::*;
use presenter::{Screen, Store};

/// The game as it starts: the save read, the news shown if there are some.
fn start(file: &File) -> App {
    let mut f = file.fight();
    f.session.open_news(crate::VERSION);
    app(f)
}

#[test]
fn the_news_show_once_then_the_version_opens_every_release() {
    // A save that last saw a version before the first release.
    let file = File::saved("news", "(version: 2, seen_version: Some(\"0.1.0\"))");
    let mut app = start(&file);
    assert_eq!(screen(&mut app), Screen::Notes);
    assert!(fight(&mut app).session.pages.notes().news);
    assert!(
        !fight(&mut app).can(Go::Nav(NavGo::NewRun)),
        "the menu waits"
    );
    fight(&mut app).key(Key::Cancel);
    app.update();
    assert_eq!(screen(&mut app), Screen::Menu);

    let mut app = start(&file);
    assert_eq!(screen(&mut app), Screen::Menu, "once");
    go(&mut app, Go::Nav(NavGo::Notes));
    assert_eq!(screen(&mut app), Screen::Notes);
    let pages = fight(&mut app).session.pages.notes().pages().len();
    assert!(pages >= 1, "the notes have a page");
    assert!(
        !fight(&mut app).can(Go::Nav(NavGo::NotesPage(0))),
        "on it already"
    );
    if pages > 1 {
        go(&mut app, Go::Nav(NavGo::NotesPage(1)));
        assert_eq!(fight(&mut app).session.pages.notes().page, 1);
    }
    assert!(!fight(&mut app).can(Go::Nav(NavGo::NotesPage(pages))));
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::Menu);
}

#[test]
fn a_new_save_shows_no_news() {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.session.keep_in(Store::None);
    f.session.open_news(crate::VERSION);
    let mut app = app(f);
    assert_eq!(screen(&mut app), Screen::Menu);
}
