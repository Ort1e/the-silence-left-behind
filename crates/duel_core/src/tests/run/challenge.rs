//! A race against Mirror Bot, set up: same run for both, the bot's played apart, the stamp of this game.

use super::*;
use crate::bot::Limits;
use crate::content::Content;
use crate::run::NodeKind;
use crate::run::challenge::{Challenge, RunResult, Stamp};
use crate::run::mirror;
use crate::run::{Choice, TrailStep};
use std::cmp::Ordering;

fn small() -> Limits {
    Limits {
        worlds: 3,
        beam: 3,
        nodes: 30,
    }
}

fn bot(c: &Content, challenge: &Challenge) -> RunResult {
    let mut job = challenge.job(c, small()).unwrap();
    loop {
        if let Some(result) = job.step(c).unwrap() {
            return result;
        }
    }
}

#[test]
fn a_challenge_is_the_same_run_and_the_bot_plays_it_apart() {
    let c = test_content();
    let (challenge, run) = Challenge::new(c, "dirgewrought", 7, &[], Default::default()).unwrap();
    // Being raced changes nothing in the run.
    let plain = Run::new_with(c, "dirgewrought", 7, &[]).unwrap();
    assert_eq!(format!("{run:?}"), format!("{plain:?}"));
    assert_eq!(run.state, RunState::Map);
    assert_eq!((challenge.stamp, challenge.mirror), (Stamp::now(c), None));
    let (_, played) = mirror::play(c, run, small()).unwrap();
    assert_eq!(bot(c, &challenge), played);
    assert_eq!(bot(c, &challenge), played);
}

#[test]
fn a_record_keeps_the_setup_and_compares_the_player_to_the_bot() {
    let c = test_content();
    let (mut challenge, _) = Challenge::new(c, "dirgewrought", 3, &[], Default::default()).unwrap();
    let won = RunResult {
        won: true,
        floors: 99,
        life: 1,
    };
    let early = challenge.finish(won, Vec::new());
    assert_eq!(early.outcome(), None, "the bot is not done");
    assert_eq!(early.challenge(), challenge);
    challenge.mirror = Some(bot(c, &challenge));
    let record = challenge.finish(won, Vec::new());
    assert_eq!(
        (record.seed, record.archetype.as_str(), record.stamp),
        (3, "dirgewrought", challenge.stamp)
    );
    assert_eq!(record.mirror, challenge.mirror);
    assert_eq!(record.outcome(), Some(Ordering::Greater));
}

#[test]
fn a_run_lost_on_the_map_keeps_its_floors_and_no_life() {
    let c = test_content();
    let (_, run) = Challenge::new(c, "dirgewrought", 2, &[], Default::default()).unwrap();
    let lost = RunResult::lost(&run);
    assert_eq!((lost.won, lost.floors, lost.life), (false, 0, 0));
}

#[test]
fn the_bots_trail_gives_its_run_again_without_playing_the_fights() {
    let c = test_content();
    let (challenge, new) = Challenge::new(c, "dirgewrought", 1, &[], Default::default()).unwrap();
    let mut job = challenge.job(c, small()).unwrap();
    let result = loop {
        if let Some(result) = job.step(c).unwrap() {
            break result;
        }
    };
    let trail = job.take_trail();
    let mut run = new.clone();
    for step in &trail {
        step.apply(c, &mut run).unwrap();
    }
    assert_eq!(RunResult::of(&run), Some(result));

    // Up to a fight: the same fight again.
    let at = trail
        .iter()
        .rposition(|s| matches!(s, TrailStep::Do(Choice::Node(n)) if new.map.node(*n).is_some_and(|n| n.kind == NodeKind::Fight)))
        .unwrap();
    let fight = || {
        let mut run = new.clone();
        for step in &trail[..at] {
            step.apply(c, &mut run).unwrap();
        }
        let game = trail[at].apply(c, &mut run).unwrap().unwrap();
        format!("{:?} {:?}", game.board.player, game.board.enemy)
    };
    assert_eq!(fight(), fight());
}
