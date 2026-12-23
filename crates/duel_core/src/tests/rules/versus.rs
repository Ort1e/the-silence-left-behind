//! Enemy-vs-enemy fights.

use super::*;

#[test]
fn a_versus_fight_finishes() {
    let c = test_content();
    let done = (1..=20)
        .filter(|&seed| {
            versus(c, "ringborn", "gleaners", seed)
                .unwrap()
                .outcome
                .is_some()
        })
        .count();
    assert!(done >= 15, "only {done} of 20 fights finished");
}

#[test]
fn the_same_seed_gives_the_same_versus_fight() {
    let c = test_content();
    let a = versus(c, "gleaners", "ringborn", 7).unwrap();
    let b = versus(c, "gleaners", "ringborn", 7).unwrap();
    assert_eq!(a.log(), b.log());
    assert_eq!(a.outcome, b.outcome);
}

#[test]
fn a_piloted_side_has_no_deck_hand_or_actions() {
    let c = test_content();
    for seed in 1..=5 {
        let g = versus(c, "ringborn", "ringborn", seed).unwrap();
        assert!(g.legal_actions().is_empty());
        assert!(g.board.player.deck.is_empty() && g.board.player.hand.is_empty());
        assert_eq!(g.board.player.fatigue, 0);
        assert!(g.log().iter().all(|l| !l.contains("You draw")));
    }
}

/// `start_field` on both sides (a scenario can't play a versus fight): Verdant Verdict's, and one given to Ringborn.
#[test]
fn both_sides_of_a_versus_fight_start_with_their_field_spell() {
    let mut c = test_content().clone();
    let e = c.enemies.iter_mut().find(|e| e.id == "ringborn").unwrap();
    e.start_field = Some("rb_overgrown_ring".to_owned());
    let g = versus(&c, "verdant_verdict", "ringborn", 3).unwrap();
    let log = g.log();
    let lines = log.iter().filter(|l| l.contains("already in play"));
    assert_eq!(lines.count(), 2);
}
