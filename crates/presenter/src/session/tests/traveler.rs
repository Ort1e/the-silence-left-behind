//! The traveler's page: a stat is picked, then the point placed, and the save keeps it.

use super::*;
use duel_core::run::{RunState, Stat};

fn run_with_a_point() -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "20".into();
    s.start_run();
    s.flow.run_mut().expect("run").stats.points = 1;
    s
}

#[test]
fn a_point_is_picked_then_placed() {
    let mut s = run_with_a_point();
    s.open_traveler();
    assert_eq!(s.screen, Screen::Traveler);
    s.pick_stat(Stat::Vigor);
    s.pick_stat(Stat::Vigor);
    assert_eq!(s.stat_pick(), None, "picked twice: unpicked");
    s.place_point();
    assert_eq!(s.flow.run().expect("run").stats.points, 1, "nothing picked");
    s.pick_stat(Stat::Vigor);
    s.place_point();
    let run = s.flow.run().expect("run");
    assert_eq!((run.stats.vigor, run.stats.points), (1, 0));
    assert!(!s.can_raise(Stat::Memory), "no point left");
    s.leave_traveler();
    assert_eq!(s.screen, Screen::Map);
}

#[test]
fn a_piece_is_picked_then_taken_off_and_worn_again() {
    let mut s = run_with_a_point();
    let run = s.flow.run_mut().expect("run");
    run.gear.worn.push("patched_coat".to_owned());
    run.start_life = run.max_life(test_content());
    s.open_traveler();
    s.pick_stat(Stat::Vigor);
    s.pick_piece(0);
    assert_eq!(s.piece_pick(), None, "an empty slot");
    // Tool, Garb, Token, then the bag.
    s.pick_piece(1);
    assert_eq!(
        (s.piece_pick(), s.stat_pick()),
        (Some("patched_coat"), None)
    );
    s.change_gear();
    let run = s.flow.run().expect("run");
    assert_eq!(run.gear.bag, ["patched_coat"]);
    assert_eq!(run.start_life, test_content().rules.player_life_points);
    s.pick_piece(3);
    assert!(s.can_change_gear());
    s.change_gear();
    assert_eq!(s.flow.run().expect("run").gear.worn, ["patched_coat"]);
    assert!(s.error.is_none(), "{:?}", s.error);
}

#[test]
fn the_boss_pieces_are_taken_or_left() {
    let mut s = run_with_a_point();
    let offer = vec!["road_knife".to_owned(), "blank_letter".to_owned()];
    s.flow.run_mut().expect("run").state = RunState::Gear(offer);
    s.screen = Screen::Gear;
    s.pick_shelf(1);
    s.take_gear();
    assert_eq!(s.flow.run().expect("run").gear.worn, ["blank_letter"]);
    assert_eq!(s.screen, Screen::Map);
    assert!(s.error.is_none(), "{:?}", s.error);
}
