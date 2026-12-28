//! The bot that looks ahead, and the imagined fights it plays in.

use super::*;
use crate::bot::{Greedy, Limits, Pilot, Planner};

mod imagine;
mod planner;

/// Every enemy's name: a fight against each.
pub(in crate::tests) fn enemies(c: &Content) -> Vec<String> {
    c.enemies.iter().map(|e| e.id.clone()).collect()
}

/// A search short enough for a test.
const SHORT: Limits = Limits {
    worlds: 2,
    beam: 2,
    nodes: 12,
};

/// Plays the fight to its end; `before` sees each decision.
fn play(g: &mut Game, pilot: &mut dyn Pilot, mut before: impl FnMut(&Game)) {
    for _ in 0..2000 {
        if g.outcome.is_some() {
            return;
        }
        before(g);
        let a = pilot.choose(g, &g.legal_actions());
        g.apply(a).expect("a pilot chooses a legal action");
    }
}

/// The zones of the enemy's face-down monsters and spells/traps.
fn hidden(g: &Game) -> (Vec<usize>, Vec<usize>) {
    let zones = 0..g.rules.zones;
    let monster = |&z: &usize| matches!(&g.board.enemy.monsters[z], Some(m) if m.face_down);
    let set = |&z: &usize| matches!(&g.board.enemy.spell_traps[z], Some(s) if s.face_down);
    (
        zones.clone().filter(monster).collect(),
        zones.filter(set).collect(),
    )
}

/// The same fight for the player, with everything they can't see changed.
fn swapped(g: &Game) -> Game {
    let mut other = g.clone();
    other.reseed(0xD1FF);
    other.board.player.deck.reverse();
    if let Some(crate::game::Prompt::Pick { options, .. }) = &mut other.queue.prompt {
        options.reverse();
    }
    let (monsters, sets) = hidden(g);
    let all = 0..g.reg.cards.len();
    for z in monsters {
        let m = other.board.enemy.monsters[z].as_mut().unwrap();
        let mut burrowers = all.clone().filter(|&c| g.card(c).burrow.is_some());
        m.card = burrowers.find(|&c| c != m.card).unwrap();
    }
    for z in sets {
        let s = other.board.enemy.spell_traps[z].as_mut().unwrap();
        let mut traps = all
            .clone()
            .filter(|&c| g.card(c).enemy && g.card(c).kind == Kind::Trap);
        s.card = traps.find(|&c| c != s.card).unwrap();
    }
    other
}
