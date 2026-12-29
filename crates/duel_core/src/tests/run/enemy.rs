//! The enemy of each fight node: no enemy twice on a path.

use std::collections::{HashMap, HashSet};

use super::*;

const MOST_MET: usize = 6;

/// Panics if a path from `at` meets an enemy twice before the boss; `met`: the enemies before it.
fn check_no_repeat(map: &Map, at: NodeRef, met: &[&str], label: &str) {
    let n = map.node(at).unwrap();
    let mut met = met.to_vec();
    if matches!(n.kind, NodeKind::Fight | NodeKind::Elite) {
        assert!(
            !met.contains(&n.enemy.as_str()),
            "{label}: {} twice",
            n.enemy
        );
        met.push(&n.enemy);
    }
    // However many enemies there are, a run meets only some of them.
    assert!(met.len() <= MOST_MET, "{label}: {met:?}");
    for &i in &n.next {
        check_no_repeat(map, (at.0 + 1, i), &met, label);
    }
}

#[test]
fn no_path_meets_an_enemy_twice() {
    let c = test_content();
    let mut held: HashMap<String, usize> = HashMap::new();
    let mut layouts = HashSet::new();
    for seed in 0..1000 {
        let map = Map::generate(c, seed).unwrap();
        for i in 0..map.floors[0].len() {
            check_no_repeat(&map, (0, i), &[], &format!("seed {seed}"));
        }
        for n in map.floors.iter().flatten() {
            let fight = n.kind.fights();
            assert_eq!(fight, c.enemy(&n.enemy).is_some(), "{n:?}");
            if let Some(e) = c.enemy(&n.enemy) {
                assert_eq!(e.boss, n.kind == NodeKind::Boss, "seed {seed}: {n:?}");
            }
            if matches!(n.kind, NodeKind::Fight | NodeKind::Elite) {
                *held.entry(n.enemy.clone()).or_default() += 1;
            }
        }
        let enemies: Vec<&str> = map
            .floors
            .iter()
            .flatten()
            .map(|n| n.enemy.as_str())
            .collect();
        layouts.insert(enemies.join(" "));
    }
    assert!(layouts.len() > 990, "{} layouts", layouts.len());
    let total: usize = held.values().sum();
    // The map of the first biome: its enemies only.
    let ordinary = c.biomes[0].enemies.len();
    assert_eq!(held.len(), ordinary);
    let fair = 1.0 / ordinary as f64;
    for (enemy, n) in held {
        let share = n as f64 / total as f64;
        assert!((share - fair).abs() < 0.04, "{enemy}: {share}");
    }
}

/// Two fights of a floor are mostly a choice between two enemies.
#[test]
fn fights_of_a_floor_mostly_differ() {
    let c = test_content();
    let (mut several, mut differ) = (0, 0);
    for seed in 0..200 {
        for floor in Map::generate(c, seed).unwrap().floors {
            let fights = floor
                .iter()
                .filter(|n| matches!(n.kind, NodeKind::Fight | NodeKind::Elite));
            let enemies: Vec<&str> = fights.map(|n| n.enemy.as_str()).collect();
            let distinct: HashSet<&str> = enemies.iter().copied().collect();
            several += usize::from(enemies.len() > 1);
            differ += usize::from(distinct.len() > 1);
        }
    }
    assert!(
        several > 100 && differ * 10 > several * 7,
        "{differ} of {several}"
    );
}

#[test]
fn a_map_needs_enough_enemies() {
    let mut c = test_content().clone();
    let mut kept = 0;
    c.enemies.retain(|e| {
        kept += usize::from(!e.boss);
        e.boss || kept <= 3
    });
    let e = Map::generate(&c, 1).unwrap_err();
    assert!(e.contains("enemies"), "{e}");
}

#[test]
fn a_map_needs_a_boss() {
    let mut c = test_content().clone();
    c.enemies.retain(|e| !e.boss);
    let e = Map::generate(&c, 1).unwrap_err();
    assert!(e.contains("boss"), "{e}");
}
