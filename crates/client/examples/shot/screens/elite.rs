//! `elite:map|fight|reward|traveler`: an elite's screens, the first node in reach made one.

use super::walk::start_run;
use client::state::Fight;
use client::target::{Go, RunGo, Target};
use duel_core::run::NodeKind;

pub(super) fn elite(fight: &mut Fight, at_screen: &str) {
    start_run(&mut fight.session);
    let Some(run) = fight.session.flow.run_mut() else {
        return;
    };
    let ids = |all: &[&str]| all.iter().map(|id| (*id).to_owned()).collect();
    run.gear.worn = ids(&["worn_quill", "ink_stained_cuffs", "unfinished_bar"]);
    run.gear.bag = ids(&[
        "gavel_of_the_verdict",
        "mask_of_the_last_act",
        "raven_cloak",
    ]);
    let at = run.choices()[0];
    let node = &mut run.map.floors[at.0][at.1];
    (node.kind, node.enemy) = (NodeKind::Elite, "ringborn".into());
    node.event = String::new();
    match at_screen {
        "traveler" => {
            fight.click(Target::Screen(Go::Run(RunGo::Traveler)));
            fight.click(Target::Screen(Go::Run(RunGo::Piece(0))));
        }
        "fight" => fight.click(Target::Screen(Go::Run(RunGo::Node(at)))),
        "reward" => {
            fight.click(Target::Screen(Go::Run(RunGo::Node(at))));
            fight.session.win_fight(20);
        }
        _ => {}
    }
}
