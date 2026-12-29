//! The map checks of a run scenario (`Map(...)`): its floors, and every path from the bottom to the boss.

use super::MapExpect;
use crate::content::Content;
use crate::run::{Map, NodeKind, NodeRef};

/// Every path from the bottom floor to the boss, as nodes.
fn paths(map: &Map) -> Vec<Vec<NodeRef>> {
    fn from(map: &Map, at: NodeRef, out: &mut Vec<Vec<NodeRef>>, path: &mut Vec<NodeRef>) {
        path.push(at);
        match map.node(at) {
            Some(n) if !n.next.is_empty() => {
                for &i in &n.next {
                    from(map, (at.0 + 1, i), out, path);
                }
            }
            _ => out.push(path.clone()),
        }
        path.pop();
    }
    let mut out = Vec::new();
    for i in 0..map.floors[0].len() {
        from(map, (0, i), &mut out, &mut Vec::new());
    }
    out
}

fn kind(map: &Map, at: NodeRef) -> NodeKind {
    map.node(at).map_or(NodeKind::Fight, |n| n.kind)
}

/// Checks `e` on `map` (the map of `seed`).
pub fn check(c: &Content, map: &Map, seed: u64, biome: usize, e: &MapExpect) -> Result<(), String> {
    let below = map.floors.len() - 1;
    if let Some(n) = e.floors
        && below != n
    {
        return Err(format!("{below} floors below the boss instead of {n}"));
    }
    for (floor, want, name) in [
        (e.chest_floor, NodeKind::Chest, "chest"),
        (e.rest_floor, NodeKind::Rest, "rest site"),
    ] {
        if let Some(f) = floor {
            let nodes = map.floors.get(f - 1).ok_or(format!("no floor {f}"))?;
            if nodes.iter().any(|n| n.kind != want) {
                return Err(format!("floor {f} isn't all {name}s"));
            }
        }
    }
    if e.boss_on_top {
        let top = &map.floors[below];
        if top.len() != 1 || top[0].kind != NodeKind::Boss {
            return Err("the top floor isn't one boss".into());
        }
        if map.floors[below - 1].iter().any(|n| n.next != [0]) {
            return Err("a node of the floor below the boss doesn't lead to it".into());
        }
    }
    for p in &paths(map) {
        check_path(map, e, p)?;
    }
    if e.seed_alone {
        let again = Map::generate_biome(c, seed, biome)?;
        if &again != map {
            return Err("the map isn't the seed's map".into());
        }
    }
    Ok(())
}

/// The checks of `e` that hold on every path up the map.
fn check_path(map: &Map, e: &MapExpect, p: &[NodeRef]) -> Result<(), String> {
    let count = |k: NodeKind| p.iter().filter(|&&at| kind(map, at) == k).count();
    let within = |what: &str, n: usize, (lo, hi): (usize, usize)| {
        if (lo..=hi).contains(&n) {
            Ok(())
        } else {
            Err(format!("a path meets {n} {what}, not {lo} to {hi}: {p:?}"))
        }
    };
    if let Some(r) = e.fights {
        within("fights", count(NodeKind::Fight) + count(NodeKind::Elite), r)?;
    }
    if let Some(r) = e.events {
        within("events", count(NodeKind::Event), r)?;
    }
    if let Some(r) = e.reminders {
        within("Reminders", count(NodeKind::Reminder), r)?;
    }
    if e.one_chest_one_rest && (count(NodeKind::Chest), count(NodeKind::Rest)) != (1, 1) {
        return Err(format!(
            "a path doesn't meet exactly one chest and one rest site: {p:?}"
        ));
    }
    let twice = |field: fn(&crate::run::Node) -> &String| {
        let mut seen: Vec<&String> = p
            .iter()
            .filter(|&&at| kind(map, at) != NodeKind::Boss)
            .filter_map(|&at| map.node(at).map(field))
            .filter(|s| !s.is_empty())
            .collect();
        let n = seen.len();
        seen.sort();
        seen.dedup();
        seen.len() != n
    };
    if e.no_enemy_twice && twice(|n| &n.enemy) {
        return Err(format!("a path meets an enemy twice: {p:?}"));
    }
    if e.no_event_twice && twice(|n| &n.event) {
        return Err(format!("a path meets an event twice: {p:?}"));
    }
    if e.one_column_steps {
        for w in p.windows(2) {
            let col = |at: NodeRef| map.node(at).map_or(0, |n| n.column) as i64;
            if kind(map, w[1]) != NodeKind::Boss && (col(w[0]) - col(w[1])).abs() > 1 {
                return Err(format!("a step moves more than one column: {p:?}"));
            }
        }
    }
    Ok(())
}
