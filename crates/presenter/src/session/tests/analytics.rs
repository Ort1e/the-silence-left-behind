//! The analytics queue: kept in the save until the send succeeds (`session/analytics`).

use super::*;
use crate::analytics::AnalyticsRun;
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
        offers: vec![],
        relics: vec![],
        deck: vec![],
        fights: vec![],
    }
}

#[test]
fn the_oldest_goes_first_and_sent_drops_the_head() {
    let mut s = Session::new(test_content().clone(), None);
    s.keeper.save.analytics_queue.push(run("1"));
    s.keeper.save.analytics_queue.push(run("2"));
    let revision = s.analytics_revision();
    assert_eq!(s.queued_analytics().map(|r| r.v), Some("1".to_owned()));
    s.queued_analytics_sent();
    assert_eq!(s.queued_analytics().map(|r| r.v), Some("2".to_owned()));
    assert!(s.analytics_revision() > revision, "the queue changed");
    s.queued_analytics_sent();
    assert!(s.queued_analytics().is_none());
    s.queued_analytics_sent();
    assert!(s.queued_analytics().is_none(), "an empty queue stays empty");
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
