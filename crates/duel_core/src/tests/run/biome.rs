//! From one biome to the next: a boss leads to the next biome's map, with life back; the last boss wins the run.

use super::*;
/// A run in the boss fight of its current biome, with `life` to start it.
fn at_boss(run: &mut Run, life: i32) {
    run.path.push((run.map.boss_floor(), 0));
    run.start_life = life;
    run.state = RunState::Fight;
}

/// Beats the boss, takes the first upgrade if one is offered and no gear.
fn beat_boss(c: &Content, run: &mut Run) {
    run.end_fight(c, Outcome::Won, 1000, None).unwrap();
    if let RunState::Upgrade(_) = run.state {
        run.upgrade(c, 0).unwrap();
    }
    if let RunState::Gear(_) = run.state {
        run.take_gear(c, None).unwrap();
    }
}

#[test]
fn the_run_goes_through_the_deep_forest_then_the_old_theater() {
    let ids: Vec<String> = test_content().biomes.iter().map(|b| b.id.clone()).collect();
    assert_eq!(ids, ["deep_forest", "old_theater"]);
}

#[test]
fn the_first_boss_leads_to_the_next_biome_with_full_life() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    let first_map = run.map.clone();
    at_boss(&mut run, 2500);
    beat_boss(c, &mut run);
    assert_eq!(run.state, RunState::Map, "not won: a biome is left");
    assert_eq!(run.biome, 1);
    assert!(
        run.path.is_empty() && run.at().is_none(),
        "the new map starts at its bottom"
    );
    assert_ne!(run.map, first_map, "its own map");
    assert_eq!(
        run.map,
        Map::generate_biome(c, 3, 1).unwrap(),
        "drawn from the seed and the biome"
    );
    assert_eq!(
        run.start_life, c.rules.player_life_points,
        "full life on arrival"
    );
    // The deck, its upgrade and the powers come along.
    assert!(
        run.deck(c)
            .iter()
            .all(|&x| c.cards.get(x).id != "unfinished_spire")
    );
    at_boss(&mut run, 4000);
    beat_boss(c, &mut run);
    assert_eq!(run.state, RunState::Won, "the last boss wins the run");
}

#[test]
fn the_heal_on_arrival_is_a_number_of_the_rules() {
    let mut c = test_content().clone();
    c.rules.life.biome_heal_percent = 50;
    let mut run = Run::new(&c, "dirgewrought", 4).unwrap();
    at_boss(&mut run, 2500);
    beat_boss(&c, &mut run);
    assert_eq!(run.start_life, c.rules.player_life_points / 2);
    // Never lowered: more life than the heal gives stays.
    c.rules.life.biome_heal_percent = 0;
    let mut run = Run::new(&c, "dirgewrought", 4).unwrap();
    at_boss(&mut run, 2500);
    beat_boss(&c, &mut run);
    assert_eq!(run.start_life, 2500);
}

#[test]
fn a_run_saved_in_the_second_biome_comes_back_there() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 5).unwrap();
    at_boss(&mut run, 3000);
    beat_boss(c, &mut run);
    let text = ron::to_string(&run.save().unwrap()).unwrap();
    let back: crate::run::RunSave = ron::from_str(&text).unwrap();
    let back = back.restore(c).unwrap();
    assert_eq!((back.biome, &back.map), (1, &run.map));
    // The same save in a game with one biome is refused, not played on the wrong map.
    let mut one = test_content().clone();
    one.biomes.truncate(1);
    assert!(back.save().unwrap().restore(&one).is_err());
}
