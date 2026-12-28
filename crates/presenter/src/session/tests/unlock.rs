//! What wins unlock, kept in the save, and what a run gets from it.

use super::*;
use crate::save::tests::Folder;
use crate::view::{collection, page_count, playable};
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
    assert_eq!(s.keeper.save.progress.unlocked, [requiem]);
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
    let power = |id: &str| Some(Unlock::Power(id.to_owned()));
    // Lychgate is playable from the start: no Doctrine to unlock after Requiem.
    let wanted = [
        power("finale"),
        power("interlude"),
        power("requiem"),
        None,
        None,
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
        assert_eq!(s.flow.unlocked(), want.as_ref(), "run {runs}");
        let mut again = Session::new(test_content().clone(), None);
        again.keep_in(dir.store());
        assert_eq!(again.keeper.save.progress.unlocked.len(), (runs + 1).min(3));
        s.open_menu();
        assert!(s.flow.unlocked().is_none());
    }
}

/// Content in which a new save can play Dirgewrought only.
fn locked_content() -> Content {
    let mut c = test_content().clone();
    c.rules.doctrines_at_start = vec!["dirgewrought".to_owned()];
    c
}

#[test]
fn a_locked_class_is_refused_and_hidden_until_its_unlock() {
    let mut s = Session::new(locked_content(), None);
    s.setup.archetype = "lychgate".to_owned();
    s.setup.seed = "3".to_owned();
    s.start_run();
    assert!(s.setup.error.is_some(), "a locked class starts no run");
    assert!(s.flow.run().is_none());
    let names = |s: &Session| -> Vec<String> { playable(s).iter().map(|a| a.id.clone()).collect() };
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

#[test]
fn a_new_save_starts_on_the_first_class_and_can_play_lychgate() {
    let mut s = Session::new(test_content().clone(), None);
    assert_eq!(s.setup.archetype, "dirgewrought");
    s.setup.archetype = "lychgate".to_owned();
    s.setup.seed = "3".to_owned();
    s.start_run();
    assert!(s.error.is_none(), "{:?}", s.error);
    assert!(s.flow.run().is_some());
}
