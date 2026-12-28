//! The analytics queue: kept in the save until the send succeeds (`session/analytics`).

use super::challenge::{start, win};
use super::collection::to_fight;
use super::*;
use crate::analytics::{AnalyticsRun, player_id};
use crate::save::AnalyticsConsent;

fn run(v: &str) -> AnalyticsRun {
    AnalyticsRun {
        v: v.to_owned(),
        data_hash: 0,
        archetype: "dirgewrought".to_owned(),
        outcome: "won".to_owned(),
        floors: 3,
        player_runs: 2,
        player_wins: 1,
        player: String::new(),
        offers: vec![],
        relics: vec![],
        deck: vec![],
        fights: vec![],
    }
}

#[test]
fn the_oldest_goes_first_and_what_is_done_leaves() {
    let mut s = Session::new(test_content().clone(), None);
    s.keeper.save.analytics_queue.push(run("1"));
    s.keeper.save.analytics_queue.push(run("2"));
    let revision = s.analytics_revision();
    assert_eq!(s.queued_analytics().map(|r| r.v), Some("1".to_owned()));
    s.analytics_done(&run("1"));
    assert_eq!(s.queued_analytics().map(|r| r.v), Some("2".to_owned()));
    assert!(s.analytics_revision() > revision, "the queue changed");
    s.analytics_done(&run("1"));
    assert!(s.queued_analytics().is_some(), "another run stays");
    s.analytics_done(&run("2"));
    assert!(s.queued_analytics().is_none());
}

#[test]
fn declining_clears_what_is_waiting_to_be_sent() {
    let mut s = Session::new(test_content().clone(), None);
    s.keeper.save.analytics_queue.push(run("1"));
    s.set_analytics(AnalyticsConsent::Accepted);
    assert_eq!(
        s.queued_analytics().map(|r| r.v),
        Some("1".to_owned()),
        "accepting keeps what is queued"
    );
    s.set_analytics(AnalyticsConsent::Declined);
    assert!(s.queued_analytics().is_none());
}

/// A session that sends, with a run on its map.
fn sending() -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.set_analytics(AnalyticsConsent::Accepted);
    start(&mut s, 5);
    s
}

/// What each run waiting to be sent says of its end.
fn outcomes(s: &Session) -> Vec<&str> {
    let queue = s.keeper.save.analytics_queue.iter();
    queue.map(|r| r.outcome.as_str()).collect()
}

/// Loses the fight on the way, up to the end of the run.
fn lose(s: &mut Session) {
    s.flow.run_mut().expect("a run").start_life = 1;
    to_fight(s);
    let _ = play(s, "a fight with 1 life point");
    s.continue_run();
    assert_eq!(s.screen, Screen::RunOver);
}

#[test]
fn a_run_is_told_once_however_it_ends() {
    let mut s = sending();
    s.set_game_version("1.2.3");
    lose(&mut s);
    assert_eq!(outcomes(&s), ["lost"]);
    let lost = &s.keeper.save.analytics_queue[0];
    assert_eq!(lost.v, "1.2.3", "the game's version, not this crate's");
    assert_eq!((lost.fights.len(), lost.player_runs), (1, 1));

    let mut s = sending();
    win(&mut s);
    assert_eq!(outcomes(&s), ["won"]);

    let mut s = sending();
    s.abandon();
    assert_eq!(outcomes(&s), ["abandoned"]);
}

#[test]
fn a_replaced_run_is_told_as_abandoned() {
    let mut s = sending();
    s.open_menu();
    start(&mut s, 6);
    assert_eq!(outcomes(&s), ["abandoned"]);
}

#[test]
fn a_cheated_run_is_neither_told_nor_recorded() {
    for end in [lose as fn(&mut Session), win, Session::abandon, |s| {
        start(s, 6)
    }] {
        let mut s = sending();
        s.flow.run_mut().expect("a run").cheated = true;
        s.keep_run();
        end(&mut s);
        assert_eq!(outcomes(&s), [""; 0]);
        assert!(s.keeper.save.challenge.records.is_empty());
    }
}

#[test]
fn the_queue_keeps_the_newest() {
    let mut s = sending();
    let queue = &mut s.keeper.save.analytics_queue;
    queue.extend((0..60).map(|i| run(&i.to_string())));
    s.abandon();
    let queue = &s.keeper.save.analytics_queue;
    assert_eq!(queue.len(), 50);
    assert_eq!(queue[49].outcome, "abandoned");
}

#[test]
fn a_run_bears_the_id_of_its_save_until_it_declines() {
    let mut s = sending();
    let secret = s.keeper.save.analytics_secret.expect("accepted");
    s.abandon();
    let sent = &s.keeper.save.analytics_queue[0];
    assert_eq!(sent.player, player_id(&secret, sent.data_hash));
    s.set_analytics(AnalyticsConsent::Accepted);
    assert_eq!(s.keeper.save.analytics_secret, Some(secret), "kept");
    s.set_analytics(AnalyticsConsent::Declined);
    assert_eq!(s.keeper.save.analytics_secret, None);
}
