//! Openers of the gear screens and of the Power tree.

use super::fight;
use super::openers::{shop, tap, win, with};
use crate::target::{Go, NavGo, OverGo, RunGo, SetupGo};
use bevy::prelude::*;
use duel_core::run::{Binder, RunState};
use presenter::{Screen, Session};

/// Every piece there is: three worn, six in the bag, the most the traveler's page and the selling side hold.
fn give_gear(s: &mut Session) {
    let run = s.flow.run_mut().expect("a run");
    let ids = |all: &[&str]| all.iter().map(|id| (*id).to_owned()).collect();
    run.gear.worn = ids(&["road_knife", "road_boots", "road_map"]);
    run.gear.bag = ids(&[
        "storm_lamp",
        "patched_coat",
        "pressed_flower",
        "walking_staff",
        "plain_scarf",
        "blank_letter",
    ]);
}

pub(super) fn piece_picked(app: &mut App) {
    with(app, give_gear);
    tap(app, Go::Over(OverGo::Traveler));
    tap(app, Go::Run(RunGo::Piece(3)));
}

/// Both characters' binders full, every level open.
fn fill_binders(s: &mut Session) {
    let c = s.content.clone();
    for class in &c.rules.doctrines {
        let found = c.gear.iter().filter(|g| c.finds(class, g));
        let binder = Binder {
            pieces: found.map(|g| (g.id.clone(), 2)).collect(),
            level: c.rules.ranks.levels,
        };
        s.keeper.save.progress.binders.insert(class.clone(), binder);
    }
}

/// Everything found, and nothing looked at yet.
fn all_new(s: &mut Session) {
    s.unlock_everything();
    let progress = &mut s.keeper.save.progress;
    progress.fresh.found = progress.seen.clone();
    let binders = progress.binders.iter();
    let gear = binders.map(|(class, b)| (class.clone(), b.pieces.keys().cloned().collect()));
    progress.fresh.gear = gear.collect();
}

/// The menu's screens with everything on them new: `go` opens one from the menu.
pub(super) fn new_on(app: &mut App, to: &[NavGo]) {
    with(app, all_new);
    for go in to {
        tap(app, Go::Nav(*go));
    }
}

/// The one page of the collection without cards: powers and relics.
pub(super) fn new_relics(app: &mut App) {
    new_on(app, &[NavGo::Collection]);
    let pages = presenter::view::collection(&fight(app).session).pages;
    let page = pages.iter().position(|p| p.rows.is_empty() && !p.enemy);
    tap(app, Go::Nav(NavGo::CollectionPage(page.expect("the page"))));
}

/// A new run with every level to pick from.
pub(super) fn levels(app: &mut App) {
    with(app, fill_binders);
    tap(app, Go::Nav(NavGo::NewRun));
    tap(app, Go::Setup(SetupGo::Level(1)));
}

/// The pieces a run sets out among.
pub(super) fn first_piece(app: &mut App) {
    with(app, fill_binders);
    tap(app, Go::Nav(NavGo::NewRun));
    tap(app, Go::Setup(SetupGo::StartRun));
}

/// A full page of the binder.
pub(super) fn binder_page(app: &mut App) {
    with(app, fill_binders);
    tap(app, Go::Nav(NavGo::Binder));
}

/// The first of the bag picked, on the Reminder's selling side.
pub(super) fn selling(app: &mut App) {
    with(app, give_gear);
    shop(app);
    tap(app, Go::Run(RunGo::SellGear));
    let first = fight(app).session.flow.run().map(|r| match &r.state {
        RunState::Shop(s) => s.cards.len() + 2,
        _ => 0,
    });
    tap(app, Go::Run(RunGo::Shelf(first.expect("a run"))));
}

pub(super) fn boss_gear(app: &mut App) {
    win(app);
    with(app, |s| {
        let offer = ["storm_lamp", "road_boots", "pressed_flower"];
        let run = s.flow.run_mut().expect("a run");
        run.state = RunState::Gear(offer.map(str::to_owned).to_vec());
        s.screen = Screen::Gear;
    });
}

/// The Power tree with every power owned, every branch open and one picked: the most it says.
pub(super) fn tree_picked(app: &mut App) {
    with(app, |s| {
        let all = s.content.archetype("dirgewrought").expect("the class");
        let all = all.powers.iter().map(|p| p.id.clone()).collect();
        let run = s.flow.run_mut().expect("a run");
        (run.stats.vigor, run.stats.focus, run.stats.memory) = (6, 6, 6);
        run.powers = all;
    });
    tap(app, Go::Over(OverGo::Traveler));
    tap(app, Go::Run(RunGo::Tree));
    tap(app, Go::Run(RunGo::TreeBranch(1)));
}

/// A Reminder with the most gear there is.
pub(super) fn geared_shop(app: &mut App) {
    super::openers::map(app);
    with(app, give_gear);
    shop(app);
}

/// The branches, over a stop: only read.
pub(super) fn branches_read(app: &mut App) {
    if !fight(app).traveler_over() {
        tap(app, Go::Over(OverGo::Traveler));
    }
    tap(app, Go::Run(RunGo::Tree));
}
