use super::*;
use crate::analytics::AnalyticsRun;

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
fn an_old_save_has_no_queue_and_the_queue_survives_a_write() {
    let dir = Folder::new("analytics-queue");
    dir.put("(version: 2)");
    let mut k = Keeper::open(dir.store());
    assert!(k.save.analytics_queue.is_empty(), "an older save has none");
    k.save.analytics_queue.push(run("1.8.0"));
    k.write();
    let back = Keeper::open(dir.store());
    assert_eq!(back.save.analytics_queue.len(), 1);
    assert_eq!(back.save.analytics_queue[0].v, "1.8.0");
}

#[test]
fn who_accepted_without_an_id_is_asked_again() {
    let dir = Folder::new("analytics-consent");
    dir.put("(version: 2, settings: (analytics: Accepted))");
    let mut k = Keeper::open(dir.store());
    assert_eq!(k.save.settings.analytics, AnalyticsConsent::Unasked);
    k.save.settings.analytics = AnalyticsConsent::Accepted;
    k.save.analytics_secret = Some([3; 32]);
    k.write();
    let back = Keeper::open(dir.store());
    assert_eq!(back.save.settings.analytics, AnalyticsConsent::Accepted);
    assert_eq!(back.save.analytics_secret, Some([3; 32]));
}
