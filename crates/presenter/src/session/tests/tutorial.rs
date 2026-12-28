//! The first-fight tutorial: offered once, skippable, replayable, and playable with only the guided moves.

use super::*;
use crate::save::Progress;

fn fresh() -> Session {
    Session::new(test_content().clone(), None)
}

/// Plays the guided moves until the scenario is over; false if a step had no move to make.
fn play_guided(s: &mut Session) -> bool {
    for _ in 0..200 {
        if s.tutorial_finished() {
            return true;
        }
        if s.tutorial_reading() {
            s.tutorial_read();
            continue;
        }
        if s.bout.busy() {
            s.next();
            continue;
        }
        let Some(i) = s.demo_move() else {
            return false;
        };
        s.apply(i);
    }
    false
}

#[test]
fn the_flag_is_false_by_default_and_an_old_save_loads() {
    assert!(!fresh().tutorial_done());
    let old: Progress = ron::from_str("(revealed: [], unlocked: [], seen: [])").unwrap();
    assert!(!old.tutorial_done);
}

#[test]
fn the_offer_shows_once_until_declined() {
    let mut s = fresh();
    s.open_new_run();
    assert!(s.tutorial_offered());
    s.decline_tutorial();
    assert!(s.tutorial_done() && s.screen == Screen::NewRun);
    s.open_menu();
    s.open_new_run();
    assert!(!s.tutorial_offered() && s.screen == Screen::NewRun);
}

#[test]
fn finishing_sets_the_flag_and_goes_to_new_run() {
    let mut s = fresh();
    s.open_new_run();
    s.start_tutorial();
    assert!(s.tutorialing() && s.screen == Screen::Fight && !s.tutorial_done());
    assert!(play_guided(&mut s), "a step has no move");
    s.end_tutorial();
    assert!(!s.tutorialing() && s.tutorial_done() && s.screen == Screen::NewRun);
}

#[test]
fn skipping_sets_the_flag_at_any_step() {
    let mut s = fresh();
    s.open_new_run();
    s.start_tutorial();
    s.end_tutorial();
    assert!(s.tutorial_done() && s.screen == Screen::NewRun && s.bout.game().is_none());
}

#[test]
fn it_can_be_replayed_and_returns_where_it_started() {
    let mut s = fresh();
    s.keeper.save.progress.tutorial_done = true;
    s.open_menu();
    s.start_tutorial();
    assert!(s.tutorialing());
    assert!(play_guided(&mut s));
    s.end_tutorial();
    assert!(s.screen == Screen::Menu && s.tutorial_done());
}

/// Gate A first-run check (`docs/plans/launch.md`): from a fresh save at the menu, a first playable
/// fight is reached in few inputs, without opening Help.
#[test]
fn a_first_run_reaches_a_playable_fight_in_few_inputs() {
    // Through the tutorial: it is the first fight, guided move by move.
    let mut s = fresh();
    assert_eq!(s.screen, Screen::Menu);
    let mut inputs = 0;
    s.open_new_run();
    inputs += 1;
    assert!(s.tutorial_offered(), "the offer comes first");
    s.start_tutorial();
    inputs += 1;
    assert!(s.tutorialing() && s.screen == Screen::Fight);
    assert!(s.bout.game().is_some(), "a playable fight");
    assert!(s.tutorial_reading(), "it starts by explaining");
    assert!(inputs <= 3, "{inputs} inputs to the tutorial fight");

    // Without the tutorial: declined, then a run to its first fight.
    let mut s = fresh();
    s.open_new_run();
    s.decline_tutorial();
    assert_eq!(s.screen, Screen::NewRun);
    s.setup.seed = "42".into();
    s.start_run();
    assert_eq!(s.screen, Screen::Map);
    let run = s.flow.run().expect("a run");
    let kind = |n| run.map.node(n).map(|n| n.kind);
    let node = run
        .choices()
        .into_iter()
        .find(|&n| kind(n) == Some(duel_core::run::NodeKind::Fight))
        .expect("a fight on the first floor");
    s.pick_node(node);
    assert_eq!(s.screen, Screen::Fight);
    assert!(s.bout.game().is_some(), "a playable fight");
}

#[test]
fn the_french_tutorial_translates_every_action() {
    let mut s = fresh();
    s.switch_language();
    s.open_new_run();
    s.start_tutorial();
    let mut hints = Vec::new();
    for _ in 0..200 {
        if let Some(hint) = s.demo_hint() {
            hints.push(hint);
        }
        if s.tutorial_reading() {
            s.tutorial_read();
            continue;
        }
        if s.bout.busy() {
            s.next();
            continue;
        }
        let Some(i) = s.demo_move() else { break };
        s.apply(i);
    }
    let hints = hints.join("\n");
    for verb in ["Invoquer", "Fin du tour", "Activer", "Attaquer"] {
        assert!(hints.contains(verb), "{verb} missing from {hints}");
    }
    for english in ["Normal summon", "End turn", "Activate", "Attack"] {
        assert!(!hints.contains(english), "{english} left in {hints}");
    }
}

#[test]
fn a_move_off_the_script_is_refused_and_every_step_has_its_line() {
    let mut s = fresh();
    s.open_new_run();
    s.start_tutorial();
    while s.tutorial_reading() {
        assert!(s.demo_move().is_none() && s.demo_hint().is_some_and(|h| !h.is_empty()));
        s.tutorial_read();
    }
    let wanted = s.demo_move().unwrap();
    let other = (0..s.bout.game().unwrap().legal_actions().len()).find(|&i| i != wanted);
    if let Some(i) = other {
        s.apply(i);
        assert!(s.error.is_some() && s.demo_move() == Some(wanted));
    }
    for _ in 0..5 {
        assert!(s.demo_hint().is_some_and(|h| !h.trim().is_empty()));
        let Some(i) = s.demo_move() else { break };
        s.apply(i);
    }
}
