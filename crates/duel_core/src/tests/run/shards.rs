//! Memory shards: won by fights and events, saved with the run.

use super::*;
use crate::run::{RunSave, RunState};

/// Enters the next fight and wins it, leaving the reward; the shards the fight paid (an event met on the way there
/// pays its own).
fn win_fight(c: &Content, run: &mut Run) -> u32 {
    let node = next_fight(c, run);
    let before = run.shards;
    let _ = run.enter(c, node, false).unwrap();
    run.end_fight(c, Outcome::Won, c.rules.player_life_points, None)
        .unwrap();
    if let RunState::Reward(_) = run.state {
        run.take(c, &[]).unwrap();
    }
    run.shards - before
}

#[test]
fn a_run_starts_without_shards_and_a_win_pays_them() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    assert_eq!(run.shards, 0);
    let (min, max) = c.rules.shards.per_fight;
    let first = win_fight(c, &mut run);
    assert!((min..=max).contains(&first), "{first}");
    let second = win_fight(c, &mut run);
    assert!((min..=max).contains(&second), "{second}");
}

#[test]
fn a_loss_pays_nothing() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    let node = next_fight(c, &mut run);
    let _ = run.enter(c, node, false).unwrap();
    run.end_fight(c, Outcome::Lost, 0, None).unwrap();
    assert_eq!(run.shards, 0);
}

#[test]
fn shards_are_saved_with_the_run() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    win_fight(c, &mut run);
    let save = run.save().expect("on the map");
    let text = ron::to_string(&save).unwrap();
    let back: RunSave = ron::from_str(&text).unwrap();
    assert_eq!(back.restore(c).unwrap().shards, run.shards);
}

#[test]
fn the_amount_is_drawn_from_the_seed_and_varies() {
    let c = test_content();
    let (min, max) = c.rules.shards.per_fight;
    let amount = |seed: u64| {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        win_fight(c, &mut run)
    };
    let all: Vec<u32> = (0..40).map(amount).collect();
    assert!(all.iter().all(|n| (min..=max).contains(n)), "{all:?}");
    assert_eq!(
        all,
        (0..40).map(amount).collect::<Vec<_>>(),
        "same seed, same amount"
    );
    assert!(all.iter().any(|&n| n != all[0]), "never varies: {all:?}");
    assert!(all.contains(&min) && all.contains(&max), "{all:?}");
}
