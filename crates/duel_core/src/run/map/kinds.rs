//! Which nodes are events: every path meets between `rules.map.events` (min, max) of them.

use super::{Node, NodeKind};
use crate::rng::Rng;

/// Single-node changes tried to mix the floors.
const FLIPS: usize = 200;

/// Turns some fight nodes into events. Starts from whole event floors at random, so every path has
/// the same count within the limits, then flips nodes at random and keeps only the flips after
/// which every path is still within them. `limits`: (min, max) events on a path.
pub(super) fn place_events(floors: &mut [Vec<Node>], limits: (usize, usize), rng: &mut Rng) {
    let is_fight = |floor: &Vec<Node>| floor.iter().all(|n| n.kind == NodeKind::Fight);
    let mut free: Vec<usize> = (0..floors.len())
        .filter(|&f| is_fight(&floors[f]))
        .collect();
    let max = limits.1.min(free.len());
    let min = limits.0.min(max);
    if max == 0 {
        return;
    }
    let nodes: Vec<(usize, usize)> = free
        .iter()
        .flat_map(|&f| (0..floors[f].len()).map(move |i| (f, i)))
        .collect();
    rng.shuffle(&mut free);
    free.truncate(min + rng.below(max - min + 1));
    for f in free {
        for n in &mut floors[f] {
            n.kind = NodeKind::Event;
        }
    }
    for _ in 0..FLIPS {
        let (f, i) = nodes[rng.below(nodes.len())];
        let before = floors[f][i].kind;
        floors[f][i].kind = match before {
            NodeKind::Event => NodeKind::Fight,
            _ => NodeKind::Event,
        };
        let (fewest, most) = kind_on_paths(floors, NodeKind::Event);
        if fewest < min || most > max {
            floors[f][i].kind = before;
        }
    }
}

/// The fewest and the most nodes of `kind` a path can meet.
pub(super) fn kind_on_paths(floors: &[Vec<Node>], kind: NodeKind) -> (usize, usize) {
    // The same from each node of the floor above, top floor first.
    let mut above: Vec<(usize, usize)> = Vec::new();
    for floor in floors.iter().rev() {
        above = floor
            .iter()
            .map(|n| {
                let own = usize::from(n.kind == kind);
                let next = || n.next.iter().map(|&i| above[i]);
                let fewest = next().map(|x| x.0).min().unwrap_or(0);
                let most = next().map(|x| x.1).max().unwrap_or(0);
                (own + fewest, own + most)
            })
            .collect();
    }
    let fewest = above.iter().map(|x| x.0).min().unwrap_or(0);
    let most = above.iter().map(|x| x.1).max().unwrap_or(0);
    (fewest, most)
}
