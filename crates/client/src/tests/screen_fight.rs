//! A screen over the fight freezes it and fades in; a fight starts from setup, or says why it cannot.

use super::kit::{go, layers, run, walk_to_fight};
use super::*;
use crate::target::{Key, NavGo, SetupGo};
use presenter::Screen;

/// Under a screen the board answers nothing: it keeps the last fight.
#[test]
fn a_screen_freezes_the_fight() {
    let mut app = run(20);
    walk_to_fight(&mut app, 0);
    play(&mut app, false, "frozen");
    // The finished fight goes on by itself.
    app.update();
    let mut f = fight(&mut app);
    let (screen, log) = (f.session.screen, f.playback.stage().log);
    for t in [
        Target::EndTurn,
        Target::Replay,
        Target::NewFight,
        Target::Next,
    ] {
        f.click(t);
    }
    f.drag_start(Target::Hand(0));
    f.drag_move(100.0);
    assert!(f.picking.drag().is_none() && f.picking.held().is_none());
    assert!(f.session.screen == screen && f.playback.stage().log == log);
}

/// A new screen fades in, and the fade never catches the pointer.
#[test]
fn a_new_screen_fades_in() {
    use crate::screens::Cover;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;
    let mut f = Fight::open(test_content().clone(), true);
    f.session.keeper.save.progress.tutorial_done = true;
    f.session
        .set_analytics(presenter::save::AnalyticsConsent::Declined);
    f.session.open_new_run();
    f.session.setup.seed = "20".into();
    let mut app = app(f);
    let frame = Duration::from_micros(16_667);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
    let alpha = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<(&BackgroundColor, &Pickable), With<Cover>>();
        let (back, pick) = q.single(w).expect("one cover");
        assert_eq!(*pick, Pickable::IGNORE);
        back.0.alpha()
    };
    app.update();
    assert_eq!(alpha(&mut app), 0.0);
    go(&mut app, Go::Setup(SetupGo::StartRun));
    assert!(alpha(&mut app) > 0.9);
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(alpha(&mut app), 0.0);
}

#[test]
#[cfg(debug_assertions)]
fn setup_starts_a_fight() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    open_setup(&mut app);
    assert_eq!(fight(&mut app).screen(), Some(Screen::Setup));
    for _ in 0..25 {
        fight(&mut app).key(Key::Erase);
    }
    assert!(!fight(&mut app).can(Go::Setup(SetupGo::StartFight)));
    for n in [4, 0] {
        fight(&mut app).key(Key::Digit(n));
    }
    app.update();
    assert_eq!(fight(&mut app).session.setup.seed(), Some(40));
    let loadout = fight(&mut app).session.content.rules.energy.loadout;
    let powers = fight(&mut app).session.setup.powers.len();
    for i in 0..powers {
        fight(&mut app).click(Target::Screen(Go::Setup(SetupGo::Power(i))));
    }
    assert!(fight(&mut app).powers_on() <= loadout);
    for i in 0..powers {
        if fight(&mut app).powers_on() > 1 && fight(&mut app).chosen(Go::Setup(SetupGo::Power(i))) {
            go(&mut app, Go::Setup(SetupGo::Power(i)));
        }
    }
    let last = fight(&mut app).session.content.enemies.len() - 1;
    go(&mut app, Go::Setup(SetupGo::Class(0)));
    go(&mut app, Go::Setup(SetupGo::Enemy(last)));
    let cards = |app: &mut App| {
        let f = fight(app);
        let p = &f.game().expect("a fight").player();
        p.deck.len() + p.hand.len() + p.vestiges.len()
    };
    go(&mut app, Go::Setup(SetupGo::StartFight));
    let plain = cards(&mut app);
    play(&mut app, false, "setup");
    go(&mut app, Go::Nav(NavGo::Menu));
    open_setup(&mut app);
    go(&mut app, Go::Setup(SetupGo::AddCard(0)));
    go(&mut app, Go::Setup(SetupGo::AddCard(1)));
    go(&mut app, Go::Setup(SetupGo::StartFight));
    assert!(fight(&mut app).screen().is_none() && layers(&mut app) == 0);
    assert_eq!(cards(&mut app), plain + 2);
    let name = fight(&mut app).game().map(|g| g.enemy_ai().def.id.clone());
    let wanted = fight(&mut app).session.content.enemies[last].id.clone();
    assert_eq!(name, Some(wanted));
    play(&mut app, false, "setup with rewards");
    fight(&mut app).click(Target::NewFight);
    app.update();
    assert!(!fight(&mut app).over() && cards(&mut app) == plain + 2);
    play(&mut app, false, "another seed");
    go(&mut app, Go::Nav(NavGo::Menu));
    assert_eq!(fight(&mut app).screen(), Some(Screen::Menu));
}

#[test]
fn a_fight_that_cannot_start_shows_why() {
    let c = test_content();
    let mut start = super::start(c, "nobody", 1, false);
    start.enemy = Some("nobody".into());
    let mut app = app(Fight::new(c.clone(), start, true).instant());
    assert!(fight(&mut app).error().is_some() && layers(&mut app) == 1);
    go(&mut app, Go::Nav(NavGo::Menu));
    assert!(fight(&mut app).error().is_none());
    assert_eq!(fight(&mut app).screen(), Some(Screen::Menu));
}

/// The single fight's setup, as the console's `fight` opens it, and drawn.
fn open_setup(app: &mut App) {
    {
        let mut f = fight(app);
        f.session.open_setup();
        f.touched();
    }
    app.update();
}
