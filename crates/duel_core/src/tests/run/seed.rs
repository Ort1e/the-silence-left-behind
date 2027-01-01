//! Run seeding: same seed = same run, neighboring seeds = unrelated maps, a node offers the same on any path.

use std::collections::HashSet;

use super::*;
use crate::run::{Map, NodeKind, NodeRef, Run, RunState};

#[test]
fn run_replays_from_seed() {
    let c = test_content();
    for seed in [0, 1, 2, 42, u64::MAX] {
        let (run, again) = (bot_run(c, seed), bot_run(c, seed));
        assert_eq!(run.map, again.map, "seed {seed}");
        assert_eq!(run.path, again.path, "seed {seed}");
        assert_eq!(run.cards, again.cards, "seed {seed}");
        assert_eq!(run.relics, again.relics, "seed {seed}");
        assert_eq!(run.state, again.state, "seed {seed}");
    }
}

#[test]
fn map_varies_with_seed() {
    let c = test_content();
    let maps: Vec<_> = (0..200)
        .map(|s| Run::new(c, "dirgewrought", s).unwrap().map)
        .collect();
    assert_ne!(maps[0], maps[1], "seeds 0 and 1 must differ");
    let distinct: HashSet<String> = maps.iter().map(|m| format!("{m:?}")).collect();
    assert!(
        distinct.len() >= 150,
        "only {} distinct maps in 200",
        distinct.len()
    );
    let starts: HashSet<usize> = maps
        .iter()
        .flat_map(|m| m.floors[0].iter().map(|n| n.column))
        .collect();
    assert_eq!(
        starts.len(),
        c.rules.map.width,
        "every bottom column is a start"
    );
    let first: HashSet<&str> = maps
        .iter()
        .flat_map(|m| m.floors[0].iter().map(|n| n.enemy.as_str()))
        .filter(|e| !e.is_empty())
        .collect();
    assert!(first.len() > 1, "the enemy draw never changes");
}

#[test]
fn the_map_depends_on_the_seed_alone() {
    let mut c = test_content().clone();
    let mut other = c.archetype("dirgewrought").unwrap().clone();
    other.id = "other".to_owned();
    c.archetypes.push(other);
    c.rules.doctrines_at_start.push("other".to_owned());
    c.rules.doctrines.push("other".to_owned());
    for seed in 0..50 {
        let map = Map::generate(&c, seed).unwrap();
        let mut run = Run::new(&c, "dirgewrought", seed).unwrap();
        assert_eq!(run.map, map, "seed {seed}");
        assert_eq!(Run::new(&c, "other", seed).unwrap().map, map, "seed {seed}");
        // What happens in the run doesn't touch it.
        let node = next_fight(&c, &mut run);
        let _ = run.enter(&c, node, false).unwrap();
        run.end_fight(&c, Outcome::Won, 1, None).unwrap();
        run.take(&c, &[0]).unwrap();
        assert_eq!(run.map, map, "seed {seed}");
    }
}

#[test]
fn the_seed_announced_before_a_fight_replays_it() {
    let c = test_content();
    for seed in 0..20 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        let node = next_fight(c, &mut run);
        let announced = run.next_fight_seed(node);
        let setup = run.fight_setup(c, node, false);
        assert_eq!(
            setup.player_first, None,
            "the fight seed decides who starts"
        );
        let g = run.enter(c, node, false).unwrap();
        let enemy = &run.map.node(node).unwrap().enemy;
        let replay = crate::fight_with(c, &run.archetype, enemy, announced, &setup).unwrap();
        assert_eq!(replay.player_first, g.player_first, "seed {seed}");
        assert_eq!(replay.board.player.hand, g.board.player.hand, "seed {seed}");
    }
}

/// The reward offered at `node` after winning `first`, which leads to it.
fn offer_after(c: &Content, seed: u64, first: NodeRef, node: NodeRef) -> Vec<CardId> {
    let mut run = Run::new(c, "dirgewrought", seed).unwrap();
    for n in [first, node] {
        if run.map.node(n).unwrap().kind != NodeKind::Fight {
            return Vec::new();
        }
        run.enter(c, n, false).unwrap();
        run.end_fight(c, Outcome::Won, c.rules.player_life_points, None)
            .unwrap();
        if n == node {
            let RunState::Reward(offer) = &run.state else {
                return Vec::new();
            };
            return offer.clone();
        }
        let RunState::Reward(offer) = &run.state else {
            return Vec::new();
        };
        let slots: Vec<usize> = (0..offer.len().min(1)).collect();
        run.take(c, &slots).unwrap();
    }
    Vec::new()
}

#[test]
fn a_node_offers_the_same_whatever_the_path_before() {
    let c = test_content();
    let mut compared = 0;
    for seed in 0..1000 {
        let run = Run::new(c, "dirgewrought", seed).unwrap();
        let firsts = run.choices();
        for &node in &run
            .map
            .node(firsts[0])
            .map(|_| {
                run.map.floors[1]
                    .iter()
                    .map(|n| (1, n.column))
                    .collect::<Vec<_>>()
            })
            .unwrap()
        {
            let parents: Vec<NodeRef> = firsts
                .iter()
                .copied()
                .filter(|&f| {
                    let mut r = run.clone();
                    r.path.push(f);
                    r.choices().contains(&node)
                })
                .collect();
            if let [a, b, ..] = parents[..] {
                let (x, y) = (offer_after(c, seed, a, node), offer_after(c, seed, b, node));
                if x.is_empty() || y.is_empty() {
                    continue;
                }
                assert_eq!(x, y, "seed {seed}, node {node:?}");
                compared += 1;
            }
        }
    }
    assert!(compared >= 5, "only {compared} comparisons");
}

/// A path from the start to the node before the first one of `kind`, and that node.
fn path_to(run: &Run, kind: NodeKind) -> Option<(Vec<NodeRef>, NodeRef)> {
    run.choices().into_iter().find_map(|node| {
        if run.map.node(node)?.kind == kind {
            return Some((run.path.clone(), node));
        }
        let mut next = run.clone();
        next.path.push(node);
        path_to(&next, kind)
    })
}

#[test]
fn a_chest_or_event_gives_the_same_whatever_was_drawn_before() {
    let c = test_content();
    for kind in [NodeKind::Chest, NodeKind::Event] {
        let mut compared = 0;
        for seed in 0..20 {
            let mut run = Run::new(c, "dirgewrought", seed).unwrap();
            let Some((path, node)) = path_to(&run, kind) else {
                continue;
            };
            run.path = path;
            // What other choices before would have left behind: more draws.
            let mut spent = run.clone();
            spent.rng.next_u64();
            let [a, b] = [run, spent].map(|mut r| {
                if kind == NodeKind::Chest {
                    r.open_chest(c, node).unwrap();
                } else {
                    visit_event(c, &mut r, node);
                }
                format!("{:?} {:?}", r.state, r.save())
            });
            assert_eq!(a, b, "seed {seed}, {kind:?}");
            compared += 1;
        }
        assert!(compared > 0, "{kind:?}: nothing tested");
    }
}
