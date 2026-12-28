//! The first-fight tutorial with a controller: Skip and every step are reached on the wide and the
//! phone layout, in both languages.

use super::walk::go;
use super::*;
use crate::layout::Layout;
use crate::target::{Go, NavGo, Target, Watch};
use crate::tests::kit::{all_reached, drawn};
use duel_core::Lang;
use presenter::Screen;

/// A player who has not seen the tutorial, at the menu, with the pad shown.
fn fresh(size: (u32, u32)) -> (App, Entity) {
    let (mut app, pad) = laid_out_in(Fight::open(test_content().clone(), true).instant(), size);
    // The tutorial is offered once: this player has not seen it.
    fight(&mut app).session.keeper.save.progress.tutorial_done = false;
    press(&mut app, pad, GamepadButton::DPadDown);
    (app, pad)
}

/// The offer, then the tutorial, on screen.
fn playing(app: &mut App, pad: Entity) {
    go(app, pad, Go::Nav(NavGo::NewRun));
    assert_eq!(fight(app).session.screen, Screen::TutorialOffer);
    all_reached(app, "tutorial offer");
    go(app, pad, Go::Nav(NavGo::PlayTutorial));
    assert!(fight(app).session.tutorialing());
    assert_eq!(fight(app).session.screen, Screen::Fight);
}

/// On both layouts and in both languages, the controller reaches Skip and every step of the tutorial.
#[test]
fn a_controller_reaches_skip_and_every_step() {
    for (size, layout) in [((1920, 1080), Layout::Wide), ((844, 390), Layout::Compact)] {
        for lang in Lang::ALL {
            let label = format!("{layout:?} {lang:?}");
            let (mut app, pad) = fresh(size);
            assert_eq!(fight(&mut app).layout, layout);
            while fight(&mut app).session.lang() != lang {
                fight(&mut app).session.switch_language();
            }
            playing(&mut app, pad);
            let mut steps = 0;
            for _ in 0..200 {
                if !fight(&mut app).session.tutorialing()
                    || fight(&mut app).session.tutorial_finished()
                {
                    break;
                }
                steps += 1;
                assert!(steps < 50, "{label}: the tutorial never ends");
                all_reached(&mut app, &label);
                assert!(
                    drawn(&mut app, Go::Watch(Watch::Stop)),
                    "{label}: no Skip button"
                );
                if fight(&mut app).session.tutorial_reading() {
                    fight(&mut app).click(Target::TutorialRead);
                } else if let Some(i) = fight(&mut app).session.demo_move() {
                    fight(&mut app).session.apply(i);
                }
                app.update();
            }
            assert!(
                steps >= 4,
                "{label}: only {steps} steps, expected at least 4"
            );
        }
    }
}

/// The controller skips the tutorial from a step that is not the first one, on both layouts.
#[test]
fn a_controller_skips_at_a_step() {
    for size in [(1920, 1080), (844, 390)] {
        let (mut app, pad) = fresh(size);
        playing(&mut app, pad);
        // One own step in first, so it is not only the first one.
        if let Some(i) = fight(&mut app).session.demo_move() {
            fight(&mut app).session.apply(i);
            app.update();
        }
        all_reached(&mut app, "tutorial step");
        // The Skip button is reached with the D-pad and pressed.
        go(&mut app, pad, Go::Watch(Watch::Stop));
        assert!(!fight(&mut app).session.tutorialing());
        assert_eq!(fight(&mut app).session.screen, Screen::NewRun);
        assert!(fight(&mut app).session.tutorial_done());
    }
}

/// B (the Back role) skips the tutorial, on both layouts.
#[test]
fn b_skips_the_tutorial() {
    for size in [(1920, 1080), (844, 390)] {
        let (mut app, pad) = fresh(size);
        playing(&mut app, pad);
        press(&mut app, pad, GamepadButton::East);
        assert!(!fight(&mut app).session.tutorialing());
        assert_eq!(fight(&mut app).session.screen, Screen::NewRun);
        assert!(fight(&mut app).session.tutorial_done());
    }
}
