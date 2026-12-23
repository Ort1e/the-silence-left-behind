//! Which nodes of a kind a path can meet before another.

use super::{Node, NodeKind, NodeRef};

/// The nodes of this kind, in floor order.
pub(super) fn of_kind(floors: &[Vec<Node>], kind: NodeKind) -> Vec<NodeRef> {
    (0..floors.len())
        .flat_map(|f| (0..floors[f].len()).map(move |i| (f, i)))
        .filter(|&(f, i)| floors[f][i].kind == kind)
        .collect()
}

/// For each node of this kind (floor order): those that lead to it, as indices in this list.
pub(super) fn below(floors: &[Vec<Node>], kind: NodeKind) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    // The nodes of the kind met before each node of the floor.
    let mut met: Vec<Vec<usize>> = vec![Vec::new(); floors.first().map_or(0, Vec::len)];
    for (f, floor) in floors.iter().enumerate() {
        let mut above: Vec<Vec<usize>> = vec![Vec::new(); floors.get(f + 1).map_or(0, Vec::len)];
        for (n, mut seen) in floor.iter().zip(met) {
            if n.kind == kind {
                out.push(seen.clone());
                seen.push(out.len() - 1);
            }
            for &i in &n.next {
                above[i].extend(&seen);
                above[i].sort_unstable();
                above[i].dedup();
            }
        }
        met = above;
    }
    out
}
