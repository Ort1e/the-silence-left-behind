//! Which enemy each fight node holds: drawn from the seed, no enemy twice on a path.

use super::paths::{below, of_kind};
use super::{Node, NodeKind, NodeRef};
use crate::rng::Rng;

/// Swaps tried to mix the enemies.
const SWAPS: usize = 200;

/// Gives every fight node one of `enemies`. Starts from the nth enemy of a random order for a node
/// that has n fights on the longest way there (two fights of a path never have the same n), then
/// swaps two enemies over whole groups of nodes, which keeps every path without a repeat; a swap that
/// repeats an enemy more within a floor is not kept.
pub(super) fn name_enemies(
    floors: &mut [Vec<Node>],
    enemies: &[&str],
    rng: &mut Rng,
) -> Result<(), String> {
    let before = below(floors, NodeKind::Fight);
    let mut depth: Vec<usize> = Vec::with_capacity(before.len());
    for b in &before {
        depth.push(b.iter().map(|&n| depth[n] + 1).max().unwrap_or(0));
    }
    let needed = depth.iter().map(|d| d + 1).max().unwrap_or(0);
    if needed > enemies.len() {
        return Err(format!(
            "data/enemies: a path of the map meets {needed} enemies, there are {}",
            enemies.len()
        ));
    }
    let nodes = of_kind(floors, NodeKind::Fight);
    let mut order: Vec<usize> = (0..enemies.len()).collect();
    rng.shuffle(&mut order);
    let mut held: Vec<usize> = depth.iter().map(|&d| order[d]).collect();
    if !held.is_empty() {
        let linked = linked(&before);
        let mut repeats = same_floor_repeats(&nodes, &held);
        for _ in 0..SWAPS {
            let (from, to) = (rng.below(held.len()), rng.below(enemies.len()));
            let mut new = held.clone();
            swap(&linked, &mut new, from, to);
            let now = same_floor_repeats(&nodes, &new);
            // The path is a choice: a floor offers different enemies when it can.
            if now <= repeats {
                (held, repeats) = (new, now);
            }
        }
    }
    for ((f, i), e) in nodes.into_iter().zip(held) {
        floors[f][i].enemy = enemies[e].to_owned();
    }
    Ok(())
}

/// How many pairs of fights of one floor hold the same enemy.
fn same_floor_repeats(nodes: &[NodeRef], held: &[usize]) -> usize {
    let mut out = 0;
    for (a, n) in nodes.iter().enumerate() {
        let later = nodes.iter().enumerate().skip(a + 1);
        out += later
            .filter(|&(b, m)| m.0 == n.0 && held[a] == held[b])
            .count();
    }
    out
}

/// For each node: those that share a path with it.
fn linked(before: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut out = before.to_vec();
    for (n, b) in before.iter().enumerate() {
        for &m in b {
            out[m].push(n);
        }
    }
    out
}

/// The enemy of node `from` and `to` trade places, over the nodes holding either that are linked
/// to `from` through such nodes.
fn swap(linked: &[Vec<usize>], held: &mut [usize], from: usize, to: usize) {
    let own = held[from];
    if own == to {
        return;
    }
    let mut group = vec![from];
    let mut next = 0;
    while let Some(&n) = group.get(next) {
        next += 1;
        for &m in &linked[n] {
            if (held[m] == own || held[m] == to) && !group.contains(&m) {
                group.push(m);
            }
        }
    }
    for n in group {
        held[n] = if held[n] == own { to } else { own };
    }
}
