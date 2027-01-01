//! Whole paths with the controller: where to go is reached with the D-pad, one push at a time.

use super::*;
use crate::input::pad::{Spot, Spots};
use crate::state::focus::{self, Dir};
use crate::target::{ChallengeGo, Go, NavGo, OverGo, RunGo, SetupGo};
use crate::tests::kit::{all_reached, screen};
use bevy::ecs::system::SystemState;
use duel_core::run::NodeKind;
use presenter::nav::Sheet;
use presenter::{BookLocation, Screen};
use std::collections::VecDeque;

const ARROWS: [(GamepadButton, Dir); 4] = [
    (GamepadButton::DPadUp, Dir::Up),
    (GamepadButton::DPadDown, Dir::Down),
    (GamepadButton::DPadLeft, Dir::Left),
    (GamepadButton::DPadRight, Dir::Right),
];

/// What can be focused now.
pub fn spots(app: &mut App) -> Vec<Spot> {
    let mut state: SystemState<Spots> = SystemState::new(app.world_mut());
    state.get(app.world()).expect("spots").all()
}

/// The shortest D-pad pushes from the focused box to each box they lead to.
pub(in crate::tests) fn paths(spots: &[Spot], from: Spot) -> Vec<Option<Vec<GamepadButton>>> {
    let mut paths: Vec<Option<Vec<GamepadButton>>> = vec![None; spots.len()];
    let start = spots.iter().position(|s| s.entity == from.entity);
    let start = start.expect("the focus is on screen");
    paths[start] = Some(vec![]);
    let mut queue = VecDeque::from([start]);
    while let Some(i) = queue.pop_front() {
        let others: Vec<usize> = (0..spots.len()).filter(|&j| j != i).collect();
        let boxes: Vec<Rect> = others.iter().map(|&j| spots[j].nav).collect();
        for (button, dir) in ARROWS {
            let Some(j) = focus::next(spots[i].nav, &boxes, dir).map(|k| others[k]) else {
                continue;
            };
            if paths[j].is_none() {
                let mut path = paths[i].clone().expect("visited");
                path.push(button);
                paths[j] = Some(path);
                queue.push_back(j);
            }
        }
    }
    paths
}

fn spot(app: &App) -> Spot {
    app.world().resource::<Pad>().focus.expect("a focus")
}

/// Moves the focus onto `t` with the D-pad.
pub fn move_to(app: &mut App, pad: Entity, t: Target) {
    // A card raised by the focus moves: the way is found again after each push.
    for _ in 0..60 {
        if focused(app) == Some(t) {
            return;
        }
        let all = spots(app);
        let found = paths(&all, spot(app));
        let ways = all.iter().zip(found).filter(|(s, _)| s.target == t);
        let way = ways.filter_map(|(_, p)| p).min_by_key(Vec::len);
        let names: Vec<Target> = all.iter().map(|s| s.target).collect();
        let way = way.unwrap_or_else(|| panic!("no way to {t:?} in {names:?}"));
        press(app, pad, way[0]);
    }
    let all: Vec<_> = spots(app)
        .iter()
        .map(|s| (s.target, s.rect.center()))
        .collect();
    panic!("{t:?} never focused, on {:?} among {all:?}", focused(app));
}

/// Moves onto `t` and presses A.
pub fn choose(app: &mut App, pad: Entity, t: Target) {
    move_to(app, pad, t);
    press(app, pad, GamepadButton::South);
}

pub fn go(app: &mut App, pad: Entity, go: Go) {
    choose(app, pad, Target::Screen(go));
}

/// The menu, with the focus shown.
pub fn menu() -> (App, Entity) {
    let (mut app, pad) = laid_out(Fight::open(test_content().clone(), true).instant());
    assert_eq!(focused(&app), None, "no focus before a controller");
    press(&mut app, pad, GamepadButton::DPadDown);
    (app, pad)
}

/// A new run, its seed typed with the on-screen digits.
fn new_run(app: &mut App, pad: Entity) {
    go(app, pad, Go::Nav(NavGo::NewRun));
    assert_eq!(screen(app), Screen::NewRun);
    all_reached(app, "new run");
    for _ in 0..24 {
        if fight(app).session.setup.seed.is_empty() {
            break;
        }
        go(app, pad, Go::Setup(SetupGo::SeedErase));
    }
    go(app, pad, Go::Setup(SetupGo::SeedDigit(4)));
    go(app, pad, Go::Setup(SetupGo::SeedDigit(2)));
    assert_eq!(fight(app).session.setup.seed, "42");
    go(app, pad, Go::Setup(SetupGo::StartRun));
    assert_eq!(screen(app), Screen::Map);
}

