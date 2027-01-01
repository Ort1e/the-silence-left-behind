//! The binder in the save: what a run records there, and what the next one starts with.

use super::*;
use crate::save::tests::Folder;
use crate::view::{BinderPiece, BinderView, NewRunView};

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
    // No random offer: the run goes straight to the map.
    assert_eq!(s.screen, Screen::Map);
    let run = s.flow.run().expect("a run");
    assert_eq!(run.level, 0);
    assert!(run.gear_offered().is_none());
    // Closed on the map, the game comes back to it.
    let mut back = keeping(&dir);
    back.resume();
    assert_eq!(back.screen, Screen::Map);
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

#[test]
fn the_gear_screen_lists_every_piece_by_slot_and_tells_how_tempered_it_is() {
    let mut s = Session::new(test_content().clone(), None);
    s.open_binder();
    s.turn_binder(0);
    let empty = BinderView::of(&s);
    assert_eq!(empty.tabs.len(), 1, "a locked traveler has no page");
    assert_eq!(empty.tabs[0].seen, 0);
    let pieces = |v: &BinderView| -> Vec<BinderPiece> {
        v.slots.iter().flat_map(|(_, p)| p.clone()).collect()
    };
    assert_eq!(pieces(&empty).len(), empty.tabs[0].all);
    assert!(pieces(&empty).iter().all(|p| p.temper.is_none()));
    let ids: Vec<String> = s
        .content
        .gear
        .iter()
        .filter(|g| s.content.finds("dirgewrought", g))
        .take(2)
        .map(|g| g.id.clone())
        .collect();
    let binders = &mut s.keeper.save.progress.binders;
    let binder = binders.entry("dirgewrought".to_owned()).or_default();
    binder.pieces.extend(ids.into_iter().zip([0, 2]));
    let found = BinderView::of(&s);
    assert_eq!(found.tabs[0].seen, 2);
    let mut tempers: Vec<u8> = pieces(&found).iter().filter_map(|p| p.temper).collect();
    tempers.sort_unstable();
    assert_eq!(tempers, [0, 2]);
    let foil = pieces(&found).into_iter().find(|p| p.temper == Some(2));
    let foil = foil.expect("the foil piece");
    assert_eq!(foil.tempered, Some(s.say(crate::text::Gear::Foil)));
    assert!(foil.rarity.is_some());
    // Each one, and each set, tells about itself.
    let all = found.tabs[0].all + found.sets.1.len();
    assert!((0..all).all(|i| found.about(i).is_some()));
    assert!(found.about(all).is_none());
}
