//! When the greedy bot answers in a response window: a set trap is worth its card only against a threat, so it
//! is held for one (the attack that would cost a monster or the life, the enemy summon that would beat the board).

use crate::card::{Action, Cost};
use crate::game::{Game, Who, Window};

/// A direct attack of at least this much ATK is answered; a weaker one is taken.
const HEAVY_HIT: i32 = 1800;

/// Below this much life left, a life cost is not paid for a trap.
const LOW_LIFE: i32 = 2000;

/// The score of using the trap set in `zone`, aimed at `choice`; negative when the window is not worth it.
pub(super) fn score(g: &Game, zone: usize, target_value: i32) -> i32 {
    let Some(w) = &g.queue.window else { return 70 };
    let Some(st) = &g.board.player.spell_traps[zone] else {
        return 70;
    };
    let effect = g.trap_answers(zone).and_then(|trigger| {
        let mut effects = g.card(st.card).effects.iter();
        effects.find(|e| e.trigger == trigger)
    });
    let Some(e) = effect else {
        return 70;
    };
    if let Some(Cost::Life(n)) = &e.cost
        && g.board.player.life_points - n < LOW_LIFE
    {
        return -1;
    }
    let worth = match (w, &e.action) {
        (
            Window::Attack { attacker, target },
            Action::NegateAttack | Action::ReflectAttack | Action::DestroyAttacker,
        ) => attack_hurts(g, *attacker, *target),
        (Window::OpponentSpecialSummoned { zone: z, .. }, _) => beats_board(g, *z),
        _ => true,
    };
    if worth { 70 + target_value } else { -1 }
}

/// Whether the attack would destroy the monster it hits, or hit the life hard.
pub(super) fn attack_hurts(g: &Game, attacker: usize, target: Option<usize>) -> bool {
    let atk = g.atk(Who::Enemy, attacker);
    match target {
        None => atk >= HEAVY_HIT,
        Some(z) => match &g.board.player.monsters[z] {
            Some(m) if m.attack_position => atk >= g.atk(Who::Player, z),
            Some(_) => atk > g.def(Who::Player, z),
            None => atk >= HEAVY_HIT,
        },
    }
}

/// Whether the summoned enemy monster is stronger than one of ours.
fn beats_board(g: &Game, zone: usize) -> bool {
    let atk = g.atk(Who::Enemy, zone);
    (0..g.rules.zones)
        .filter(|&z| g.board.player.monsters[z].is_some())
        .any(|z| g.atk(Who::Player, z) <= atk)
}
