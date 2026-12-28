//! The run-menu button: the run's tools behind it, on the map and in a fight.

use super::{app, fight, start, test_content};
use crate::layout::Layout;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, RunGo, Target};
use crate::tests::kit::{go, run};
use bevy::prelude::{GlobalZIndex, With};

#[test]
fn the_tools_open_over_the_map_and_a_pick_or_esc_closes_them() {
    let mut app = run(7);
    go(&mut app, Go::Over(OverGo::RunMenu));
    let f = fight(&mut app);
    assert!(f.run_menu_over() && f.frozen());
    let items: Vec<Target> = f.run_menu_items().into_iter().map(|(_, t)| t).collect();
    assert!(items.contains(&Target::Screen(Go::Nav(NavGo::Options))));
    // The wide run bar has these: the menu does not list them twice.
    for bar in [
        Go::Over(OverGo::Log),
        Go::Over(OverGo::Deck),
        Go::Nav(NavGo::Guide),
        Go::Run(RunGo::Inventory),
    ] {
        assert!(!items.contains(&Target::Screen(bar)), "{bar:?}");
    }
    // A phone's bar has no powers: its menu does.
    let mut f = fight(&mut app);
    f.set_layout(Layout::Compact);
    assert!(
        f.run_menu_items()
            .iter()
            .any(|i| i.1 == Target::Screen(Go::Run(RunGo::Inventory)))
    );
    f.set_layout(Layout::Wide);
    // Esc closes them only: no pause.
    fight(&mut app).key(Key::Cancel);
    app.update();
    let f = fight(&mut app);
    assert!(!f.run_menu_over() && !f.session.paused());
    go(&mut app, Go::Over(OverGo::Deck));
    let f = fight(&mut app);
    assert!(!f.run_menu_over() && f.deck_over());
}

#[test]
fn the_fight_waits_under_the_tools_and_the_sound_is_among_them() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), false).instant());
    go(&mut app, Go::Over(OverGo::RunMenu));
    assert!(!fight(&mut app).answers(Target::EndTurn));
    let muted = fight(&mut app).muted();
    fight(&mut app).click(Target::Mute);
    app.update();
    let f = fight(&mut app);
    assert!(f.muted() != muted && !f.run_menu_over());
    // A key does what it does, and closes them.
    go(&mut app, Go::Over(OverGo::RunMenu));
    fight(&mut app).key(Key::Log);
    app.update();
    let f = fight(&mut app);
    assert!(!f.run_menu_over() && f.log_over());
}

#[test]
fn the_tools_over_the_map_keep_the_board_hidden() {
    let mut app = run(7);
    app.update();
    let hidden = |app: &mut bevy::app::App| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<&GlobalZIndex, With<crate::look::backdrop::Backdrop>>();
        q.single(w).expect("the backdrop").0 > 0
    };
    assert!(hidden(&mut app));
    go(&mut app, Go::Over(OverGo::RunMenu));
    app.update();
    assert!(hidden(&mut app));
}

#[test]
fn the_backdrop_takes_the_light_of_the_biome() {
    let mut app = run(7);
    app.update();
    let light = |app: &mut bevy::app::App| {
        let w = app.world_mut();
        let mut q =
            w.query_filtered::<&bevy::prelude::BackgroundGradient, With<crate::look::backdrop::Backdrop>>();
        q.single(w).expect("the backdrop").clone()
    };
    let forest = light(&mut app);
    let mut f = fight(&mut app);
    f.session.flow.run_mut().expect("a run").biome = 1;
    // Drawn again, as after any action.
    f.touched();
    app.update();
    assert!(light(&mut app) != forest);
}