/// The first fight of the map.
fn to_fight(app: &mut App, pad: Entity) {
    let f = fight(app);
    let run = f.session.flow.run().expect("a run");
    let kind = |n| run.map.node(n).map(|n| n.kind);
    let node = run
        .choices()
        .into_iter()
        .find(|&n| kind(n) == Some(NodeKind::Fight));
    let node = node.expect("a fight on the first floor");
    go(app, pad, Go::Run(RunGo::Node(node)));
    assert_eq!(screen(app), Screen::Fight);
}

/// Does the game wait for an answer?
fn asked(app: &mut App) -> bool {
    let f = fight(app);
    let prompt = f.game().is_some_and(|g| g.prompt().is_some());
    prompt || f.choosing() || !f.answers_now().is_empty()
}

/// Menu, new run, map, a fight, then a turn of it: a card read and played, the enemy's turn.
#[test]
fn a_controller_goes_from_the_menu_to_a_turn_of_a_fight() {
    let (mut app, pad) = menu();
    assert_eq!(focused(&app), Some(Target::Screen(Go::Nav(NavGo::NewRun))));
    all_reached(&mut app, "menu");
    new_run(&mut app, pad);
    assert!(matches!(
        focused(&app),
        Some(Target::Screen(Go::Run(RunGo::Node(_))))
    ));
    all_reached(&mut app, "map");
    to_fight(&mut app, pad);
    all_reached(&mut app, "fight");

    // It starts on a card of the hand that can be played, which shows as under the pointer.
    let Some(card @ Target::Hand(_)) = focused(&app) else {
        panic!("{:?}", focused(&app));
    };
    assert!(fight(&mut app).glows(card));
    assert_eq!(app.world().resource::<crate::input::Hover>().0, Some(card));
    let log = fight(&mut app).game().expect("a fight").log().len();
    press(&mut app, pad, GamepadButton::South);
    // The card asks: the focus jumps to its first button.
    assert!(
        matches!(focused(&app), Some(Target::Verb(_))),
        "{:?}",
        focused(&app)
    );
    all_reached(&mut app, "verbs");
    press(&mut app, pad, GamepadButton::East);
    assert!(fight(&mut app).picking.held().is_none(), "B cancels");
    choose(&mut app, pad, card);
    press(&mut app, pad, GamepadButton::South);
    // A target, a material or an effect's question, if the card has one: A takes what is focused.
    for _ in 0..6 {
        if !asked(&mut app) {
            break;
        }
        press(&mut app, pad, GamepadButton::South);
    }
    assert!(
        fight(&mut app).game().expect("a fight").log().len() > log,
        "played"
    );

    assert!(!asked(&mut app));
    // Y ends the turn; the enemy's is stepped with RT or skipped with X.
    let turn = fight(&mut app).game().expect("a fight").turn();
    press(&mut app, pad, GamepadButton::North);
    if fight(&mut app).session.bout.busy() {
        assert_eq!(focused(&app), Some(Target::Next));
        press(&mut app, pad, GamepadButton::RightTrigger2);
    }
    for _ in 0..20 {
        if fight(&mut app).session.bout.busy() {
            press(&mut app, pad, GamepadButton::West);
        } else if asked(&mut app) {
            press(&mut app, pad, GamepadButton::South);
        } else {
            break;
        }
    }
    assert!(fight(&mut app).game().expect("a fight").turn() > turn);
}

/// Every overlay of a run opens, is walked and closed with the controller alone.
#[test]
fn a_controller_opens_and_closes_every_overlay() {
    let (mut app, pad) = menu();
    new_run(&mut app, pad);
    to_fight(&mut app, pad);
    let card = focused(&app).expect("a focus");

    // The tools, behind the menu button.
    press(&mut app, pad, GamepadButton::Start);
    assert!(fight(&mut app).run_menu_over());
    all_reached(&mut app, "tools");
    press(&mut app, pad, GamepadButton::East);
    assert!(!fight(&mut app).run_menu_over());
    assert_eq!(focused(&app), Some(card), "back where it was");

    // The deck and journal, from their buttons.
    press(&mut app, pad, GamepadButton::Select);
    assert!(fight(&mut app).deck_over());
    all_reached(&mut app, "deck");
    press(&mut app, pad, GamepadButton::East);
    press(&mut app, pad, GamepadButton::LeftTrigger2);
    assert!(fight(&mut app).log_over());
    all_reached(&mut app, "journal");
    // The report, from the run menu: B returns to the menu, B again closes it.
    press(&mut app, pad, GamepadButton::Start);
    go(&mut app, pad, Go::Over(OverGo::Report));
    assert!(fight(&mut app).session.nav.has(Sheet::Report));
    all_reached(&mut app, "report");
    press(&mut app, pad, GamepadButton::East);
    assert!(fight(&mut app).run_menu_over(), "back to the menu");
    press(&mut app, pad, GamepadButton::East);
    assert!(!fight(&mut app).run_menu_over());
    // Start again, and Start closes it; the options and their way back.
    press(&mut app, pad, GamepadButton::Start);
    press(&mut app, pad, GamepadButton::Start);
    assert!(!fight(&mut app).run_menu_over());
    press(&mut app, pad, GamepadButton::Start);
    go(&mut app, pad, Go::Nav(NavGo::Options));
    assert!(
        fight(&mut app).session.nav.has(Sheet::Options),
        "nothing to cancel: pause"
    );
    all_reached(&mut app, "pause");
    press(&mut app, pad, GamepadButton::East);
    assert!(fight(&mut app).run_menu_over(), "back to the menu");
    press(&mut app, pad, GamepadButton::East);
    assert_eq!(screen(&mut app), Screen::Fight);
    assert!(!fight(&mut app).run_menu_over());

    // A pile of the board.
    choose(&mut app, pad, Target::Pile(crate::target::Pile::Deck));
    assert!(fight(&mut app).session.nav.has(Sheet::Drawer));
    all_reached(&mut app, "drawer");
    press(&mut app, pad, GamepadButton::East);
    assert!(!fight(&mut app).session.nav.has(Sheet::Drawer));
}

