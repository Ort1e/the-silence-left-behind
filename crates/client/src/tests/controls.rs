//! The roles of the inputs (`input/roles.rs`) on every screen: Esc / B and Start / M do what the spec says
//! (`docs/design/ui/system.md` section 3).

use super::{app, fight, test_content};
use crate::input::roles::{ROLES, Role};
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, RunGo};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use duel_core::run::{NodeKind, RestStep, RunState, ShopStock};
use presenter::nav::{Overlay, Sheet};
use presenter::{BookLocation, Screen};

/// What Esc / B does on a screen.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Back {
    /// One step back: the screen changes.
    Leaves,
    /// Nothing to go back to, in a run: the run menu opens.
    Menu,
    /// Nothing at all (outside a run).
    Nothing,
}

/// Every screen, with what Esc does and whether Start opens the run menu.
/// The overlays that were screens: what Esc does on each.
const OVERLAYS: [(Sheet, Back); 3] = [
    (Sheet::Options, Back::Leaves),
    (Sheet::Help, Back::Leaves),
    (Sheet::Guide, Back::Leaves),
];

const TABLE: [(Screen, Back, bool); 26] = [
    (Screen::Menu, Back::Nothing, false),
    (Screen::NewRun, Back::Leaves, false),
    (Screen::TutorialOffer, Back::Leaves, false),
    (Screen::ChallengeOver, Back::Leaves, false),
    (Screen::Route, Back::Leaves, false),
    (Screen::ChallengeRecords, Back::Leaves, false),
    (Screen::ResetChallenge, Back::Leaves, false),
    (Screen::ResetProgress, Back::Leaves, false),
    (Screen::Setup, Back::Leaves, false),
    (Screen::Collection, Back::Leaves, false),
    (Screen::Binder, Back::Leaves, false),
    (Screen::Powers, Back::Leaves, false),
    (Screen::Notes, Back::Leaves, false),
    (Screen::Credits, Back::Leaves, false),
    (Screen::Map, Back::Menu, true),
    (Screen::Inventory, Back::Leaves, true),
    (Screen::Traveler, Back::Leaves, true),
    (Screen::Fight, Back::Menu, true),
    (Screen::Reward, Back::Menu, true),
    (Screen::Chest, Back::Menu, true),
    (Screen::Rest, Back::Menu, true),
    (Screen::Event, Back::Menu, true),
    (Screen::Shop, Back::Menu, true),
    (Screen::Upgrade, Back::Menu, true),
    (Screen::Gear, Back::Menu, true),
    (Screen::RunOver, Back::Menu, true),
];

/// A game on this screen: in a run for the run's screens.
fn on(screen: Screen) -> App {
    let in_run = TABLE.iter().any(|&(s, _, run)| s == screen && run);
    let mut app = if in_run {
        run(2)
    } else {
        app(Fight::open(test_content().clone(), true).instant())
    };
    if screen == Screen::Fight {
        let f = fight(&mut app);
        let run = f.session.flow.run().expect("a run");
        let kind = |n| run.map.node(n).map(|n| n.kind);
        let node = run
            .choices()
            .into_iter()
            .find(|&n| kind(n) == Some(NodeKind::Fight));
        go(
            &mut app,
            Go::Run(RunGo::Node(node.expect("a fight on the first floor"))),
        );
        return app;
    }
    let mut f = fight(&mut app);
    if let Some(r) = f.session.flow.run_mut() {
        match screen {
            Screen::Rest => r.state = RunState::Rest(RestStep::Choose),
            Screen::Shop => r.state = RunState::Shop(ShopStock::default()),
            _ => {}
        }
    }
    f.session.screen = screen;
    f.touched();
    app.update();
    app
}

/// A game with this overlay open over the menu.
fn on_over(sheet: Sheet) -> App {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    let mut f = fight(&mut app);
    let overlay = match sheet {
        Sheet::Options => Overlay::Options,
        Sheet::Help => Overlay::Help,
        Sheet::Guide => Overlay::Guide,
        _ => unreachable!(),
    };
    f.session.nav.open(overlay);
    f.touched();
    app.update();
    app
}

fn press(app: &mut App, k: Key) {
    fight(app).key(k);
    app.update();
}

#[test]
fn the_table_lists_every_screen_once() {
    for (i, (s, _, _)) in TABLE.iter().enumerate() {
        assert!(!TABLE[i + 1..].iter().any(|(t, _, _)| t == s), "{s:?}");
    }
    // A new screen makes this fail: give it a row.
    let all = |s: Screen| match s {
        Screen::Menu
        | Screen::NewRun
        | Screen::TutorialOffer
        | Screen::ChallengeOver
        | Screen::Route
        | Screen::ChallengeRecords
        | Screen::ResetChallenge
        | Screen::ResetProgress
        | Screen::Setup
        | Screen::Map
        | Screen::Inventory
        | Screen::Traveler
        | Screen::Fight
        | Screen::Reward
        | Screen::Chest
        | Screen::Rest
        | Screen::Event
        | Screen::Shop
        | Screen::Upgrade
        | Screen::Gear
        | Screen::RunOver
        | Screen::Collection
        | Screen::Binder
        | Screen::Powers
        | Screen::Notes
        | Screen::Credits => 1,
    };
    assert_eq!(
        TABLE.iter().map(|&(s, _, _)| all(s)).sum::<usize>(),
        TABLE.len()
    );
}

