//! A run raced against Mirror Bot: a normal run, recorded once, the bot playing beside it.

use super::save::{choices, open, visit};
use super::*;
use crate::save::Badge;
use crate::save::tests::Folder;
use duel_core::Limits;
use duel_core::RunResult;
use std::cmp::Ordering;

pub(super) fn small() -> Limits {
    Limits {
        worlds: 3,
        beam: 3,
        nodes: 30,
    }
}

pub(super) fn start(s: &mut Session, seed: u64) {
    s.open_new_run();
    s.setup.seed = seed.to_string();
    s.mirror.set_limits(small());
    s.start_run();
    assert!(
        s.error.is_none() && s.setup.error.is_none(),
        "{:?}",
        s.setup.error
    );
    assert_eq!(s.screen, Screen::Map);
}

/// Plays the run to its end, every fight won at once.
pub(super) fn win(s: &mut Session) {
    while s.screen != Screen::RunOver {
        match s.screen {
            Screen::Map => {
                let node = choices(s)[0];
                visit(s, node);
            }
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => s.take_rewards(),
            Screen::Gear => s.take_gear(),
            Screen::Upgrade => {
                s.flow.pick_upgrade(0);
                s.take_upgrade();
            }
            other => panic!("{other:?}"),
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
}

#[test]
fn a_recorded_run_is_the_saved_run_and_goes_on() {
    let dir = Folder::new("race-resume");
    let mut s = open(&dir);
    start(&mut s, 5);
    let node = choices(&s)[0];
    visit(&mut s, node);
    let mut back = open(&dir);
    assert!(back.saved_run().is_some() && back.saved_race());
    back.resume();
    assert_eq!(back.screen, Screen::Map);
    assert!(back.flow.in_challenge() && back.flow.run().is_some());
    assert_eq!(choices(&back), [node], "a node gone to is gone to again");
    assert!(format!("{:?}", back.journal()).contains("New run: "));
}

#[test]
fn the_bot_plays_beside_the_run_and_its_result_comes_later() {
    let dir = Folder::new("race-later");
    let mut s = open(&dir);
    start(&mut s, 5);
    assert!(s.mirror_busy(), "the run starts before the bot is done");
    s.abandon();
    assert_eq!(s.keeper.save.challenge.records[0].mirror, None);
    // Closed too soon: the next game plays it.
    let mut back = open(&dir);
    back.mirror.set_limits(small());
    back.open_records();
    back.open_record(0);
    back.set_show_mirror(true);
    assert!(back.mirror_busy() && !back.can_watch());
    let record = back.keeper.save.challenge.records[0].clone();
    assert_eq!(back.verdict(&record), None);
    assert_eq!(back.result_lines(&record).len(), 2);
    back.finish_mirror();
    let record = back
        .flow
        .challenge_over()
        .cloned()
        .expect("the comparison")
        .record;
    assert!(record.mirror.is_some() && back.can_watch());
    assert!(back.verdict(&record).is_some());
    assert_eq!(
        open(&dir).keeper.save.challenge.records,
        std::slice::from_ref(&record)
    );
    // Hidden: the player's result alone.
    back.set_show_mirror(false);
    assert!(back.verdict(&record).is_none() && !back.can_watch());
    assert_eq!(back.result_lines(&record).len(), 1);
}

#[test]
fn the_bot_done_before_the_run_ends_is_in_the_save_and_the_record() {
    let dir = Folder::new("race-sooner");
    let mut s = open(&dir);
    start(&mut s, 5);
    s.finish_mirror();
    let racing = open(&dir).keeper.save.challenge.racing.expect("a race");
    assert!(racing.mirror.is_some());
    s.abandon();
    assert_eq!(s.keeper.save.challenge.records[0].mirror, racing.mirror);
    assert!(!s.mirror_busy());
}

#[test]
fn a_won_run_counts_as_any_run_and_is_recorded() {
    let dir = Folder::new("race-won");
    let mut s = open(&dir);
    start(&mut s, 5);
    win(&mut s);
    assert!(!s.flow.revealed().is_empty(), "a win like any other");
    let back = open(&dir);
    assert!(back.saved_run().is_none() && !back.saved_race());
    assert!(!back.keeper.save.progress.seen.is_empty());
    assert!(back.keeper.save.last_journal.is_some());
    let records = back.keeper.save.challenge.records;
    assert_eq!(records.len(), 1);
    assert!(records[0].player.won);
    s.open_menu();
    s.finish_mirror();
    s.set_show_mirror(true);
    s.open_records();
    s.open_record(0);
    assert_eq!(s.screen, Screen::ChallengeOver);
    let over = s.flow.challenge_over().cloned().expect("the comparison");
    assert_eq!(over.record, s.keeper.save.challenge.records[0]);
    if over.record.outcome() == Some(Ordering::Greater) {
        assert!(over.new_badges.contains(&Badge::FirstWin) && over.best && over.streak == 1);
    }
    s.close_record();
    assert_eq!(s.screen, Screen::ChallengeRecords);
}

#[test]
fn a_lost_fight_is_recorded_at_once_and_once() {
    let dir = Folder::new("race-lost");
    let mut s = open(&dir);
    start(&mut s, 5);
    s.flow.run_mut().expect("a run").start_life = 1;
    while s.screen == Screen::Map {
        let node = choices(&s)[0];
        visit(&mut s, node);
    }
    assert_eq!(s.screen, Screen::Fight);
    let _ = play(&mut s, "a fight with 1 life point");
    assert_eq!(s.bout.game().and_then(|g| g.outcome()), Some(Outcome::Lost));
    let records = open(&dir).keeper.save.challenge.records;
    assert_eq!(records.len(), 1, "recorded before the fight is left");
    assert!(!records[0].player.won && records[0].player.life == 0);
    s.continue_run();
    assert_eq!(s.screen, Screen::RunOver);
    let back = open(&dir);
    assert_eq!(back.keeper.save.challenge.records, records);
    assert!(back.saved_run().is_none() && !back.saved_race());
}

#[test]
fn giving_up_or_replacing_a_recorded_run_is_a_loss() {
    let dir = Folder::new("race-give-up");
    let mut s = open(&dir);
    start(&mut s, 5);
    s.abandon();
    assert_eq!(s.screen, Screen::Menu);
    start(&mut s, 6);
    s.open_menu();
    // Replaced, twice.
    start(&mut s, 7);
    let lost = RunResult::lost(s.flow.run().expect("a run"));
    s.open_new_run();
    s.start_run();
    let records = &s.keeper.save.challenge.records;
    assert_eq!(
        records.iter().map(|r| r.seed).collect::<Vec<_>>(),
        [5, 6, 7]
    );
    assert!(records.iter().all(|r| r.player == lost));
    assert!(s.saved_race());
}

#[test]
fn the_records_and_the_run_are_reset_apart() {
    let dir = Folder::new("race-resets");
    let mut s = open(&dir);
    start(&mut s, 5);
    s.abandon();
    start(&mut s, 6);
    s.open_menu();
    s.reset_challenge();
    assert!(s.keeper.save.challenge.records.is_empty());
    assert!(s.saved_run().is_some() && s.saved_race());
    s.resume();
    s.abandon();
    start(&mut s, 7);
    s.open_menu();
    s.reset_progress();
    assert_eq!(s.keeper.save.challenge.records.len(), 1);
    assert!(s.saved_run().is_none() && !s.saved_race());
}

/// 2026-12-22 and 2026-12-23 at noon UTC, as seconds.
const NOON: u64 = 1_797_940_800;

/// The daily run: the same seed and class all day for anyone, a line to copy when it is over.
#[test]
fn the_daily_run_is_the_same_all_day_and_leaves_a_line_to_copy() {
    let run = |dir: &str, time: u64| {
        let dir = Folder::new(dir);
        let mut s = open(&dir);
        s.mirror.set_limits(small());
        s.start_daily(time);
        assert!(s.error.is_none(), "{:?}", s.error);
        let run = s.flow.run().expect("a run");
        let (seed, class) = (run.seed, run.archetype.clone());
        (s, seed, class)
    };
    let (mut s, seed, class) = run("daily-a", NOON);
    assert_eq!((seed, class), {
        let (_, seed, class) = run("daily-b", NOON + 40_000);
        (seed, class)
    });
    let (_, next_seed, next_class) = run("daily-c", NOON + 86_400);
    assert_ne!(seed, next_seed);
    assert_ne!(
        s.flow.run().expect("a run").archetype,
        next_class,
        "one class after the other"
    );

    win(&mut s);
    s.finish_mirror();
    let record = s
        .keeper
        .save
        .challenge
        .records
        .last()
        .cloned()
        .expect("a record");
    assert_eq!(record.day.as_deref(), Some("2026-12-22"));
    let line = s.daily_line(&record, "9.8.7").expect("a line");
    assert!(
        line.contains("9.8.7") && line.contains("2026-12-22"),
        "{line}"
    );
    let mut plain = record;
    plain.day = None;
    assert_eq!(s.daily_line(&plain, "9.8.7"), None);
}