/// A run to its map and given up, then its record and comparison, back to the menu.
fn challenge(app: &mut App, pad: Entity) {
    go(app, pad, Go::Nav(NavGo::NewRun));
    fight(app).session.setup.seed = "7".into();
    all_reached(app, "new run");
    go(app, pad, Go::Setup(SetupGo::StartRun));
    assert_eq!(screen(app), Screen::Map);
    go(app, pad, Go::Over(OverGo::RunMenu));
    go(app, pad, Go::Over(OverGo::Abandon));
    go(app, pad, Go::Over(OverGo::AbandonYes));
    go(app, pad, Go::Challenge(ChallengeGo::Records));
    all_reached(app, "records");
    go(app, pad, Go::Challenge(ChallengeGo::Record(0)));
    all_reached(app, "comparison");
    press(app, pad, GamepadButton::East);
    press(app, pad, GamepadButton::East);
    assert_eq!(screen(app), Screen::Menu);
}

/// The menu's own screens, and the pages the shoulder buttons turn.
#[test]
fn a_controller_walks_the_menus_screens() {
    let (mut app, pad) = menu();
    go(&mut app, pad, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).session.nav.has(Sheet::Options));
    all_reached(&mut app, "options");
    press(&mut app, pad, GamepadButton::East);
    go(&mut app, pad, Go::Nav(NavGo::Collection));
    all_reached(&mut app, "collection");
    press(&mut app, pad, GamepadButton::RightTrigger);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    press(&mut app, pad, GamepadButton::RightTrigger);
    assert_eq!(fight(&mut app).session.pages.collection_page(), Some(0));
    all_reached(&mut app, "collection, first page");
    press(&mut app, pad, GamepadButton::LeftTrigger);
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    press(&mut app, pad, GamepadButton::East);
    go(&mut app, pad, Go::Nav(NavGo::Notes));
    all_reached(&mut app, "notes");
    press(&mut app, pad, GamepadButton::East);
    go(&mut app, pad, Go::Nav(NavGo::Credits));
    all_reached(&mut app, "credits");
    press(&mut app, pad, GamepadButton::East);
    assert_eq!(screen(&mut app), Screen::Menu);
    challenge(&mut app, pad);
    new_run(&mut app, pad);
    // From the map: B opens the run menu, B closes it; the run is given up after a question.
    press(&mut app, pad, GamepadButton::East);
    assert!(fight(&mut app).run_menu_over());
    press(&mut app, pad, GamepadButton::East);
    assert_eq!(screen(&mut app), Screen::Map);
    go(&mut app, pad, Go::Over(OverGo::RunMenu));
    go(&mut app, pad, Go::Over(OverGo::Abandon));
    all_reached(&mut app, "abandon");
    assert_eq!(
        focused(&app),
        Some(Target::Screen(Go::Over(OverGo::AbandonNo))),
        "Cancel first"
    );
    go(&mut app, pad, Go::Over(OverGo::AbandonYes));
    assert_eq!(screen(&mut app), Screen::Menu);
    go(&mut app, pad, Go::Nav(NavGo::Options));
    go(&mut app, pad, Go::Nav(NavGo::AskReset));
    all_reached(&mut app, "reset");
    press(&mut app, pad, GamepadButton::East);
    press(&mut app, pad, GamepadButton::East);
    assert_eq!(screen(&mut app), Screen::Menu);
}
