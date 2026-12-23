//! Fights below the chest floor never reach the enemy's pool 3 (scenarios/enemies/*_chest.ron for the fight itself).

use super::*;

#[test]
fn fights_below_the_chest_stop_at_pool_2() {
    let c = test_content();
    let chest = c.rules.map.chest_floor.expect("a chest floor");
    for (seed, biome) in (1..=10).flat_map(|s| [(s, 0), (s, 1)]) {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        // The softening holds in every biome.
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
        assert_eq!(
            g.enemy_ai.last_pool(),
            Some(1),
            "seed {seed}, biome {biome}"
        );
    }
    // Any other fight plays all three pools.
    let g = fight(c, "dirgewrought", "ringborn", 1, None).unwrap();
    assert_eq!(g.enemy_ai.last_pool(), None);
}
