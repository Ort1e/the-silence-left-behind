//! Run life: the starting life shrinks with damage taken, rest sites give some back.

use super::*;
use crate::run::{Gain, NodeKind, RestStep, Run, RunState};

/// Wins the next fight with `life_left` and takes the first reward slots.
fn win(c: &Content, run: &mut Run, life_left: i32) {
    let node = next_fight(c, run);
    let _ = run.enter(c, node, false).unwrap();
    run.end_fight(c, Outcome::Won, life_left, None).unwrap();
    if let RunState::Reward(_) = run.state {
        run.take(c, &[0, 1]).unwrap();
    }
}

#[test]
fn damage_lowers_the_next_start_with_no_floor() {
    let c = test_content();
    let (max, l) = (c.rules.player_life_points, &c.rules.life);
    let mut run = Run::new(c, "dirgewrought", 5).unwrap();
    assert_eq!(run.start_life, max);
    win(c, &mut run, max);
    assert_eq!(run.start_life, max, "no damage, no loss");
    win(c, &mut run, max - 4000);
    assert_eq!(run.start_life, max - 4000 * l.loss_percent as i32 / 100);
    // The next fight starts there.
    let node = next_fight(c, &mut run);
    let g = run.enter(c, node, false).unwrap();
    assert_eq!(g.board.player.life_points, run.start_life);
    // No minimum, but a won fight never takes it all (life below 0 counts as 0).
    for start in [1, 3, 1000] {
        let mut low = run.clone();
        low.start_life = start;
        low.end_fight(c, Outcome::Won, -50_000, None).unwrap();
        let expected = start - start * l.loss_percent as i32 / 100;
        assert_eq!(low.start_life, expected);
        assert!(low.start_life > 0);
    }
}

/// What the rest site gave back.
fn rested(run: &Run) -> i32 {
    match run.state {
        RunState::Rest(RestStep::Done(Gain::Life(n))) => n,
        _ => panic!("{:?}", run.state),
    }
}

#[test]
fn a_rest_site_gives_part_of_the_maximum_life() {
    // No gear, so no elites: a piece taken on the way would move the maximum life.
    let mut c = test_content().clone();
    c.gear.clear();
    let c = &c;
    let (max, l) = (c.rules.player_life_points, &c.rules.life);
    for seed in 0..10 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        // Climb to the first rest site, winning at full life.
        let node = loop {
            let node = run.choices()[0];
            match run.map.node(node).unwrap().kind {
                NodeKind::Rest => break node,
                NodeKind::Chest => {
                    run.open_chest(c, node).unwrap();
                    run.take_chest_relic()
                        .unwrap_or_else(|_| run.leave_chest().unwrap());
                }
                NodeKind::Event => {
                    visit_event(c, &mut run, node);
                }
                NodeKind::Reminder => visit_reminder(c, &mut run, node),
                NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => win(c, &mut run, max),
            }
        };
        assert!(
            run.enter(c, node, false).is_err(),
            "a rest site has no fight"
        );
        assert!(
            run.rest(c).is_err() && run.leave_rest().is_err(),
            "not there yet"
        );
        // Never above the maximum.
        let mut hurt = run.clone();
        hurt.start_life = max - 100;
        hurt.open_rest(node).unwrap();
        assert_eq!(hurt.start_life, max - 100, "nothing before the choice");
        hurt.rest(c).unwrap();
        assert_eq!((rested(&hurt), hurt.start_life), (100, max));
        run.start_life = 1000;
        run.open_rest(node).unwrap();
        run.rest(c).unwrap();
        let healed = max * l.rest_percent as i32 / 100;
        assert_eq!(rested(&run), healed, "seed {seed}");
        assert_eq!(run.start_life, 1000 + healed);
        assert!(run.choices().is_empty());
        run.leave_rest().unwrap();
        assert_eq!(run.floors_cleared(), node.0 + 1);
    }
}

#[test]
fn every_node_of_the_rest_floor_is_a_rest_site() {
    let c = test_content();
    let Some(f) = c.rules.map.rest_floor else {
        return;
    };
    for seed in 0..50 {
        let run = Run::new(c, "dirgewrought", seed).unwrap();
        assert!(run.map.floors[f].iter().all(|n| n.kind == NodeKind::Rest));
        let others = run.map.floors.iter().enumerate().filter(|x| x.0 != f);
        for n in others.flat_map(|x| x.1) {
            assert_ne!(n.kind, NodeKind::Rest, "seed {seed}");
        }
    }
}

#[test]
fn rest_sites_dont_shift_the_run_sequence() {
    let mut c = test_content().clone();
    more_enemies(&mut c);
    // Event nodes are drawn among the other floors.
    c.rules.map.events = (0, 0);
    let mut plain = c.clone();
    plain.rules.map.rest_floor = None;
    for seed in 0..50 {
        let (a, b) = (
            Run::new(&c, "dirgewrought", seed).unwrap(),
            Run::new(&plain, "dirgewrought", seed).unwrap(),
        );
        for (fa, fb) in a.map.floors.iter().zip(&b.map.floors) {
            for (na, nb) in fa.iter().zip(fb) {
                assert_eq!((na.column, &na.next), (nb.column, &nb.next), "seed {seed}");
                // A path without a rest site has one more fight: other enemies.
                if na.kind == NodeKind::Boss {
                    assert_eq!(na.enemy, nb.enemy, "seed {seed}");
                }
            }
        }
        // Same fight seed for the first fight: same shuffled deck.
        let (mut a, mut b) = (a, b);
        // Not the same enemy: one that mills the player's deck would change the deck.
        let first = a.map.floors[0][0].enemy.clone();
        b.map.floors[0][0].enemy = first;
        let ga = a.enter(&c, (0, 0), false).unwrap();
        let gb = b.enter(&plain, (0, 0), false).unwrap();
        assert_eq!(ga.board.player.deck, gb.board.player.deck, "seed {seed}");
    }
}
