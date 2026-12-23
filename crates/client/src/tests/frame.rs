//! The frame of the run screens: Back and the main action sit at the rects of the ActionBar in both layouts.

use super::fight;
use crate::input::Clickable;
use crate::layout::Layout;
use crate::layout::part::overlap;
use crate::layout::{action_bar, run_bar};
use crate::screens::frame::RunBar;
use crate::target::{Go, NavGo, OverGo, RunGo, SetupGo, Target};
use crate::tests::kit::{buttons, go, in_fight_bar, placed, run};
use bevy::prelude::*;
use presenter::Screen;

/// The main actions of the stops: each one sits at the main rect.
const MAIN: [Go; 6] = [
    Go::Run(RunGo::Take),
    Go::Run(RunGo::TakeCard),
    Go::Run(RunGo::TakeRelic),
    Go::Run(RunGo::Leave),
    Go::Nav(NavGo::Menu),
    Go::Setup(SetupGo::StartFight),
];

/// The screen on show, in both layouts: the run bar, Back and the main action at their rects, and nothing else
/// under the bars.
pub fn check(app: &mut App, screen: Screen) {
    bars(app, screen, 1);
}

/// A layer over a screen: Back at its rect, no run bar of its own.
pub fn check_overlay(app: &mut App, screen: Screen) {
    bars(app, screen, 0);
}

fn bars(app: &mut App, screen: Screen, run_bars: usize) {
    for l in [Layout::Wide, Layout::Compact] {
        fight(app).set_layout(l);
        app.update();
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &RunBar)>();
        let bars = q.iter(w).filter(|(e, _)| !in_fight_bar(w, *e)).count();
        assert_eq!(bars, run_bars, "{screen:?} {l:?}: the run bar");
        let shown = buttons(app);
        let at = |r: Rect| shown.iter().any(|b| b.1 == r);
        assert!(at(action_bar::back(l)), "{screen:?} {l:?}: Back");
        let bad = spec(app);
        assert!(bad.is_empty(), "{screen:?} {l:?}: {bad:?}");
        for (n, (a, ra)) in shown.iter().enumerate() {
            for (b, rb) in &shown[n + 1..] {
                assert!(!overlap(*ra, *rb), "{screen:?} {l:?}: {a:?} {b:?}");
            }
        }
    }
    fight(app).set_layout(Layout::Wide);
    app.update();
}

/// In the layout on show: the main actions at the main rect, and nothing but the bars' own
/// buttons under the bars.
pub(super) fn spec(app: &mut App) -> Vec<String> {
    let l = fight(app).layout;
    let shown = buttons(app);
    let mut out = Vec::new();
    for (target, r) in &shown {
        let main = MAIN.iter().any(|&m| Target::Screen(m) == *target);
        if main && *r != action_bar::main(l) {
            out.push(format!("{target:?} {r:?} is not at the main rect"));
        }
    }
    let bar = [action_bar::bar(l), run_bar::bar(l)];
    let screen = l.screen();
    for (target, r) in &shown {
        let own = bar.iter().any(|b| b.contains(r.min) && b.contains(r.max));
        let under = bar.iter().any(|b| overlap(*b, *r));
        // A dimmed backdrop: a click beside the panel closes it.
        let backdrop = r.width() * r.height() > 0.5 * screen.x * screen.y;
        if under && !own && !backdrop {
            out.push(format!("{target:?} {r:?} is under a bar"));
        }
    }
    out
}

/// The collection, outside a run: Back at its rect on every page, in both layouts.
#[test]
fn the_collection_has_back_at_the_spec_rect() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Collection));
    let pages = presenter::view::page_count(&fight(&mut app).session);
    for i in 0..pages {
        go(&mut app, Go::Nav(NavGo::CollectionPage(i)));
        check_overlay(&mut app, Screen::Collection);
    }
}

/// The guide, from the menu: Back at its rect on every section, the pager only where a section has pages.
#[test]
fn the_guide_has_back_at_the_spec_rect() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let f = fight(&mut app);
    let sections = f.session.content.help_sections(f.session.lang()).len();
    for i in 0..sections {
        go(&mut app, Go::Nav(NavGo::GuideSection(i)));
        check_overlay(&mut app, Screen::Guide);
    }
}

/// The help, from the options: Back at its rect, in both layouts and with the controller's table on the phone.
#[test]
fn the_help_has_back_at_the_spec_rect() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::Controls));
    check_overlay(&mut app, Screen::Help);
    fight(&mut app).controller = true;
    check_overlay(&mut app, Screen::Help);
}

