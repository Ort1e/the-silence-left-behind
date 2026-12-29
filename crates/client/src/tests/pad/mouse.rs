//! The ring and the pointer: one at a time.

use super::walk::menu;
use super::*;
use crate::input::pad::Cursor;
use crate::target::{Go, NavGo, SetupGo};
use bevy::window::PrimaryWindow;
use presenter::Screen;

/// The ring shows with the controller only: the mouse takes it away, the next push brings it back
/// without clicking anything.
#[test]
fn the_mouse_hides_the_focus() {
    let (mut app, pad) = menu();
    let rings = |app: &mut App| {
        let w = app.world_mut();
        w.query::<&Cursor>().iter(w).count()
    };
    assert_eq!(rings(&mut app), 1);
    assert!(fight(&mut app).digit_pad(), "the seed gets its buttons");
    for x in [100.0, 300.0] {
        let w = app.world_mut();
        let mut q = w.query_filtered::<&mut Window, With<PrimaryWindow>>();
        let mut window = q.single_mut(w).expect("a window");
        window.set_cursor_position(Some(Vec2::new(x, 100.0)));
        frames(&mut app, 2);
    }
    assert_eq!((rings(&mut app), focused(&app)), (0, None));
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(rings(&mut app), 1);
    assert_eq!(
        fight(&mut app).session.screen,
        Screen::Menu,
        "nothing clicked"
    );
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(fight(&mut app).session.screen, Screen::NewRun);
}

#[test]
fn the_seed_is_typed_on_screen() {
    let (mut app, _) = menu();
    let mut f = fight(&mut app);
    f.click(Target::Screen(Go::Nav(NavGo::NewRun)));
    for _ in 0..25 {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedErase)));
    }
    assert_eq!(f.session.setup.seed, "");
    assert!(!f.can(Go::Setup(SetupGo::StartRun)), "no seed yet");
    for d in [4, 2] {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedDigit(d))));
    }
    assert_eq!(f.session.setup.seed, "42");
    f.click(Target::Screen(Go::Setup(SetupGo::SeedErase)));
    assert_eq!(f.session.setup.seed, "4");
    for _ in 0..25 {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedDigit(1))));
    }
    assert_eq!(f.session.setup.seed.len(), 20);
}
