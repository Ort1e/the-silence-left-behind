//! Imagined fights: the same for the player, other hidden cards, nothing shared with the real one.

use super::*;
use std::collections::HashSet;

fn sorted(v: &[CardId]) -> Vec<CardId> {
    let mut v = v.to_vec();
    v.sort_unstable();
    v
}

#[test]
fn what_the_player_sees_stays() {
    let c = test_content();
    for enemy in enemies(c) {
        let mut g = fight(c, "dirgewrought", &enemy, 3, None).unwrap();
        let mut rng = Rng::new(9);
        play(&mut g, &mut Greedy, |g| {
            let w = g.imagine(&mut rng);
            assert_eq!(w.board.player.hand, g.board.player.hand);
            assert_eq!(w.board.player.graveyard, g.board.player.graveyard);
            assert_eq!(sorted(&w.board.player.deck), sorted(&g.board.player.deck));
            assert_eq!(hidden(&w), hidden(g));
            assert_eq!(w.board.enemy.life_points, g.board.enemy.life_points);
            assert_eq!(w.legal_actions(), g.legal_actions(), "{enemy}");
            for z in 0..g.rules.zones {
                assert_eq!(w.atk(Who::Player, z), g.atk(Who::Player, z));
                if !g.face_down(Who::Enemy, z) {
                    assert_eq!(w.atk(Who::Enemy, z), g.atk(Who::Enemy, z));
                }
            }
            assert!(w.log().is_empty());
        });
    }
}

#[test]
fn what_is_hidden_changes_nothing() {
    let c = test_content();
    let mut seen = 0;
    for enemy in enemies(c) {
        let mut g = fight(c, "dirgewrought", &enemy, 4, None).unwrap();
        play(&mut g, &mut Greedy, |g| {
            let (monsters, sets) = hidden(g);
            seen += monsters.len() + sets.len();
            let (mut a, mut b) = (
                g.imagine(&mut Rng::new(5)),
                swapped(g).imagine(&mut Rng::new(5)),
            );
            assert_eq!(a.board.player.deck, b.board.player.deck);
            assert_eq!(
                format!("{:?}", a.board.enemy),
                format!("{:?}", b.board.enemy)
            );
            // Same chances after it (the options of a pick were listed in deck order).
            b.queue.prompt = a.queue.prompt.clone();
            for w in [&mut a, &mut b] {
                play(w, &mut Greedy, |_| ());
            }
            assert_eq!(a.log(), b.log());
        });
    }
    assert!(seen > 50, "the enemies set cards: {seen}");
}

#[test]
fn hidden_cards_come_from_the_pool_of_their_turn() {
    let c = test_content();
    let mut traps = HashSet::new();
    // The player goes first, so the enemy's first turn is its pool 1.
    let mut g = fight(c, "dirgewrought", "thornledger", 6, Some(true)).unwrap();
    g.apply(PlayerAction::EndTurn).unwrap();
    let pool = c.enemy("thornledger").unwrap().pools[0].traps.clone();
    let (_, sets) = hidden(&g);
    assert_eq!(sets.len(), 1, "it sets one trap in its first turn");
    let mut rng = Rng::new(2);
    for _ in 0..60 {
        let w = g.imagine(&mut rng);
        let card = w.board.enemy.spell_traps[sets[0]].as_ref().unwrap().card;
        traps.insert(g.card(card).id.clone());
    }
    assert_eq!(traps, pool.iter().cloned().collect::<HashSet<_>>());
    // Two set cards are never the same one.
    play(&mut g, &mut Greedy, |g| {
        let w = g.imagine(&mut rng);
        let cards = w.board.enemy.spell_traps.iter().flatten().map(|s| s.card);
        let all: Vec<CardId> = cards.collect();
        let distinct: HashSet<CardId> = all.iter().copied().collect();
        assert_eq!(all.len(), distinct.len(), "{all:?}");
    });
}

#[test]
fn burrowers_are_redrawn_too() {
    let c = test_content();
    let mut rng = Rng::new(3);
    let mut other = 0;
    for seed in 1..=5 {
        let mut g = fight(c, "dirgewrought", "burrowers", seed, None).unwrap();
        play(&mut g, &mut Greedy, |g| {
            let w = g.imagine(&mut rng);
            for z in hidden(g).0 {
                let card = |g: &Game| g.board.enemy.monsters[z].as_ref().map(|m| m.card);
                assert!(card(&w).is_some_and(|c| g.card(c).burrow.is_some()));
                other += usize::from(card(&w) != card(g));
            }
        });
    }
    assert!(other > 5, "{other}");
}

#[test]
fn playing_an_imagined_fight_leaves_the_real_one() {
    let c = test_content();
    for enemy in enemies(c) {
        let new = || fight(c, "dirgewrought", &enemy, 8, None).unwrap();
        let mut alone = new();
        play(&mut alone, &mut Greedy, |_| ());
        let mut watched = new();
        let mut rng = Rng::new(7);
        play(&mut watched, &mut Greedy, |g| {
            let mut w = g.imagine(&mut rng);
            let a = w.legal_actions().remove(0);
            w.apply(a).unwrap();
            play(&mut w, &mut Greedy, |_| ());
        });
        assert_eq!(alone.log(), watched.log(), "{enemy}");
    }
}
