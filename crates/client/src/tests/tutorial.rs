//! The first-fight tutorial: offered once, skipped at any step, finished, replayed.

use super::guide::click_move;
use super::kit::{drawn, go, key, screen};
use super::{app, fight, test_content};
use crate::input::roles::Role;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target, Watch};
use bevy::prelude::*;
use presenter::Screen;
use presenter::nav::Sheet;

/// A player who has not seen the tutorial, at the menu.
fn fresh() -> App {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    fight(&mut app).session.keeper.save.progress.tutorial_done = false;
    app
}

/// At the offer, then in the tutorial.
fn playing() -> App {
    let mut app = fresh();
    go(&mut app, Go::Nav(NavGo::NewRun));
    go(&mut app, Go::Nav(NavGo::PlayTutorial));
    assert!(fight(&mut app).session.tutorialing());
    app
}

fn done(app: &mut App) -> bool {
    fight(app).session.tutorial_done()
}

#[test]
fn the_offer_comes_once_and_skipping_it_goes_to_new_run() {
    let mut app = fresh();
    go(&mut app, Go::Nav(NavGo::NewRun));
    assert_eq!(screen(&mut app), Screen::TutorialOffer);
    assert!(!done(&mut app));
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::NewRun);
    assert!(done(&mut app));
    // Not offered again.
    key(&mut app, Role::Back.key());
    go(&mut app, Go::Nav(NavGo::NewRun));
    assert_eq!(screen(&mut app), Screen::NewRun);
}

#[test]
fn back_on_the_offer_declines_it() {
    let mut app = fresh();
    go(&mut app, Go::Nav(NavGo::NewRun));
    key(&mut app, Role::Back.key());
    assert_eq!(screen(&mut app), Screen::NewRun);
    assert!(done(&mut app));
}

#[test]
fn the_button_and_back_skip_at_every_step() {
    for by_button in [true, false] {
        let mut app = playing();
        assert_eq!(screen(&mut app), Screen::Fight);
        // One own step in first, so it is not only the first one.
        if let Some(i) = fight(&mut app).session.demo_move() {
            fight(&mut app).session.apply(i);
        }
        assert!(
            fight(&mut app)
                .session
                .demo_hint()
                .is_some_and(|h| !h.is_empty())
        );
        app.update();
        if by_button {
            assert!(drawn(&mut app, Go::Watch(Watch::Stop)), "the Skip button");
            go(&mut app, Go::Watch(Watch::Stop));
        } else {
            key(&mut app, Role::Back.key());
        }
        assert!(!fight(&mut app).session.tutorialing());
        assert_eq!(screen(&mut app), Screen::NewRun);
        assert!(done(&mut app));
    }
}

/// Every step by clicks, as a player: only what the step's move points at answers them.
#[test]
fn finishing_goes_on_to_new_run() {
    let mut app = playing();
    let mut read = 0;
    for _ in 0..200 {
        if !fight(&mut app).session.tutorialing() || fight(&mut app).session.tutorial_finished() {
            break;
        }
        {
            let mut f = fight(&mut app);
            if f.session.tutorial_reading() {
                read += 1;
                f.click(Target::TutorialRead);
            } else if let Some(i) = f.session.demo_move().filter(|_| !f.playback.playing()) {
                let hint = f.session.demo_hint();
                assert_eq!(click_move(&mut f, i), None, "{hint:?}");
            } else if f.session.bout.busy() {
                f.click(Target::Next);
            }
        }
        app.update();
    }
    assert_eq!(read, 6, "the steps to read");
    // The last move won: the tutorial ends by itself once the fight is shown.
    for _ in 0..50 {
        if !fight(&mut app).session.tutorialing() {
            break;
        }
        app.update();
    }
    assert_eq!(screen(&mut app), Screen::NewRun);
    assert!(done(&mut app));
}

#[test]
fn it_is_replayed_from_the_menu_and_from_the_help() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    assert!(done(&mut app));
    go(&mut app, Go::Nav(NavGo::Tutorial));
    assert!(fight(&mut app).session.tutorialing());
    go(&mut app, Go::Watch(Watch::Stop));
    assert_eq!(screen(&mut app), Screen::Menu);
    go(&mut app, Go::Nav(NavGo::Guide));
    go(&mut app, Go::Nav(NavGo::GuideContents));
    go(&mut app, Go::Nav(NavGo::Tutorial));
    assert!(fight(&mut app).session.tutorialing());
    go(&mut app, Go::Watch(Watch::Stop));
    assert!(fight(&mut app).session.nav.has(Sheet::Guide));
}
