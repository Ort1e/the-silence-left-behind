//! Each enemy's cards and behaviour.

use super::*;

/// The player's monster 0 attacks the enemy's `target` zone.
fn attack(g: &mut Game, target: usize) {
    let a = PlayerAction::Attack {
        attacker: 0,
        target: Some(target),
    };
    g.apply(a).unwrap();
}

mod accord;
mod amalgam;
mod burrowers;
mod fixed_zone;
mod gleaners;
mod lychgate;
mod mire;
mod old_stag;
mod ringborn;
mod symbiotes;
mod thornledger;
mod verdant_verdict;
