//! The answers setting: the windows it skips are passed by the session, recorded, and the fight replays the same.

use super::save::open;
use super::*;
use crate::save::tests::Folder;
use duel_core::record::Move;

/// Plays a single fight to its end, the bot picking. Returns (windows shown, windows passed by the session).
fn play_with(seed: u64, answers: Answers) -> (Session, usize, usize) {
    let mut s = Session::new(test_content().clone(), Some(seed));
    s.set_answers(answers);
    let (mut shown, mut mine) = (0, 0);
    for _ in 0..20000 {
        let Some(g) = s.bout.game().filter(|g| g.outcome().is_none()) else {
            break;
        };
        if g.window().is_some() && g.prompt().is_none() {
            shown += 1;
            assert_ne!(answers, Answers::Never, "seed {seed}: a window shown");
            if answers == Answers::WorthIt {
                assert!(g.worth_answering(), "seed {seed}: {:?}", g.window());
            }
        }
        if g.busy() {
            s.next();
        } else {
            let index = duel_core::bot::pick(g);
            s.apply(index);
            mine += 1;
            assert!(s.error.is_none(), "seed {seed}: {:?}", s.error);
        }
    }
    let record = s.bout.record().expect("a record");
    let acts = record
        .moves
        .iter()
        .filter(|m| matches!(m, Move::Act(_)))
        .count();
    let again = record.replay(&s.content).expect("replays");
    assert_eq!(
        again.log(),
        s.bout.game().expect("a fight").log(),
        "seed {seed}"
    );
    (s, shown, acts - mine)
}

#[test]
fn never_passes_every_window_and_records_the_pass() {
    let passed: usize = (0..6).map(|seed| play_with(seed, Answers::Never).2).sum();
    assert!(passed > 0, "no window in these fights: pick other seeds");
}

#[test]
fn worth_it_shows_only_the_windows_worth_answering() {
    let (mut shown, mut passed) = (0, 0);
    for seed in 0..16 {
        let (_, s, p) = play_with(seed, Answers::WorthIt);
        shown += s;
        passed += p;
    }
    assert!(passed > 0, "no window skipped: pick other seeds");
    assert!(shown > 0, "no window shown: pick other seeds");
}

#[test]
fn always_passes_nothing() {
    let mut shown = 0;
    for seed in 0..6 {
        let (_, s, passed) = play_with(seed, Answers::Always);
        assert_eq!(passed, 0, "seed {seed}");
        shown += s;
    }
    assert!(shown > 0, "no window in these fights: pick other seeds");
}

/// The button cycles; the setting is written at once and the next session starts with it.
#[test]
fn the_answers_setting_is_saved() {
    let dir = Folder::new("session-answers");
    let mut s = open(&dir);
    assert_eq!(s.settings().answers, Answers::Always, "the default");
    s.next_answers();
    assert_eq!(s.settings().answers, Answers::WorthIt);
    s.next_answers();
    assert_eq!(open(&dir).settings().answers, Answers::Never);
    s.next_answers();
    assert_eq!(s.settings().answers, Answers::Always);
}
