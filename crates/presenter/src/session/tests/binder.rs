//! The binder in the save: what a run records there, and what the next one starts with.

use super::*;
use crate::save::tests::Folder;
use crate::view::NewRunView;

/// Starts a run of this seed and wins every fight at once, to its end.
fn win_run(s: &mut Session, seed: u64) {
    s.setup.seed = seed.to_string();
    s.start_run();
    super::challenge::win(s);
}

fn keeping(dir: &Folder) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    s
}

#[test]
fn a_won_run_records_its_pieces_and_opens_the_next_level() {
    let dir = Folder::new("binder-win");
    let mut s = keeping(&dir);
    assert_eq!((s.open_level(), s.level()), (0, 0));
    win_run(&mut s, 5);
    assert_eq!((s.open_level(), s.level()), (1, 1));
    let back = keeping(&dir);
    let binder = &back.keeper.save.progress.binders["dirgewrought"];
    assert!(!binder.pieces.is_empty(), "{binder:?}");
    // The other character's road is their own.
    assert!(!back.keeper.save.progress.binders.contains_key("lychgate"));
}

#[test]
fn the_next_run_sets_out_with_the_binder_at_the_level_chosen() {
    let dir = Folder::new("binder-start");
    let mut s = keeping(&dir);
    win_run(&mut s, 5);
    s.pick_level(9);
    assert_eq!(s.level(), 1);
    s.pick_level(0);
    s.setup.seed = "6".to_owned();
    s.start_run();
    assert_eq!(s.screen, Screen::Gear);
    let run = s.flow.run().expect("a run");
    assert_eq!(run.level, 0);
    assert!(run.gear_offered().is_some());
    // Closed on the choice, the game comes back to it.
    let mut back = keeping(&dir);
    back.resume();
    assert_eq!(back.screen, Screen::Gear);
}

#[test]
fn a_new_run_shows_its_levels_once_one_is_open() {
    let dir = Folder::new("binder-levels");
    let mut s = keeping(&dir);
    assert!(NewRunView::of(&s).levels.is_none());
    win_run(&mut s, 5);
    assert_eq!(NewRunView::of(&s).levels.map(|l| l.open), Some(1));
    // Each traveler has their own.
    s.setup.archetype = "lychgate".to_owned();
    assert!(NewRunView::of(&s).levels.is_none());
}