/// A new run (both layouts) and the single fight (dev, wide only): Back and the main action at their rects.
#[test]
fn new_run_and_setup_have_back_and_main_at_the_spec_rects() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::NewRun));
    check_overlay(&mut app, Screen::NewRun);
    {
        let mut f = fight(&mut app);
        f.session.open_setup();
        f.touched();
    }
    fight(&mut app).set_layout(Layout::Wide);
    app.update();
    // Dev-only, wide only: no phone variant.
    let shown = buttons(&mut app);
    assert!(shown.contains(&(
        Target::Screen(Go::Nav(NavGo::Back)),
        action_bar::back(Layout::Wide)
    )));
    let main = (
        Target::Screen(Go::Setup(SetupGo::StartFight)),
        action_bar::main(Layout::Wide),
    );
    assert!(shown.contains(&main), "{shown:?}");
}

/// The RunBar's Relics chip opens the relics, its own target apart from the Powers chip's; Back closes them.
#[test]
fn the_relics_chip_opens_the_relics_and_not_the_inventory() {
    let mut app = run(2);
    let shown = buttons(&mut app);
    let at = |t: Go| shown.iter().find(|b| b.0 == Target::Screen(t)).map(|b| b.1);
    let (relics, powers) = (at(Go::Over(OverGo::Relics)), at(Go::Run(RunGo::Inventory)));
    assert!(relics.is_some() && powers.is_some() && relics != powers);
    go(&mut app, Go::Over(OverGo::Relics));
    assert!(fight(&mut app).relics_over());
    assert_eq!(fight(&mut app).session.screen, Screen::Map, "the map waits");
    check_overlay(&mut app, Screen::Map);
    // Its Back button is the chip's own target, like the deck's and the journal's.
    go(&mut app, Go::Over(OverGo::Relics));
    assert!(!fight(&mut app).relics_over());
}

/// The options (both layouts), fresh and paused: Back and the report at their rects.
#[test]
fn the_options_have_back_and_report_at_the_spec_rects() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    check_overlay(&mut app, Screen::Options);
    for l in [Layout::Wide, Layout::Compact] {
        fight(&mut app).set_layout(l);
        app.update();
        let at = (
            Target::Screen(Go::Over(OverGo::Report)),
            action_bar::main(l),
        );
        assert!(buttons(&mut app).contains(&at), "{l:?}");
    }
}

/// The start menu (both layouts): the patch notes and the report in the places of Back and the main action, and
/// no button under the ActionBar's strip.
#[test]
fn the_menu_has_its_ends_at_the_spec_rects() {
    use super::{app, test_content};
    use crate::state::Fight;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    for l in [Layout::Wide, Layout::Compact] {
        fight(&mut app).set_layout(l);
        app.update();
        let shown = buttons(&mut app);
        assert!(
            shown.contains(&(Target::Screen(Go::Nav(NavGo::Notes)), action_bar::back(l))),
            "{l:?}"
        );
        assert!(
            shown.contains(&(
                Target::Screen(Go::Over(OverGo::Report)),
                action_bar::main(l)
            )),
            "{l:?}"
        );
        let panel = crate::layout::panel::area(l);
        for (target, r) in &shown {
            let at_end = [action_bar::back(l), action_bar::main(l)].contains(r);
            let inside = panel.contains(r.min) && r.max.y <= panel.max.y;
            assert!(at_end || inside, "{l:?}: {target:?} {r:?}");
        }
    }
}

#[test]
fn a_fight_has_the_run_bar_with_its_buttons_and_the_enemy() {
    let mut app = super::pointer::ready();
    for l in [Layout::Wide, Layout::Compact] {
        fight(&mut app).set_layout(l);
        app.update();
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &RunBar)>();
        let bars = q.iter(w).filter(|(e, _)| in_fight_bar(w, *e)).count();
        assert_eq!(bars, 1, "{l:?}: the fight's run bar");
        let mut q = w.query::<(Entity, &Clickable, &Node)>();
        let shown: Vec<(Target, Rect)> = q
            .iter(w)
            .filter(|(e, c, n)| {
                let screen = matches!(c.0, Target::Screen(_));
                screen && n.position_type == PositionType::Absolute && in_fight_bar(w, *e)
            })
            .map(|(_, c, n)| (c.0, placed(n)))
            .collect();
        for a in run_bar::Action::shown(l) {
            let spot = run_bar::action(l, *a).expect("a button of the bar");
            assert!(shown.iter().any(|b| b.1 == spot), "{l:?}: {a:?}");
        }
        // The bar's own buttons stay out of the enemy's slot, and a hit on its life lands in it.
        let slot = run_bar::info(l, run_bar::Info::Enemy);
        assert!(shown.iter().all(|b| !overlap(b.1, slot)), "{l:?}");
        assert!(
            slot.contains(fight(&mut app).layout.life(duel_core::Who::Enemy)),
            "{l:?}"
        );
    }
}
