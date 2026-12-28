//! When the greedy bot turns a monster face-down: a threat it can't beat or that is hitting it, or its own monster that
//! has something to lose by staying as it is. Never a healthy one of its own.

use super::trap;
use crate::card::{Action, CardId, Trigger};
use crate::game::{Game, Target, Who, Window};

/// What using `card` on `target` is worth on top of its base score, if it turns a monster face-down; `None` if it
/// doesn't. Negative: not now.
pub(super) fn value(g: &Game, card: CardId, target: &Option<Target>) -> Option<i32> {
    let mut effects = g.card(card).effects.iter();
    effects
        .find(|e| e.trigger == Trigger::OnActivate && matches!(e.action, Action::FlipFaceDown))?;
    let worth = match *target {
        Some(Target::EnemyMonster(z)) => threat(g, z).then(|| 10 + g.atk(Who::Enemy, z) / 100),
        Some(Target::OwnMonster(z)) => spoiled(g, z).then_some(5),
        _ => None,
    };
    Some(worth.unwrap_or(-100))
}

/// Whether the enemy monster is hitting us hard, or in our turn out-powers our monsters but wouldn't once it defends.
fn threat(g: &Game, zone: usize) -> bool {
    if g.enemy_turn() {
        return matches!(&g.queue.window, Some(Window::Attack { attacker, target })
            if *attacker == zone && trap::attack_hurts(g, zone, *target));
    }
    let Some(m) = &g.board.enemy.monsters[zone] else {
        return false;
    };
    let ours = (0..g.rules.zones)
        .filter(|&z| matches!(&g.board.player.monsters[z], Some(m) if m.attack_position))
        .map(|z| g.atk(Who::Player, z))
        .max();
    let wall = g.card(m.card).def;
    m.attack_position && ours.is_some_and(|atk| atk <= g.atk(Who::Enemy, zone) && atk > wall)
}

/// Whether our monster is negated, or weaker than its card says.
fn spoiled(g: &Game, zone: usize) -> bool {
    let monster = g.board.player.monsters[zone].as_ref();
    monster.is_some_and(|m| m.negated || g.atk(Who::Player, zone) < g.card(m.card).atk)
}
