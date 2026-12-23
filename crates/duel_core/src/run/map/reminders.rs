//! Which nodes are Reminders: every path meets between `rules.map.reminders` (min, max) of them.

use super::kinds::kind_on_paths;
use super::{Node, NodeKind};
use crate::rng::Rng;

/// Random layouts tried before giving up (a map with no Reminder is valid).
const TRIES: usize = 300;

/// Turns some fight nodes into Reminders, never on the first floor (no shard yet). Each try turns every
/// fight node into one with a chance that varies from try to try; the first layout in which every path
/// is within `limits` (min, max) is kept. Run after the events, so only fights are turned.
pub(super) fn place_reminders(floors: &mut [Vec<Node>], limits: (usize, usize), rng: &mut Rng) {
    if limits.1 == 0 {
        return;
    }
    let fights: Vec<(usize, usize)> = (1..floors.len())
        .flat_map(|f| (0..floors[f].len()).map(move |i| (f, i)))
        .filter(|&(f, i)| floors[f][i].kind == NodeKind::Fight)
        .collect();
    for attempt in 0..TRIES {
        // From 1 node in 8 to 1 in 3.
        let one_in = 8 - attempt * 5 / TRIES;
        let chosen: Vec<(usize, usize)> = fights
            .iter()
            .copied()
            .filter(|_| rng.below(one_in) == 0)
            .collect();
        for &(f, i) in &chosen {
            floors[f][i].kind = NodeKind::Reminder;
        }
        let (fewest, most) = kind_on_paths(floors, NodeKind::Reminder);
        if fewest >= limits.0 && most <= limits.1 {
            return;
        }
        for &(f, i) in &chosen {
            floors[f][i].kind = NodeKind::Fight;
        }
    }
}
