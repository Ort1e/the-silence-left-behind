//! Which classes a save sees: the new run's class row, and the unlock told at the end of a won run.

use super::kit::texts;
use super::{app, fight, test_content};
use crate::input::Clickable;
use crate::state::Fight;
use crate::target::{Go, SetupGo, Target};
use bevy::prelude::*;
use duel_core::Content;
use duel_core::run::{RunState, Unlock};
use presenter::Screen;

fn classes_shown(app: &mut App) -> usize {
    let w = app.world_mut();
    let mut q = w.query::<&Clickable>();
    let class = |c: &&Clickable| matches!(c.0, Target::Screen(Go::Setup(SetupGo::Class(_))));
    q.iter(w).filter(class).count()
}

fn new_run(c: Content, french: bool) -> App {
    let mut f = Fight::open(c, true).instant();
    f.session.keeper.save.progress.tutorial_done = true;
    f.session
        .set_analytics(presenter::save::AnalyticsConsent::Declined);
    if french {
        f.session.switch_language();
    }
    f.session.open_new_run();
    let mut app = app(f);
    app.update();
    app
}

fn open() -> Content {
    let mut c = test_content().clone();
    c.rules.doctrines_at_start = c.rules.doctrines.clone();
    c.rules.doctrines_after_first_run = Vec::new();
    c
}

#[test]
fn the_new_run_lists_the_classes_the_save_can_play() {
    let mut all = new_run(open(), false);
    assert_eq!(classes_shown(&mut all), 2);
    let mut one = new_run(test_content().clone(), false);
    assert_eq!(classes_shown(&mut one), 1, "the locked class is not listed");
    let f = fight(&mut one);
    assert!(f.can(Go::Setup(SetupGo::Class(0))));
    assert!(!f.can(Go::Setup(SetupGo::Class(1))), "and cannot be chosen");
}

#[test]
fn a_won_run_tells_the_doctrine_it_unlocked() {
    for (french, wanted) in [
        (false, "New Doctrine unlocked: Lychgate"),
        (true, "Nouvelle Doctrine débloquée : "),
    ] {
        {
            let mut f = Fight::open(test_content().clone(), true).instant();
            if french {
                f.session.switch_language();
            }
            f.session.setup.seed = "5".into();
            f.session.start_run();
            f.session.flow.run_mut().expect("a run").state = RunState::Won;
            f.session.screen = Screen::RunOver;
            f.session
                .flow
                .set_unlocked(vec![Unlock::Doctrine("lychgate".into())]);
            let mut app = app(f);
            app.update();
            let shown = texts(&mut app);
            assert!(shown.iter().any(|t| t.contains(wanted)), "{shown:?}");
            let title = if french {
                "La Veilleuse"
            } else {
                "The Watcher"
            };
            assert!(shown.iter().any(|t| t == title), "they arrive: {shown:?}");
        }
    }
}

#[test]
fn an_end_that_unlocks_no_doctrine_brings_nobody() {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.session.setup.seed = "5".into();
    f.session.start_run();
    f.session.flow.run_mut().expect("a run").state = RunState::Lost;
    f.session.screen = Screen::RunOver;
    let mut app = app(f);
    app.update();
    let shown = texts(&mut app);
    assert!(!shown.iter().any(|t| t == "The Watcher"), "{shown:?}");
}

/// A click that names a list place that is gone (a stale index) changes nothing and does not panic.
#[test]
fn a_stale_index_does_nothing() {
    let mut app = new_run(test_content().clone(), false);
    let setup = |app: &mut App| {
        let s = &fight(app).session.setup;
        (s.archetype.clone(), s.enemy.clone(), s.rewards.len())
    };
    let before = setup(&mut app);
    for go in [
        Go::Setup(SetupGo::Class(99)),
        Go::Setup(SetupGo::Enemy(99)),
        Go::Setup(SetupGo::AddCard(99)),
    ] {
        assert!(!fight(&mut app).can(go), "{go:?}");
        fight(&mut app).click(Target::Screen(go));
    }
    assert_eq!(setup(&mut app), before);
}
