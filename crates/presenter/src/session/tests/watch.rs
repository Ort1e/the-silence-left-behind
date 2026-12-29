//! Watching Mirror Bot from a record: the same run as the one raced, and nothing kept of it.

use super::challenge::{start, win};
use super::save::{choices, open, visit};
use super::*;
use crate::save::tests::Folder;
use duel_core::RunResult;

/// A run recorded and won at once, then a plain one left on the map: on the comparison of the record.
fn over(dir: &Folder, seed: u64) -> Session {
    let mut s = open(dir);
    start(&mut s, seed);
    win(&mut s);
    s.open_menu();
    s.open_new_run();
    s.setup.seed = "11".to_owned();
    s.start_run();
    // The win left pieces in the binder.
    s.take_gear();
    let node = choices(&s)[0];
    visit(&mut s, node);
    s.open_menu();
    s.finish_mirror();
    s.set_show_mirror(true);
    s.open_records();
    s.open_record(0);
    assert_eq!(s.screen, Screen::ChallengeOver);
    s
}

/// Watches to the end: the bot's result.
fn watch(s: &mut Session) -> RunResult {
    for _ in 0..100_000 {
        let result = s.watch_step();
        assert!(s.error.is_none(), "{:?}", s.error);
        if let Some(result) = result {
            return result;
        }
    }
    panic!("the replay never ends");
}

#[test]
fn the_replay_is_the_run_that_was_raced_and_keeps_nothing() {
    for (seed, answers) in [
        (0, Answers::Never),
        (1, Answers::Always),
        (5, Answers::WorthIt),
    ] {
        let dir = Folder::new(&format!("watch-{seed}"));
        let mut s = over(&dir, seed);
        s.set_answers(answers);
        let bot = s
            .flow
            .challenge_over()
            .as_ref()
            .expect("the comparison")
            .record
            .mirror
            .expect("its result");
        let save = format!("{:?}", s.keeper.save);
        let mine = format!("{:?}", s.flow.run());
        let journal = s.journal().clone();
        s.start_watch();
        assert!(s.mirror.watching() && s.screen == Screen::Map);
        assert_eq!(watch(&mut s), bot, "seed {seed}");
        assert!(!s.mirror.watching() && s.screen == Screen::ChallengeOver);
        assert_eq!(format!("{:?}", s.keeper.save), save);
        assert_eq!(format!("{:?}", open(&dir).keeper.save), save);
        assert_eq!(format!("{:?}", s.flow.run()), mine);
        assert_eq!(s.journal(), &journal);
        assert!(s.can_watch(), "it can be watched again");
    }
}

#[test]
fn stopping_in_a_fight_brings_the_comparison_back() {
    let dir = Folder::new("watch-stop");
    let mut s = over(&dir, 5);
    let mine = format!("{:?}", s.flow.run());
    s.start_watch();
    while s.screen != Screen::Fight {
        let _ = s.watch_step();
    }
    let _ = s.watch_step();
    s.stop_watch();
    assert!(!s.mirror.watching() && s.bout.game().is_none());
    assert_eq!(s.screen, Screen::ChallengeOver);
    assert_eq!(format!("{:?}", s.flow.run()), mine);
}

#[test]
fn a_result_of_another_game_is_not_watched() {
    let dir = Folder::new("watch-stamp");
    let mut s = over(&dir, 5);
    s.flow
        .challenge_over_mut()
        .expect("the comparison")
        .record
        .stamp
        .bot += 1;
    assert!(!s.can_watch());
    s.start_watch();
    assert!(!s.mirror.watching());
}
