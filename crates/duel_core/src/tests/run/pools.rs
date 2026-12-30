//! Fights below the chest floor never reach the enemy's pool 3 (scenarios/enemies/*_chest.ron for the fight itself).

use super::*;

#[test]
fn fights_below_the_chest_stop_at_their_biomes_pool() {
    let c = test_content();
    let chest = c.rules.map.chest_floor.expect("a chest floor");
    for (seed, biome) in (1..=10).flat_map(|s| [(s, 0), (s, 1)]) {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        // The softening holds in every biome: pool 1 alone in the first, pool 3 kept out of the second.
        run.biome = biome;
        run.map = Map::generate_biome(c, seed, biome).unwrap();
        // The first floor is below the chest: any fight there is capped.
        let Some(node) = run
            .choices()
            .into_iter()
            .find(|&n| run.map.node(n).is_some_and(|n| n.kind == NodeKind::Fight))
        else {
            continue;
        };
        assert!(node.0 < chest);
        let g = run.enter(c, node, false).unwrap();
        let cap = c.biomes[biome]
            .pools_before_chest
            .or(c.rules.map.pools_before_chest);
        assert_eq!(
            g.enemy_ai.last_pool,
            cap.map(|n| n - 1),
            "seed {seed}, biome {biome}"
        );
    }
    // Any other fight plays all three pools.
    let g = fight(c, "dirgewrought", "ringborn", 1, None).unwrap();
    assert_eq!(g.enemy_ai.last_pool, None);
}

#[test]
fn the_runs_biome_sets_the_cap_not_the_enemys_first_one() {
    let mut c = test_content().clone();
    // The second biome meets an enemy the first one lists.
    c.biomes[1].enemies = c.biomes[0].enemies.clone();
    let mut run = Run::new(&c, "dirgewrought", 1).unwrap();
    run.biome = 1;
    run.map = Map::generate_biome(&c, 1, 1).unwrap();
    let node = run
        .choices()
        .into_iter()
        .find(|&n| run.map.node(n).is_some_and(|n| n.kind == NodeKind::Fight))
        .expect("a fight on the first floor");
    let wanted = c.biomes[1]
        .pools_before_chest
        .or(c.rules.map.pools_before_chest);
    let g = run.enter(&c, node, false).unwrap();
    assert_eq!(g.enemy_ai.last_pool, wanted.map(|n| n - 1));
}

#[test]
fn the_boss_keeps_all_its_life() {
    let c = test_content();
    let run = Run::new(c, "dirgewrought", 1).unwrap();
    for (biome, def) in c.biomes.iter().enumerate() {
        let mut run = run.clone();
        run.biome = biome;
        run.map = Map::generate_biome(c, 1, biome).unwrap();
        let boss = (c.rules.map.floors, 0);
        let kind = run.map.node(boss).map(|n| n.kind);
        assert_eq!(kind, Some(NodeKind::Boss));
        assert_eq!(run.enemy_life_percent(c, boss), None, "{}", def.id);
    }
}
