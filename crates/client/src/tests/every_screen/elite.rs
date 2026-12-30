//! Openers of an elite's screens: its node on the map, the fight against its piece, what it leaves, and
//! the pieces that act in a fight on the traveler's page.

use super::openers::{tap, win, with};
use super::{fight, settle};
use crate::input::Hover;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::prelude::*;
use duel_core::run::{NodeKind, NodeRef};
use presenter::Session;

/// The set that says the most, and every Rare.
fn give_effect_pieces(s: &mut Session) {
    let run = s.flow.run_mut().expect("a run");
    let ids = |all: &[&str]| all.iter().map(|id| (*id).to_owned()).collect();
    run.gear.worn = ids(&["worn_quill", "ink_stained_cuffs", "unfinished_bar"]);
    run.gear.bag = ids(&[
        "gavel_of_the_verdict",
        "mask_of_the_last_act",
        "cracked_signet",
        "raven_cloak",
        "iron_latch",
        "marked_script",
    ]);
}

/// Makes the first node in reach an elite, and returns it.
fn elite_ahead(app: &mut App) -> NodeRef {
    let at = fight(app).session.flow.run().expect("a run").choices()[0];
    with(app, |s| {
        let run = s.flow.run_mut().expect("a run");
        let node = &mut run.map.floors[at.0][at.1];
        (node.kind, node.enemy) = (NodeKind::Elite, "ringborn".into());
        node.event = String::new();
    });
    at
}

pub(super) fn pointed_at(app: &mut App) {
    let at = elite_ahead(app);
    let node = Target::Screen(Go::Run(RunGo::Node(at)));
    app.world_mut().resource_mut::<Hover>().0 = Some(node);
    settle(app);
}

pub(super) fn fought(app: &mut App) {
    with(app, give_effect_pieces);
    let at = elite_ahead(app);
    tap(app, Go::Run(RunGo::Node(at)));
}

pub(super) fn beaten(app: &mut App) {
    let at = elite_ahead(app);
    tap(app, Go::Run(RunGo::Node(at)));
    win(app);
}

pub(super) fn rare_picked(app: &mut App) {
    with(app, give_effect_pieces);
    tap(app, Go::Over(OverGo::Traveler));
    tap(app, Go::Run(RunGo::Piece(3)));
}
