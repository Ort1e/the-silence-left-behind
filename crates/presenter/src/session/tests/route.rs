//! The route of a record: what was done is kept with the run, and replays it.

use super::challenge::start;
use super::save::{choices, open, visit};
use super::*;
use crate::save::tests::Folder;

/// Wins the run, the game closed and opened again at every map.
fn win_reopening(dir: &Folder, mut s: Session) -> Session {
    while s.screen != Screen::RunOver {
        match s.screen {
            Screen::Map => {
                s = open(dir);
                s.mirror.set_limits(super::challenge::small());
                s.resume();
                let node = choices(&s)[0];
                visit(&mut s, node);
            }
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => {
                s.toggle_reward(0);
                s.take_rewards();
            }
            Screen::Gear => s.take_gear(),
            Screen::Upgrade => {
                s.flow.pick_upgrade(0);
                s.take_upgrade();
            }
            other => panic!("{other:?}"),
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
    s
}

fn opened(s: &mut Session, bot: bool) {
    s.open_records();
    s.open_record(0);
    s.open_route(bot);
    assert!(s.error.is_none(), "{:?}", s.error);
    assert_eq!(s.screen, Screen::Route);
}

#[test]
fn the_players_route_survives_closing_the_game_and_the_bots_comes_with_its_result() {
    let dir = Folder::new("route");
    let mut s = open(&dir);
    start(&mut s, 20);
    let mut s = win_reopening(&dir, s);
    s.finish_mirror();
    opened(&mut s, false);
    let route = s.mirror.route().expect("a route");
    assert_eq!(route.legs.len(), s.content.biomes.len());
    for leg in &route.legs {
        assert_eq!(leg.stops.len(), leg.map.floors.len());
        let at: Vec<_> = leg.stops.iter().map(|s| s.node).collect();
        assert_eq!(at, leg.path);
    }
    let first = route.legs[0].path[0];
    s.mirror.route_pick(first);
    assert!(s.stop_lines().len() > 2, "{:?}", s.stop_lines());
    assert!(!s.has_route(true), "the bot is hidden");
    s.close_route();
    assert_eq!(s.screen, Screen::ChallengeOver);
    s.set_show_mirror(true);
    assert!(s.has_route(true));
    opened(&mut s, true);
}

#[test]
fn a_run_given_up_in_a_fight_keeps_its_route() {
    let dir = Folder::new("route-lost");
    let mut s = open(&dir);
    start(&mut s, 5);
    s.flow.run_mut().expect("a run").start_life = 1;
    while s.screen == Screen::Map {
        let node = choices(&s)[0];
        visit(&mut s, node);
    }
    let _ = play(&mut s, "a fight with 1 life point");
    s.continue_run();
    opened(&mut s, false);
    let stops = &s.mirror.route().expect("a route").legs[0].stops;
    assert_eq!(stops.last().and_then(|s| s.won), Some(false));
}

/// A run given up after its first fight is won, its record's route open on that fight.
fn on_a_fight(dir: &Folder, bot: bool) -> Session {
    let mut s = open(dir);
    start(&mut s, 5);
    let node = choices(&s)[0];
    visit(&mut s, node);
    s.win_fight(i32::MAX);
    s.take_rewards();
    // Another run saved: replaying the first one must leave it.
    s.abandon();
    start(&mut s, 6);
    s.finish_mirror();
    s.set_show_mirror(true);
    opened(&mut s, bot);
    let stop = s.mirror.route().expect("a route").legs[0].path[0];
    s.mirror.route_pick(stop);
    assert!(s.can_replay_stop());
    s
}

fn kept(s: &Session) -> String {
    let save = &s.keeper.save;
    format!(
        "{:?}{:?}{:?}{:?}{:?}",
        save.run, save.challenge, save.progress, save.journal, save.last_journal
    )
}

#[test]
fn a_fight_of_ones_route_is_played_again_and_nothing_is_kept() {
    let dir = Folder::new("route-practice");
    let mut s = on_a_fight(&dir, false);
    let before = kept(&s);
    s.replay_stop();
    assert!(s.mirror.practicing() && !s.mirror.watching());
    assert_eq!(s.screen, Screen::Fight);
    s.abandon();
    assert!(s.mirror.practicing(), "nothing to give up");
    s.win_fight(i32::MAX);
    assert_eq!((s.screen, s.mirror.practicing()), (Screen::Route, false));
    assert_eq!(kept(&s), before);

    // Lost, then left in the middle.
    s.replay_stop();
    s.bout
        .game_mut()
        .expect("the fight")
        .player_mut()
        .life_points = 0;
    let _ = play(&mut s, "a lost practice");
    s.continue_run();
    assert_eq!(s.screen, Screen::Route);
    s.replay_stop();
    s.open_menu();
    assert!(!s.mirror.practicing());
    s.resume();
    assert_eq!(s.flow.run().map(|r| r.seed), Some(6));
    assert_eq!(kept(&s), before);
}

#[test]
fn a_fight_of_the_bots_route_is_watched_alone() {
    let dir = Folder::new("route-watch");
    let mut s = on_a_fight(&dir, true);
    let before = kept(&s);
    s.replay_stop();
    assert!(s.mirror.watching());
    assert_eq!(s.screen, Screen::Fight);
    for _ in 0..100_000 {
        if !s.mirror.watching() {
            break;
        }
        let _ = s.watch_step();
    }
    assert_eq!((s.screen, s.mirror.watching()), (Screen::Route, false));
    assert_eq!(kept(&s), before);
}
