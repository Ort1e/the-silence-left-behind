//! The inventory, with clicks: powers stay equipped, and can change before the first move.

use super::fight;
use crate::target::{Go, Key, RunGo, SetupGo};
use crate::tests::kit::{go, run, walk_to_fight};
use bevy::prelude::App;
use presenter::Screen;

#[test]
fn powers_are_chosen_in_the_inventory() {
    let mut app = run(20);
    {
        let mut f = fight(&mut app);
        let s = &mut f.session;
        let mut run = s.flow.run().cloned().expect("a run");
        run.unlockable = ["cadenza", "requiem"].map(String::from).to_vec();
        assert!(run.unlock_power(&s.content).is_some());
        s.flow.set_run(Some(run));
    }
    go(&mut app, Go::Run(RunGo::Inventory));
    assert_eq!(fight(&mut app).session.screen, Screen::Inventory);
    let count = fight(&mut app).session.power_choices().len();
    assert!(
        count > 1,
        "two powers to choose from: a choice, not a list of one"
    );
    for i in 0..count {
        if fight(&mut app).chosen(Go::Setup(SetupGo::Power(i))) {
            go(&mut app, Go::Setup(SetupGo::Power(i)));
        }
    }
    assert!(
        !fight(&mut app).can(Go::Setup(SetupGo::StartFight)),
        "at least one power"
    );
    // Esc leaves, the invalid choice forgotten.
    fight(&mut app).key(Key::Cancel);
    app.update();
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
    go(&mut app, Go::Run(RunGo::Inventory));
    assert!(
        fight(&mut app).can(Go::Setup(SetupGo::StartFight)),
        "the equipped ones are kept"
    );
    go(&mut app, Go::Setup(SetupGo::StartFight));
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
    // The next fight has them.
    walk_to_fight(&mut app, 1);
    assert!(fight(&mut app).can(Go::Run(RunGo::ChangePowers)));
    go(&mut app, Go::Run(RunGo::ChangePowers));
    assert_eq!(fight(&mut app).session.screen, Screen::Inventory);
    go(&mut app, Go::Setup(SetupGo::StartFight));
    assert_eq!(fight(&mut app).session.screen, Screen::Fight);
}

#[test]
fn the_marked_power_starts_the_fight() {
    let mut app = run(20);
    {
        let mut f = fight(&mut app);
        let s = &mut f.session;
        let mut run = s.flow.run().cloned().expect("a run");
        run.unlockable = vec!["cadenza".to_owned()];
        assert!(run.unlock_power(&s.content).is_some());
        s.flow.set_run(Some(run));
    }
    go(&mut app, Go::Run(RunGo::Inventory));
    let count = fight(&mut app).session.power_choices().len();
    for i in 0..count {
        if !fight(&mut app).chosen(Go::Setup(SetupGo::Power(i))) {
            go(&mut app, Go::Setup(SetupGo::Power(i)));
        }
    }
    let marked = |app: &mut App, i| fight(app).chosen(Go::Setup(SetupGo::StartPower(i)));
    assert!(marked(&mut app, 0), "the basic one by default");
    go(&mut app, Go::Setup(SetupGo::StartPower(1)));
    assert!(marked(&mut app, 1) && !marked(&mut app, 0));
    go(&mut app, Go::Setup(SetupGo::StartFight));
    walk_to_fight(&mut app, 1);
    let power = fight(&mut app)
        .game()
        .and_then(|g| g.current_power())
        .map(|p| p.id.clone());
    assert_eq!(power.as_deref(), Some("cadenza"));
}
