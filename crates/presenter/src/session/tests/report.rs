//! The report: what it holds, no file path in it, and its fight played again.

use super::save::{begin, choices, visit};
use super::*;
use crate::save::tests::Folder;
use crate::session::ReportMeta;
use duel_core::record::{FightRecord, LOG_SECTION, section};
use duel_core::run::{NodeKind, RunSave, RunState};

fn meta() -> ReportMeta {
    ReportMeta {
        version: "9.8.7".to_owned(),
        platform: "test machine".to_owned(),
        window: "1280x720 px, scale 1".to_owned(),
        time: 951_827_696,
        message: String::new(),
    }
}

/// From the map to its first fight, through what comes before it.
fn to_a_fight(s: &mut Session) {
    for _ in 0..10 {
        let run = s.flow.run().expect("a run");
        let kind = |n| run.map.node(n).map(|n| n.kind);
        let choices = choices(s);
        let fight = choices.iter().find(|&&n| kind(n) == Some(NodeKind::Fight));
        let node = *fight.unwrap_or(&choices[0]);
        visit(s, node);
        match s.screen {
            Screen::Fight => return,
            Screen::Reward => s.take_rewards(),
            _ => assert_eq!(s.screen, Screen::Map, "{:?}", s.error),
        }
    }
    panic!("no fight: {:?}", s.error);
}

/// Some moves of the fight on screen, the bot picking.
fn some_moves(s: &mut Session, moves: usize) {
    for _ in 0..moves {
        let Some(g) = s.bout.game().filter(|g| g.outcome().is_none()) else {
            return;
        };
        if g.busy() {
            s.next();
        } else {
            let index = duel_core::bot::pick(g);
            s.apply(index);
            assert!(s.error.is_none(), "{:?}", s.error);
        }
    }
}

/// The fight of the report, played again, is the one on screen.
fn replays(s: &Session, report: &str) {
    let record = FightRecord::from_report(report).expect("a fight to replay");
    let again = record.replay(&s.content).expect("replays");
    let g = s.bout.game().expect("a fight");
    assert_eq!(again.log(), g.log());
    assert_eq!(again.legal_actions(), g.legal_actions());
    assert_eq!(
        (again.player().life_points, again.enemy().life_points),
        (g.player().life_points, g.enemy().life_points)
    );
    let log = section(report, LOG_SECTION).expect("a log");
    assert_eq!(log[..g.log().len()], *g.log());
}

/// Seeds and moments vary: the fight in progress of a run, and of a single fight, replays from its report,
/// even pasted with Windows line ends.
#[test]
fn a_report_of_a_fight_in_progress_replays_it() {
    for seed in 1..=4 {
        let dir = Folder::new(&format!("report-replay-{seed}"));
        let mut s = begin(&dir, seed);
        to_a_fight(&mut s);
        for _ in 0..4 {
            some_moves(&mut s, 9);
            replays(&s, &s.report(&meta()));
        }
        let windows = s.report(&meta()).replace('\n', "\r\n");
        replays(&s, &windows);

        let mut single = Session::new(test_content().clone(), Some(seed));
        some_moves(&mut single, 25);
        replays(&single, &single.report(&meta()));
    }
}

/// The reward screen: the report names the cards offered, by id.
#[test]
fn a_report_at_the_reward_screen_names_the_cards_offered() {
    let dir = Folder::new("report-offer");
    let mut s = begin(&dir, 5);
    to_a_fight(&mut s);
    assert!(!s.report(&meta()).contains("Offer:"));
    s.win_fight(1000);
    assert_eq!(s.screen, Screen::Reward);
    let Some(RunState::Reward(cards)) = s.flow.run().map(|r| r.state.clone()) else {
        panic!("a reward");
    };
    let ids: Vec<&str> = cards
        .iter()
        .map(|&c| s.content.cards.get(c).id.as_str())
        .collect();
    let line = format!("Offer: {}", ids.join(", "));
    let report = s.report(&meta());
    assert!(report.contains(&line), "{line}\n{report}");
}

#[test]
fn a_report_holds_the_game_and_the_run_and_no_file_path() {
    let dir = Folder::new("report-holds");
    let mut s = begin(&dir, 5);
    to_a_fight(&mut s);
    some_moves(&mut s, 5);
    s.open_options();
    let report = s.report(&meta());
    for wanted in [
        "Version: 9.8.7".to_owned(),
        format!("Data hash: {:#x}", s.content.data_hash),
        "Platform: test machine".to_owned(),
        "Window: 1280x720 px, scale 1".to_owned(),
        "Date: 2000-02-29 12:34 UTC".to_owned(),
        "Language: en".to_owned(),
        "Screen: Fight, over it: Options".to_owned(),
        "Run seed: 5".to_owned(),
        "State: Fight".to_owned(),
        "=== Message ===".to_owned(),
        "=== Journal ===".to_owned(),
        "=== Fight log ===".to_owned(),
        "=== End ===".to_owned(),
    ] {
        assert!(report.contains(&wanted), "{wanted}\n{report}");
    }
    let folder = dir.file();
    let folder = folder.parent().and_then(|p| p.parent()).expect("a folder");
    let folder = folder.display().to_string();
    assert!(!report.contains(&folder), "{report}");
    let temp = std::env::temp_dir().display().to_string();
    assert!(!report.contains(&temp), "{report}");
    // The saved run reads back.
    let saved = section(&report, "Saved run (RON)").expect("a saved run");
    let saved: RunSave = ron::from_str(saved[0]).expect("a run");
    assert!(saved.restore(&s.content).is_ok());
}

/// From the menu: no fight, the saved run and its journal; once it is given up, the last journal.
#[test]
fn a_report_from_the_menu_has_the_saved_run_then_the_last_journal() {
    let dir = Folder::new("report-menu");
    let mut s = begin(&dir, 6);
    s.open_menu();
    let report = s.report(&meta());
    assert!(report.contains("=== Saved run (RON) ===") && report.contains("=== Journal ==="));
    assert!(FightRecord::from_report(&report).is_err(), "no fight yet");
    s.resume();
    s.abandon();
    let report = s.report(&meta());
    assert!(
        report.contains("=== Journal of the last run ==="),
        "{report}"
    );
    assert!(!report.contains("=== Saved run (RON) ==="));
}

/// A new run doesn't carry the fight of the one before.
#[test]
fn a_new_run_forgets_the_last_fight() {
    let dir = Folder::new("report-forget");
    let mut s = begin(&dir, 7);
    to_a_fight(&mut s);
    s.win_fight(1000);
    assert!(FightRecord::from_report(&s.report(&meta())).is_ok());
    s.start_run();
    assert!(FightRecord::from_report(&s.report(&meta())).is_err());
}
