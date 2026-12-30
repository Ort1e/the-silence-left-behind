//! The Traveler button: the page on the map, only read over a stop or a fight.

use super::kit::{go, in_fight_bar, run, walk_to_fight};
use super::{app, fight, test_content};
use crate::input::Clickable;
use crate::state::Fight;
use crate::target::{Go, Key, OverGo, RunGo, Target};
use bevy::prelude::{App, Entity};
use presenter::Screen;

/// A run with a point to place and a piece in the bag.
fn geared() -> App {
    let mut app = run(7);
    let mut f = fight(&mut app);
    let run = f.session.flow.run_mut().expect("a run");
    run.stats.points = 1;
    run.gear.worn = vec!["road_knife".to_owned()];
    run.gear.bag = vec!["storm_lamp".to_owned()];
    f.touched();
    app.update();
    app
}

fn key(app: &mut App, k: Key) {
    fight(app).key(k);
    app.update();
}

/// Has the fight's bar the button? The bar is there from the menu on, before any run.
fn in_bar(app: &mut App) -> bool {
    let w = app.world_mut();
    let mut q = w.query::<(Entity, &Clickable)>();
    let button = Target::Screen(Go::Over(OverGo::Traveler));
    let mut there = q.iter(w).filter(|(_, c)| c.0 == button);
    there.any(|(e, _)| in_fight_bar(w, e))
}

#[test]
fn on_the_map_the_button_opens_the_page_and_leaves_it() {
    let mut app = geared();
    key(&mut app, Key::Traveler);
    assert_eq!(fight(&mut app).session.screen, Screen::Traveler);
    assert!(fight(&mut app).answers(Target::Screen(Go::Run(RunGo::Stat(0)))));
    key(&mut app, Key::Traveler);
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
}

#[test]
fn in_a_fight_the_page_is_read_and_changes_nothing() {
    let mut app = geared();
    walk_to_fight(&mut app, 0);
    app.update();
    assert!(in_bar(&mut app), "the button of the fight's bar");
    let was = fight(&mut app)
        .session
        .flow
        .run()
        .expect("a run")
        .gear
        .clone();
    key(&mut app, Key::Traveler);
    assert!(fight(&mut app).traveler_over() && fight(&mut app).frozen());
    let changes = [
        RunGo::Stat(0),
        RunGo::Piece(0),
        RunGo::Piece(3),
        RunGo::PlacePoint,
        RunGo::ChangeGear,
    ];
    for x in changes {
        assert!(
            !fight(&mut app).answers(Target::Screen(Go::Run(x))),
            "{x:?}"
        );
    }
    // Its branches are read too, and closed first.
    go(&mut app, Go::Run(RunGo::Tree));
    for i in 0..3 {
        let branch = Target::Screen(Go::Run(RunGo::TreeBranch(i)));
        assert!(!fight(&mut app).answers(branch), "branch {i}");
    }
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).traveler_over());
    key(&mut app, Key::Cancel);
    let f = fight(&mut app);
    assert!(!f.traveler_over() && !f.frozen());
    assert!(f.session.flow.run().expect("a run").gear == was);
}

#[test]
fn a_fight_outside_a_run_has_no_traveler() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), super::start(c, &enemy, 3, false), false).instant());
    app.update();
    assert!(!fight(&mut app).answers(Target::Screen(Go::Over(OverGo::Traveler))));
}

/// The two pages about powers lead to each other, and say so.
#[test]
fn powers_and_branches_lead_to_each_other() {
    let mut app = geared();
    go(&mut app, Go::Run(RunGo::Inventory));
    assert_eq!(fight(&mut app).session.screen, Screen::Inventory);
    go(&mut app, Go::Run(RunGo::Tree));
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Traveler);
    assert!(f.session.pages.tree().is_some());
    go(&mut app, Go::Run(RunGo::Inventory));
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Inventory);
    assert!(f.session.pages.tree().is_none());
    key(&mut app, Key::Cancel);
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
}
