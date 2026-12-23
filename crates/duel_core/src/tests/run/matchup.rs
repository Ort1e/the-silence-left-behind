//! The matchup path rule (`run::matchup::pick`): skips, easiest first, rests first, ties.

use crate::run::matchup::{Choice, SKIP_BELOW, at, pick};

fn fight(rank: usize, win: f64) -> Choice {
    Choice {
        rank,
        win: Some(win),
    }
}

fn other(rank: usize) -> Choice {
    Choice { rank, win: None }
}

#[test]
fn a_hard_fight_goes_last_when_an_easier_one_is_there() {
    let hard = fight(1, SKIP_BELOW - 0.1);
    assert_eq!(pick(&[hard, fight(1, 0.6)]), 1);
}

#[test]
fn a_hard_fight_is_taken_when_it_is_the_only_way() {
    assert_eq!(pick(&[fight(1, 0.3), fight(1, 0.2)]), 0);
}

#[test]
fn skipping_beats_the_sensible_rank() {
    // An event (rank 2) over a fight the bot loses to (rank 1): the skip decides.
    assert_eq!(pick(&[fight(1, 0.3), other(2)]), 1);
}

#[test]
fn among_the_rest_the_easiest_fight_first() {
    let choices = [fight(1, 0.7), fight(1, 0.9), fight(1, 0.8)];
    assert_eq!(pick(&choices), 1);
}

#[test]
fn a_rest_site_keeps_its_place_first() {
    assert_eq!(pick(&[fight(1, 0.9), other(0)]), 1);
}

#[test]
fn a_tie_takes_the_first() {
    assert_eq!(pick(&[other(1), other(1)]), 0);
}

#[test]
fn a_stage_past_the_table_uses_its_last() {
    let stages = [0.9, 0.5];
    assert_eq!(at(&stages, 1), Some(0.5));
    assert_eq!(at(&stages, 7), Some(0.5));
    assert_eq!(at(&[], 0), None);
}
