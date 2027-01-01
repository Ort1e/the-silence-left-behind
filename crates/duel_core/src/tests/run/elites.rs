//! The elites of a map, and their loot.

use super::*;
use crate::run::Spoils;

/// What `rules.map.elites` promises, over many maps: elites above the chest, against an enemy with a signature
/// piece, none met twice on a path, and luck for the rest: some maps have none, some force one.
#[test]
fn elites_are_left_to_luck() {
    let c = test_content();
    let rules = c.rules.map.elites;
    let (mut none, mut forced) = (0, 0);
    for seed in 0..200 {
        for biome in 0..c.biomes.len() {
            let map = Map::generate_biome(c, seed, biome).unwrap();
            // The fewest elites a way up can meet from each node, top floor first.
            let mut above: Vec<usize> = Vec::new();
            let mut count = 0;
            for (f, floor) in map.floors.iter().enumerate().rev() {
                above = floor
                    .iter()
                    .map(|n| {
                        let here = usize::from(n.kind == NodeKind::Elite);
                        here + n.next.iter().map(|&i| above[i]).min().unwrap_or(0)
                    })
                    .collect();
                for (i, n) in floor.iter().enumerate() {
                    if n.kind == NodeKind::Fight || n.kind == NodeKind::Elite {
                        assert!(
                            !later(&map, (f, i)).contains(&n.enemy),
                            "seed {seed}: twice"
                        );
                    }
                }
                for n in floor.iter().filter(|n| n.kind == NodeKind::Elite) {
                    count += 1;
                    assert!(Some(f) > c.rules.map.chest_floor, "seed {seed}: floor {f}");
                    assert!(c.signature("dirgewrought", &n.enemy).is_some());
                }
            }
            assert!(count <= rules.nodes, "seed {seed}: {count} elites");
            none += usize::from(count == 0);
            forced += usize::from(above.iter().all(|&n| n > 0));
        }
    }
    assert!(none > 0 && forced > 0, "{none} without, {forced} forced");
}

/// The enemies met on any way up from `at`, itself aside.
fn later(map: &Map, at: NodeRef) -> Vec<String> {
    let mut todo = vec![at];
    let mut met = Vec::new();
    while let Some((f, i)) = todo.pop() {
        for &j in &map.floors[f][i].next {
            met.push(map.floors[f + 1][j].enemy.clone());
            todo.push((f + 1, j));
        }
    }
    met
}

/// A run that has come to the first node of `kind`, in a fight there.
pub(super) fn fighting(c: &Content, kind: NodeKind) -> (Run, NodeRef) {
    for seed in 0..50 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        let floors = run.map.floors.iter().enumerate();
        let found = floors
            .flat_map(|(f, nodes)| nodes.iter().enumerate().map(move |(i, n)| ((f, i), n.kind)))
            .find(|&(_, k)| k == kind);
        if let Some((at, _)) = found {
            run.path.push(at);
            run.state = RunState::Fight;
            return (run, at);
        }
    }
    panic!("no {kind:?} in 50 maps");
}

#[test]
fn an_elite_ranks_higher_and_wears_its_piece() {
    let c = test_content();
    let (run, at) = fighting(c, NodeKind::Elite);
    let ranks = &c.rules.ranks;
    assert_eq!(run.rank(c, at), ranks.after_chest + ranks.elite);
    let enemy = &run.map.node(at).unwrap().enemy;
    let piece = c.signature("dirgewrought", enemy).unwrap();
    assert_eq!(
        run.fight_setup(c, at, false).enemy_gear,
        std::slice::from_ref(&piece.id)
    );
}

#[test]
fn a_piece_already_held_turns_into_shards() {
    let c = test_content();
    let (mut run, at) = fighting(c, NodeKind::Elite);
    let piece = run.enemy_gear(c, at)[0].clone();
    run.gear.bag.push(piece);
    let mut without = run.clone();
    without.gear.bag.clear();
    run.end_fight(c, Outcome::Won, run.start_life, None)
        .unwrap();
    without
        .end_fight(c, Outcome::Won, without.start_life, None)
        .unwrap();
    let shards = c.rules.gear.elite_shards;
    assert_eq!(run.gear.spoils, Some(Spoils::Shards(shards)));
    assert_eq!(run.shards, without.shards + shards);
}

/// The boss offers its own piece among the three; the Reminder never sells a signature one.
#[test]
fn a_signature_piece_is_found_only_on_its_wearer() {
    let c = test_content();
    let (mut run, at) = fighting(c, NodeKind::Boss);
    let own = run.enemy_gear(c, at);
    assert_eq!(own.len(), 1, "the first boss wears a piece");
    let elsewhere = run.missing_gear(c);
    for id in &elsewhere {
        let piece = c.piece(id).unwrap();
        assert!(piece.signature_of.is_none(), "{id}");
        assert!(
            c.finds("dirgewrought", piece),
            "{id} is the other traveler's"
        );
    }
    run.end_fight(c, Outcome::Won, run.start_life, None)
        .unwrap();
    run.upgrade(c, 0).unwrap();
    let RunState::Gear(offered) = &run.state else {
        panic!("no gear: {:?}", run.state);
    };
    assert_eq!(offered[0], own[0]);
    assert_eq!(offered.len(), c.rules.gear.boss_offered);
}
