//! Which event each event node holds: drawn from the seed, no event twice on a path.

use super::paths::{below, of_kind};
use super::{Node, NodeKind};
use crate::rng::Rng;

/// Gives every event node one of `events` at random, never one that a node leading to it holds. Nodes
/// in floor order, going back when one has no event left. A path never meets more events than
/// there are, so an answer always exists (the nth event of every path, for one).
pub(super) fn name_events(
    floors: &mut [Vec<Node>],
    events: &[&str],
    rng: &mut Rng,
) -> Result<(), String> {
    let before = below(floors, NodeKind::Event);
    let nodes = of_kind(floors, NodeKind::Event);
    let mut chosen: Vec<usize> = Vec::with_capacity(nodes.len());
    if !choose(&before, events.len(), &mut chosen, rng) {
        return Err("data/events.ron: not enough events for the map".to_owned());
    }
    for (&(f, i), e) in nodes.iter().zip(chosen) {
        floors[f][i].event = events[e].to_owned();
    }
    Ok(())
}

fn choose(before: &[Vec<usize>], count: usize, chosen: &mut Vec<usize>, rng: &mut Rng) -> bool {
    let Some(taken) = before.get(chosen.len()) else {
        return true;
    };
    let mut free: Vec<usize> = (0..count)
        .filter(|e| taken.iter().all(|&n| chosen[n] != *e))
        .collect();
    rng.shuffle(&mut free);
    for e in free {
        chosen.push(e);
        if choose(before, count, chosen, rng) {
            return true;
        }
        chosen.pop();
    }
    false
}
