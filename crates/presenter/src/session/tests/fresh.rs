//! What was found and not looked at yet: marked until its page is turned to.

use super::*;
use crate::save::tests::Folder;
use crate::view::{BinderView, MenuView, collection};

fn keeping(dir: &Folder) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    s
}

/// The menu's words for the gear and the collection.
fn menu(s: &Session) -> [String; 2] {
    let v = MenuView::of(s, "0.0.0");
    [v.gear, v.collection]
}

/// Whether the gear and the collection have something not looked at yet.
fn new_flags(s: &Session) -> [bool; 2] {
    let v = MenuView::of(s, "0.0.0");
    [v.gear_new, v.collection_new]
}

/// How many pieces of the open page are marked.
fn marked(s: &Session) -> usize {
    let v = BinderView::of(s);
    let pieces = v.slots.iter().flat_map(|(_, p)| p);
    pieces.filter(|p| p.new.is_some()).count()
}

#[test]
fn a_won_run_marks_what_it_found_until_it_is_looked_at() {
    let dir = Folder::new("fresh-win");
    let mut s = keeping(&dir);
    let plain = menu(&s);
    assert_eq!(new_flags(&s), [false, false]);
    s.setup.seed = "5".to_owned();
    s.start_run();
    super::challenge::win(&mut s);
    // Closed and opened again, the marks are still there.
    let mut s = keeping(&dir);
    assert_eq!(
        menu(&s),
        plain,
        "the words stay plain; the badge carries the new"
    );
    assert_eq!(new_flags(&s), [true, true]);
    let kept = s.keeper.save.progress.binders["dirgewrought"].pieces.len();
    s.open_binder();
    s.turn_binder(0);
    assert_eq!(marked(&s), kept, "still told while the page is open");
    assert!(!BinderView::of(&s).tabs[0].new);
    // Turned to again, nothing on it is new.
    s.turn_binder(0);
    assert_eq!(marked(&s), 0);
    assert!(!new_flags(&s)[0], "the gear is looked at");
    for i in 0..collection(&s).pages.len() {
        let new = collection(&s).pages[i].new.clone();
        s.turn_collection(i);
        assert!(new.iter().all(|id| s.marked(id)));
        assert!(collection(&s).pages[i].new.is_empty());
    }
    assert_eq!(new_flags(&s), [false, false]);
    assert_eq!(menu(&s), plain);
    assert_eq!(
        new_flags(&keeping(&dir)),
        [false, false],
        "looked at for good"
    );
}

#[test]
fn the_starters_and_what_an_older_save_has_seen_are_not_new() {
    let mut s = Session::new(test_content().clone(), None);
    let plain = menu(&s);
    assert_eq!(new_flags(&s), [false, false]);
    let starter = s.content.archetypes[0].starter.main[0].0.clone();
    s.keeper.save.progress.see([starter.clone()]);
    assert!(!s.fresh(&starter));
    let all = s.content.cards.cards.iter().map(|d| d.id.clone());
    let all: Vec<String> = all.collect();
    s.keeper.save.progress.seen.extend(all.iter().cloned());
    s.keeper.save.progress.see(all);
    assert_eq!(menu(&s), plain);
    assert_eq!(new_flags(&s), [false, false]);
}
