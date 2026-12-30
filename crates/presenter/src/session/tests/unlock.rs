//! What wins unlock, kept in the save, and what a run gets from it.

use super::*;
use crate::save::tests::Folder;
use crate::view::{collection, page_count, playable};
use duel_core::Outcome;
use duel_core::run::Unlock;

#[test]
fn unlocks_the_data_does_not_know_are_dropped() {
    let dir = Folder::new("unlocks-unknown");
    dir.put(
        "(version: 2, progress: (unlocked: [Power(\"gone\"), Power(\"requiem\"), Doctrine(\"nobody\")]))",
    );
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    assert!(s.keeper.notice.is_none(), "{:?}", s.keeper.notice);
    let requiem = Unlock::Power("requiem".to_owned());
    // An older save: it also keeps Lychgate.
    let lychgate = Unlock::Doctrine("lychgate".to_owned());
    assert_eq!(s.keeper.save.progress.unlocked, [requiem, lychgate]);
}

/// Plays a run of this seed to its end, every fight won at once.
fn win_run(s: &mut Session, seed: u64) {
    s.setup.seed = seed.to_string();
    s.start_run();
    while s.screen != Screen::RunOver {
        match s.screen {
            Screen::Map => {
                let node = s.flow.run().expect("a run").choices()[0];
                s.pick_node(node);
            }
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => s.take_rewards(),
            Screen::Chest => s.leave_chest(),
            Screen::Shop => s.leave_shop(),
            Screen::Rest => play_rest(s),
            Screen::Event => play_event(s),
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
fn each_win_unlocks_the_next_power_then_nothing() {
    let dir = Folder::new("unlocks-wins");
    let power = |id: &str| Unlock::Power(id.to_owned());
    let lychgate = Unlock::Doctrine("lychgate".to_owned());
    // The first run also opens Lychgate, so no Doctrine is left after Requiem.
    let wanted = [
        vec![power("finale"), lychgate],
        vec![power("interlude")],
        vec![power("requiem")],
        vec![],
        vec![],
    ];
    for (runs, want) in wanted.into_iter().enumerate() {
        let mut s = Session::new(test_content().clone(), None);
        s.keep_in(dir.store());
        win_run(&mut s, 20 + runs as u64);
        let run = s.flow.run().expect("a run");
        assert_eq!(run.powers[0], "overture");
        assert_eq!(run.unlockable[0], "cadenza", "unlocked by a new save");
        assert_eq!(
            run.unlockable.len(),
            (runs + 1).min(4),
            "what the save had at the start"
        );
        assert_eq!(s.flow.unlocked(), want, "run {runs}");
        let mut again = Session::new(test_content().clone(), None);
        again.keep_in(dir.store());
        // The powers, and Lychgate.
        assert_eq!(
            again.keeper.save.progress.unlocked.len(),
            (runs + 1).min(3) + 1
        );
        s.open_menu();
        assert!(s.flow.unlocked().is_empty());
    }
}

fn names(s: &Session) -> Vec<String> {
    playable(s).iter().map(|a| a.id.clone()).collect()
}

#[test]
fn a_locked_class_is_refused_and_hidden_until_its_unlock() {
    let mut s = Session::new(test_content().clone(), None);
    assert_eq!(s.setup.archetype, "dirgewrought");
    s.setup.archetype = "lychgate".to_owned();
    s.setup.seed = "3".to_owned();
    s.start_run();
    assert!(s.setup.error.is_some(), "a locked class starts no run");
    assert!(s.flow.run().is_none());
    assert_eq!(names(&s), ["dirgewrought"]);
    let pages = |s: &Session| collection(s).pages.len();
    let locked = pages(&s);
    s.keeper
        .save
        .progress
        .unlocked
        .push(Unlock::Doctrine("lychgate".to_owned()));
    assert_eq!(names(&s), ["dirgewrought", "lychgate"]);
    assert_eq!(pages(&s), locked + 1);
    assert_eq!(page_count(&s), pages(&s));
}

/// Plays a run until its first fight, and loses it.
fn lose_run(s: &mut Session) {
    s.setup.seed = "3".to_owned();
    s.start_run();
    while s.screen == Screen::Map {
        let node = s.flow.run().expect("a run").choices()[0];
        s.pick_node(node);
        if s.screen == Screen::Event {
            play_event(s);
        }
    }
    assert_eq!(s.screen, Screen::Fight);
    s.finish_run(Outcome::Lost, 0);
    assert_eq!(s.screen, Screen::RunOver, "{:?}", s.error);
}

#[test]
fn a_first_run_lost_opens_lychgate_and_a_reset_closes_it() {
    let dir = Folder::new("unlocks-lost");
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    lose_run(&mut s);
    let lychgate = [Unlock::Doctrine("lychgate".to_owned())];
    assert_eq!(s.flow.unlocked(), lychgate);
    assert_eq!(names(&s), ["dirgewrought", "lychgate"]);
    let best = s.keeper.save.progress.best.get("dirgewrought");
    assert!(best.is_some_and(|r| !r.won), "{best:?}");
    s.setup.archetype = "lychgate".to_owned();
    s.reset_progress();
    assert_eq!(names(&s), ["dirgewrought"]);
    s.open_new_run();
    assert_eq!(
        s.setup.archetype, "dirgewrought",
        "not left on a closed one"
    );
}

#[test]
fn a_run_given_up_opens_nothing() {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "3".to_owned();
    s.start_run();
    s.abandon();
    assert_eq!(names(&s), ["dirgewrought"]);
}

#[test]
fn an_older_save_keeps_lychgate() {
    let dir = Folder::new("unlocks-older");
    dir.put("(version: 2, progress: (unlocked: [Power(\"requiem\")]))");
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    assert_eq!(names(&s), ["dirgewrought", "lychgate"]);
}