#[test]
fn esc_and_b_go_back_one_step_or_open_the_run_menu() {
    for (screen, back, _) in TABLE {
        let mut app = on(screen);
        assert_eq!(fight(&mut app).session.screen, screen, "{screen:?}");
        press(&mut app, Role::Back.key());
        let f = fight(&mut app);
        match back {
            Back::Leaves => assert!(f.session.screen != screen, "{screen:?} goes back"),
            Back::Menu => {
                assert!(
                    f.run_menu_over() && f.session.screen == screen,
                    "{screen:?}: the menu"
                );
                // Back closes the menu, the screen under is untouched.
                press(&mut app, Role::Back.key());
                let f = fight(&mut app);
                assert!(
                    !f.run_menu_over() && f.session.screen == screen,
                    "{screen:?}"
                );
            }
            Back::Nothing => assert!(
                !f.run_menu_over() && f.session.screen == screen,
                "{screen:?}"
            ),
        }
    }
    for (sheet, back) in OVERLAYS {
        let mut app = on_over(sheet);
        assert!(fight(&mut app).session.nav.has(sheet), "{sheet:?}");
        press(&mut app, Role::Back.key());
        let f = fight(&mut app);
        match back {
            Back::Leaves => assert!(!f.session.nav.has(sheet), "{sheet:?} goes back"),
            _ => unreachable!(),
        }
    }
}

#[test]
fn start_and_m_open_the_run_menu_on_every_screen_of_a_run() {
    for (screen, _, in_run) in TABLE {
        let mut app = on(screen);
        press(&mut app, Role::Menu.key());
        if in_run {
            assert!(
                fight(&mut app).run_menu_over(),
                "{screen:?}: Start opens the menu"
            );
            press(&mut app, Role::Menu.key());
            let f = fight(&mut app);
            assert!(
                !f.run_menu_over() && f.session.screen == screen,
                "{screen:?}: and closes it"
            );
        } else {
            assert!(
                !fight(&mut app).run_menu_over(),
                "{screen:?}: no run menu outside a run"
            );
        }
    }
    for (sheet, _) in OVERLAYS {
        let mut app = on_over(sheet);
        press(&mut app, Role::Menu.key());
        assert!(
            !fight(&mut app).run_menu_over(),
            "{sheet:?}: no run menu outside a run"
        );
    }
}

#[test]
fn the_run_menu_lists_its_items_and_back_returns_to_it_from_each() {
    let mut app = run(2);
    press(&mut app, Key::Menu);
    let items: Vec<_> = fight(&mut app)
        .run_menu_items()
        .into_iter()
        .map(|(_, _, t)| t)
        .collect();
    for go in [
        Go::Over(OverGo::RunMenu),
        Go::Nav(NavGo::Options),
        Go::Over(OverGo::Report),
        Go::Over(OverGo::Abandon),
    ] {
        assert!(items.contains(&crate::target::Target::Screen(go)), "{go:?}");
    }
    for go in [Go::Nav(NavGo::Options), Go::Over(OverGo::Report)] {
        press(&mut app, Key::Menu);
        if !fight(&mut app).run_menu_over() {
            press(&mut app, Key::Menu);
        }
        fight(&mut app).click(crate::target::Target::Screen(go));
        app.update();
        assert!(
            !fight(&mut app).run_menu_over(),
            "{go:?} is open over the screen"
        );
        // Help over the options: Back steps back to the options first.
        while fight(&mut app).any_overlay() && !fight(&mut app).run_menu_over() {
            press(&mut app, Key::Cancel);
        }
        assert!(fight(&mut app).run_menu_over(), "{go:?}: back to the menu");
        press(&mut app, Key::Cancel);
        assert_eq!(fight(&mut app).session.screen, Screen::Map, "{go:?}");
    }
}

#[test]
fn the_pages_role_is_only_where_there_is_a_pager() {
    // No pager on the map: the page keys do nothing there.
    let mut app = run(2);
    for r in ROLES
        .iter()
        .filter(|r| matches!(r.role, Role::PageBack | Role::PageNext))
    {
        press(&mut app, r.key);
        assert_eq!(fight(&mut app).session.screen, Screen::Map);
        assert!(!fight(&mut app).run_menu_over());
    }
    // The collection turns from its cover to contents, then to its first entry.
    let mut app = on(Screen::Collection);
    press(&mut app, Role::PageNext.key());
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    press(&mut app, Role::PageNext.key());
    assert_eq!(fight(&mut app).session.pages.collection_page(), Some(0));
}
