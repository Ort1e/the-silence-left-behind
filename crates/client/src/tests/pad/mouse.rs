//! The ring and the pointer: one at a time.

use super::walk::menu;
use super::*;
use crate::input::pad::Cursor;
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
