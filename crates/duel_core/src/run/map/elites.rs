//! Which fights are elites (docs/design/traveler.md, "Where gear comes from"): fights of the upper floors against an
//! enemy that has a signature piece. Nothing promises a way around one.

use super::paths::of_kind;
use super::{Node, NodeKind, NodeRef};
use crate::content::EliteRules;
use crate::rng::Rng;

/// Turns a random number of fights, from none to `rules.nodes`, into elites, from `from_floor` up. An elite is fought against one of `wearers`: its
/// own enemy if it is one, else one no path through the node meets, so none repeats. Run once the enemies are named.
pub(super) fn place_elites(
    floors: &mut [Vec<Node>],
    from_floor: usize,
    wearers: &[&str],
    rules: EliteRules,
    rng: &mut Rng,
) {
    let mut fights = of_kind(floors, NodeKind::Fight);
    fights.retain(|&(f, _)| f >= from_floor);
    rng.shuffle(&mut fights);
    // Those whose enemy can be one first: fewer enemies move.
    fights.sort_by_key(|&(f, i)| !wearers.contains(&floors[f][i].enemy.as_str()));
    let wanted = rng.below(rules.nodes + 1);
    let mut placed = 0;
    for at in fights {
        if placed == wanted {
            return;
        }
        let (f, i) = at;
        let own = floors[f][i].enemy.clone();
        let enemy = if wearers.contains(&own.as_str()) {
            Some(own.clone())
        } else {
            let met = met_on_paths(floors, at);
            let free: Vec<&&str> = wearers.iter().filter(|w| !met.contains(w)).collect();
            (!free.is_empty()).then(|| (*free[rng.below(free.len())]).to_owned())
        };
        let Some(enemy) = enemy else {
            continue;
        };
        floors[f][i].kind = NodeKind::Elite;
        floors[f][i].enemy = enemy;
        placed += 1;
    }
}

/// The enemies of every node that shares a path with `at`, itself aside.
fn met_on_paths(floors: &[Vec<Node>], at: NodeRef) -> Vec<&str> {
    let mut met = Vec::new();
    // Above: what `at` leads to, floor after floor.
    let mut here = vec![at.1];
    for f in at.0 + 1..floors.len() {
        here = here
            .iter()
            .flat_map(|&i| floors[f - 1][i].next.iter().copied())
            .collect();
        here.sort_unstable();
        here.dedup();
        met.extend(here.iter().map(|&i| floors[f][i].enemy.as_str()));
    }
    // Below: what leads to `at`.
    let mut here = vec![at.1];
    for f in (0..at.0).rev() {
        here = (0..floors[f].len())
            .filter(|&i| floors[f][i].next.iter().any(|n| here.contains(n)))
            .collect();
        met.extend(here.iter().map(|&i| floors[f][i].enemy.as_str()));
    }
    met
}
