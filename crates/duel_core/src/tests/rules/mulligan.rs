//! The opening hand's mulligan: no monster to summon without tribute, one new hand.

use super::*;

/// Hands with no monster that needs no tribute, over 300 seeds, and the largest hand seen.
fn bricks(mulligan: bool) -> (usize, usize) {
    let c = test_content();
    let mut rules = c.rules.clone();
    rules.mulligan = mulligan;
    let (mut bad, mut largest) = (0, 0);
    for seed in 0..300 {
        let g = Game::new(
            rules.clone(),
            c.cards.clone(),
            c.enemy("gleaners").unwrap().clone(),
            seed,
            PlayerSetup {
                deck: c.expand(&c.archetype("dirgewrought").unwrap().starter.main),
                player_first: Some(true),
                ..PlayerSetup::default()
            },
        );
        largest = largest.max(g.board.player.hand.len());
        let playable = g.board.player.hand.iter().any(|&id| {
            let d = g.card(id);
            d.kind.is_monster() && rules.tributes_for(d.level) == 0
        });
        bad += usize::from(!playable);
    }
    (bad, largest)
}

#[test]
fn a_hand_with_no_monster_to_summon_is_drawn_again_once() {
    let (without, _) = bricks(false);
    let (with, largest) = bricks(true);
    assert!(without > 0, "the starter deck does deal such hands");
    assert!(with < without, "{with} against {without}");
    assert_eq!(largest, 3, "the new hand has the opening size");
}
