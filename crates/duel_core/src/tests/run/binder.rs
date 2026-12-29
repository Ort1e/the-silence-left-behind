//! The binder and the difficulty levels: what a run starts with and what it adds.

use super::elites::fighting;
use super::*;
use crate::Outcome;
use crate::content::Stat;
use crate::run::{MAX_TEMPER, Start};

fn start(ids: &[(&str, u8)], level: u32) -> Start {
    let pieces = ids.iter().map(|&(id, t)| (id.to_owned(), t)).collect();
    Start { pieces, level }
}

fn begun(c: &Content, with: &Start) -> Run {
    let mut run = Run::new(c, "dirgewrought", 4).unwrap();
    run.begin_with(c, with);
    run
}

#[test]
fn an_empty_binder_offers_nothing() {
    let c = test_content();
    let run = begun(c, &Start::default());
    assert_eq!(run.gear_offered(), None);
    assert!(!run.choices().is_empty());
}

#[test]
fn a_run_chooses_its_first_piece_among_three_before_it_leaves() {
    let c = test_content();
    let ids = [
        ("walking_staff", 0),
        ("plain_scarf", 0),
        ("blank_letter", 0),
        ("patched_coat", 0),
    ];
    let mut run = begun(c, &start(&ids, 0));
    let offer = run.gear_offered().unwrap().to_vec();
    assert_eq!(offer.len(), 3);
    assert!(run.choices().is_empty());
    run.take_gear(c, Some(1)).unwrap();
    assert_eq!(run.gear.worn, [offer[1].clone()]);
    assert_eq!(run.gear.first.as_ref(), Some(&offer[1]));
    assert_eq!(run.gear_offered(), None);
    assert!(!run.choices().is_empty());
}

#[test]
fn a_tempered_piece_gives_more_of_its_main_stat() {
    let c = test_content();
    let mut run = begun(c, &start(&[("walking_staff", 2)], 0));
    run.take_gear(c, Some(0)).unwrap();
    assert_eq!(run.stat(c, Stat::Vigor), 3);
    assert_eq!(run.start_life, run.max_life(c));
}

#[test]
fn beating_a_boss_tempers_what_is_worn_and_records_its_piece() {
    let c = test_content();
    let (mut run, at) = fighting(c, NodeKind::Boss);
    run.gain_gear(c, "walking_staff");
    let own = run.enemy_gear(c, at)[0].clone();
    run.finish(c, Outcome::Won, run.start_life).unwrap();
    let found = run.earned().unwrap();
    assert_eq!(found.get("walking_staff"), Some(&1));
    assert_eq!(found.get(&own), Some(&0));
}

#[test]
fn a_cheated_run_adds_nothing_and_opens_no_level() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 4).unwrap();
    run.state = RunState::Won;
    assert_eq!(run.level_opened(c), Some(1));
    run.cheated = true;
    assert_eq!(run.level_opened(c), None);
    assert_eq!(run.earned(), None);
}

#[test]
fn a_level_adds_a_rank_and_the_steps_come_again_past_the_gear() {
    let c = test_content();
    let top = c.rules.ranks.levels;
    let run = begun(c, &start(&[], top));
    let at = run.choices()[0];
    assert_eq!(run.rank(c, at), top);
    let ranks = &c.rules.ranks;
    let gear = ranks.steps.len() as u32 + 1;
    assert_eq!(ranks.bonus(gear), ranks.bonus(gear - 1));
    assert!(ranks.bonus(gear + 1).life_percent > ranks.bonus(gear).life_percent);
    assert_eq!(MAX_TEMPER, 2);
}
