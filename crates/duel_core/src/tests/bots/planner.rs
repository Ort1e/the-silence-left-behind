//! The planner: deterministic, blind to hidden cards, sees a two-action win.

use super::*;
use crate::bot::wasted_recycle;

#[test]
fn same_seed_same_fight() {
    let c = test_content();
    let log = || {
        let mut g = fight(c, "dirgewrought", "gleaners", 12, None).unwrap();
        play(&mut g, &mut Planner::with_limits(12, SHORT), |_| ());
        g.log().to_vec()
    };
    assert_eq!(log(), log());
}

#[test]
fn never_peeks_at_the_deck_order_or_the_hidden_cards() {
    let c = test_content();
    let mut seen = 0;
    for enemy in enemies(c) {
        let mut g = fight(c, "dirgewrought", &enemy, 14, None).unwrap();
        let mut decision = 0;
        play(&mut g, &mut Greedy, |g| {
            decision += 1;
            let (monsters, sets) = hidden(g);
            seen += monsters.len() + sets.len();
            let choose =
                |g: &Game| Planner::with_limits(decision, SHORT).choose(g, &g.legal_actions());
            assert_eq!(choose(g), choose(&swapped(g)), "{enemy}, {decision}");
        });
    }
    assert!(seen > 50, "the enemies set cards: {seen}");
}

#[test]
fn choosing_leaves_the_fight_as_it_was() {
    let c = test_content();
    let mut g = fight(c, "dirgewrought", "ringborn", 15, None).unwrap();
    let mut rest = g.clone();
    let mut planner = Planner::with_limits(1, SHORT);
    play(&mut g, &mut Greedy, |g| {
        planner.choose(g, &g.legal_actions());
    });
    play(&mut rest, &mut Greedy, |_| ());
    assert_eq!(g.log(), rest.log());
}

/// Viol Shade (1200) and Sexton (1900) against a wall of 1000 DEF and 1900 life: the win is Viol Shade on the wall,
/// then Sexton directly.
fn two_action_win() -> Game {
    let mut g = quiet(5, false);
    g.board.player.monsters[0] = monster(with_atk(&mut g, "viol_shade", 1200));
    g.board.player.monsters[1] = monster(with_atk(&mut g, "sexton", 1900));
    let mut wall = FieldMonster::new(id(&g, "rb_toothbearer"), false);
    wall.def_override = Some(1000);
    g.board.enemy.monsters[0] = Some(wall);
    g.board.enemy.life_points = 1900;
    g
}

#[test]
fn finds_a_win_that_takes_two_actions() {
    let mut greedy = two_action_win();
    let turn = greedy.turn;
    while greedy.turn == turn && greedy.outcome.is_none() {
        let a = Greedy.choose(&greedy, &greedy.legal_actions());
        greedy.apply(a).unwrap();
    }
    assert_eq!(greedy.outcome, None, "the greedy bot spends Sexton on it");

    let mut g = two_action_win();
    let mut planner = Planner::new(1);
    for _ in 0..2 {
        let a = planner.choose(&g, &g.legal_actions());
        g.apply(a).unwrap();
    }
    assert_eq!(g.outcome, Some(Outcome::Won), "{:?}", g.log());
}

#[test]
fn never_wastes_a_recycle_card() {
    let c = test_content();
    for seed in 1..=40 {
        let mut g = fight(c, "dirgewrought", "mire", seed, None).unwrap();
        let mut planner = Planner::with_limits(seed, SHORT);
        play(&mut g, &mut Greedy, |g| {
            let choice = planner.choose(g, &g.legal_actions());
            assert!(!wasted_recycle(g, &choice), "seed {seed}: {:?}", g.log());
        });
    }
}
