//! The help screen (from the options), the map's legend, the seed in the fight's HUD, the long-press hint.

use super::kit::{key, texts};
use super::{app, fight, start, test_content};
use crate::input::pad::BUTTONS;
use crate::input::roles::ROLES;
use crate::input::{BINDINGS, DIGITS};
use crate::state::Fight;
use crate::state::help::{KEYS, PAD};
use crate::target::{Does, Go, Key, NavGo, RunGo, SetupGo, Target};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use duel_core::run::NodeKind;
use presenter::Screen;
use presenter::text::Help;

fn shows(app: &mut App, h: Help) -> bool {
    let line = fight(app).session.say(h);
    texts(app).contains(&line)
}

/// Every key `input` reads is in the help, and the help names no key that isn't read.
#[test]
fn the_help_lists_the_real_keys() {
    let listed: Vec<Key> = KEYS.iter().map(|(k, _, _)| *k).collect();
    let all: Vec<Key> = BINDINGS
        .iter()
        .map(|&(_, k)| k)
        .chain(ROLES.iter().map(|r| r.key))
        .collect();
    for k in &all {
        assert!(listed.contains(k), "{k:?} is not in the help");
    }
    assert_eq!(DIGITS.len(), 10);
    for k in listed {
        let read = all.contains(&k);
        // The digits are read apart.
        assert!(
            read || matches!(k, Key::Digit(_)),
            "{k:?} is read by no key"
        );
    }
}

/// Every button of the controller that does something is in the help, and the help names no other.
#[test]
fn the_help_lists_the_controllers_buttons() {
    let listed: Vec<_> = PAD.iter().flat_map(|(does, _, _)| does.iter()).collect();
    let roles = ROLES
        .iter()
        .flat_map(|r| r.buttons.iter().map(|_| Does::Key(r.key)));
    let all: Vec<Does> = BUTTONS.iter().map(|&(_, d)| d).chain(roles).collect();
    for does in &all {
        assert!(listed.contains(&does), "{does:?} is not in the help");
    }
    assert_eq!(listed.len(), all.len(), "a line per button");
    let mut app = run(2);
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::Controls));
    assert!(shows(&mut app, Help::Controller) && shows(&mut app, Help::PadMove));
}

/// Help is reached from Options > Touch and returns to Options.
#[test]
fn the_help_opens_from_touch_options_and_esc_closes_it() {
    let mut app = run(2);
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::Controls));
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Help);
    assert!(shows(&mut app, Help::EndTurn) && shows(&mut app, Help::Drag));
    key(&mut app, Key::Deck);
    key(&mut app, Key::Cancel);
    assert_eq!(fight(&mut app).session.screen, Screen::Options);
}

/// The old global Help shortcut is gone, while Options still opens the screen.
#[test]
fn help_is_not_a_global_shortcut() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    let turn = fight(&mut app).game().map(|g| g.turn());
    key(&mut app, Key::EndTurn);
    fight(&mut app).click(Target::EndTurn);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).run_menu_over());
    go(&mut app, Go::Nav(NavGo::Options));
    assert_eq!(fight(&mut app).session.screen, Screen::Options);
    go(&mut app, Go::Nav(NavGo::Controls));
    assert_eq!(fight(&mut app).session.screen, Screen::Help);
}

#[test]
fn the_map_has_a_legend() {
    let mut app = run(2);
    for h in [
        Help::Legend,
        Help::LegendFight,
        Help::LegendBoss,
        Help::LegendChest,
        Help::LegendEvent,
        Help::LegendRest,
        Help::LegendReminder,
        Help::LegendPath,
        Help::LegendNext,
    ] {
        assert!(shows(&mut app, h.clone()), "{h:?}");
    }
}

/// A single fight shows its seed, a run fight the run's.
#[test]
fn the_fight_shows_its_seed() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    assert!(shows(&mut app, Help::FightSeed { n: 5 }));
    let mut app = run(2);
    enter_fight(&mut app);
    app.update();
    assert!(shows(&mut app, Help::RunSeed { n: 2 }));
}

/// From a run's map into its first fight.
fn enter_fight(app: &mut App) {
    let f = fight(app);
    let run = f.session.flow.run().expect("a run");
    let kind = |n| run.map.node(n).map(|n| n.kind);
    let choices = run.choices();
    let node = choices
        .into_iter()
        .find(|&n| kind(n) == Some(NodeKind::Fight));
    let node = node.expect("a fight on the first floor");
    fight(app).click(Target::Screen(Go::Run(RunGo::Node(node))));
    fight(app).click(Target::Screen(Go::Setup(SetupGo::StartFight)));
    assert_eq!(fight(app).session.screen, Screen::Fight, "a run fight");
}

/// The first touch ever in a fight shows the hint until the next one; the save remembers it was shown.
#[test]
fn the_touch_hint_is_shown_once() {
    let mut app = run(2);
    fight(&mut app).finger_touched();
    assert_eq!(fight(&mut app).touch_hint(), None, "not on the map");
    assert!(fight(&mut app).session.touch_hint_due());
    enter_fight(&mut app);
    fight(&mut app).finger_touched();
    let hint = fight(&mut app).session.say(Help::TouchHint);
    assert_eq!(fight(&mut app).touch_hint(), Some(hint.clone()));
    app.update();
    assert!(texts(&mut app).contains(&hint));
    fight(&mut app).finger_touched();
    app.update();
    assert!(!texts(&mut app).contains(&hint));
    assert!(!fight(&mut app).session.touch_hint_due());
    fight(&mut app).finger_touched();
    assert_eq!(fight(&mut app).touch_hint(), None, "never again");
}
