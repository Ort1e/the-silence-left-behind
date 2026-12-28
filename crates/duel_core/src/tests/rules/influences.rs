//! What acts on a monster, listed by source (`Game::influences`): the list adds up to its ATK and DEF.

use super::*;
use crate::game::{Cause, FieldSpellTrap, Influence};

#[test]
fn each_source_is_listed_and_they_add_up_to_the_atk() {
    let mut g = quiet(1, true);
    let knight = id(&g, "knight");
    let spire = id(&g, "unfinished_spire");
    g.board.player.monsters[0] = monster(knight);
    g.board.player.field_spell = Some(FieldSpellTrap {
        card: spire,
        face_down: false,
        set_half_turn: 0,
        equipped_to: None,
        counters: 0,
        waiting: false,
    });
    let m = g.board.player.monsters[0].as_mut().expect("the knight");
    m.turn_boost = 200;
    m.cannot_attack = true;
    let listed = g.influences(Who::Player, 0);
    assert_eq!(
        listed,
        [
            Influence::Stats {
                from: Cause::ThisTurn,
                atk: 200,
                def: 0
            },
            Influence::Stats {
                from: Cause::Card(spire),
                atk: 300,
                def: 0
            },
            Influence::CannotAttack,
        ]
    );
    assert_eq!(g.atk(Who::Player, 0), g.card(knight).atk + 500);
}

#[test]
fn a_face_down_monster_lists_nothing() {
    let mut g = quiet(1, true);
    g.board.player.monsters[0] = monster(id(&g, "knight"));
    let m = g.board.player.monsters[0].as_mut().expect("the knight");
    (m.face_down, m.turn_boost) = (true, 200);
    assert!(g.influences(Who::Player, 0).is_empty());
}
