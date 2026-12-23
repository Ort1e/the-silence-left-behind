//! The patch notes: once on the menu after an update, every release from the version button.

use super::*;
use crate::save::tests::Folder;

fn open(dir: &Folder) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    s
}

#[test]
fn the_news_show_once_and_closing_records_the_version() {
    let dir = Folder::new("session-news");
    // A save that saw a version before the first release.
    dir.put("(version: 2, seen_version: Some(\"0.1.0\"))");
    let mut s = open(&dir);
    s.open_news("1.0.0");
    assert_eq!(s.screen, Screen::Notes);
    assert!(
        s.pages.notes().news
            && s.pages
                .notes()
                .releases
                .iter()
                .all(|r| r.version == "1.0.0")
    );
    assert!(!s.pages.notes().pages().is_empty());
    s.close_notes();
    assert_eq!(s.screen, Screen::Menu);
    let mut s = open(&dir);
    assert_eq!(s.keeper.save.seen_version.as_deref(), Some("1.0.0"));
    s.open_news("1.0.0");
    assert_eq!(s.screen, Screen::Menu, "once");
}

#[test]
fn every_release_from_the_menu_records_nothing() {
    let dir = Folder::new("session-notes");
    dir.put("(version: 2, seen_version: Some(\"0.1.0\"))");
    let mut s = open(&dir);
    s.open_notes("1.0.0");
    assert_eq!(s.screen, Screen::Notes);
    assert!(
        !s.pages.notes().news
            && s.pages.notes().releases.len() == crate::changelog::releases().len()
    );
    s.close_notes();
    assert_eq!(s.screen, Screen::Menu);
    assert_eq!(s.keeper.save.seen_version.as_deref(), Some("0.1.0"));
    // Not over a fight.
    let mut s = Session::new(test_content().clone(), Some(3));
    s.open_news("1.0.0");
    assert_eq!(s.screen, Screen::Fight);
}
