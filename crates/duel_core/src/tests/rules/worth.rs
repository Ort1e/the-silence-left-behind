//! `Game::worth_answering`, what the "Worth it" answers setting asks: a read of the open window a scenario can't
//! say (it is no rule of the fight, only when the screen stops for one).

use super::*;
use crate::game::Window;

/// An empty board, Toothbearer in the enemy's zone 0 with this ATK, `window` open.
fn board(enemy_atk: i32, window: Window) -> Game {
    let mut g = quiet(3, true);
    let toothbearer = with_atk(&mut g, "rb_toothbearer", enemy_atk);
    g.board.enemy.monsters[0] = monster(toothbearer);
    g.queue.window = Some(window);
    g
}

const ATTACK_ON_0: Window = Window::Attack {
    attacker: 0,
    target: Some(0),
};
const DIRECT: Window = Window::Attack {
    attacker: 0,
    target: None,
};

#[test]
fn no_window_is_not_worth_it() {
    let mut g = board(1000, DIRECT);
    g.queue.window = None;
    assert!(!g.worth_answering());
}

#[test]
fn a_direct_attack_is_worth_it_from_a_quarter_of_your_life() {
    let mut g = board(1000, DIRECT);
    g.board.player.life_points = 4001;
    assert!(!g.worth_answering());
    g.board.player.life_points = 4000;
    assert!(g.worth_answering());
}

#[test]
fn an_attack_is_worth_it_when_it_destroys_your_monster() {
    let mut g = board(1500, ATTACK_ON_0);
    let sexton = with_atk(&mut g, "sexton", 2000);
    g.board.player.monsters[0] = monster(sexton);
    assert!(!g.worth_answering(), "a weaker attacker destroys nothing");
    g.reg.edit(sexton).atk = 1500;
    assert!(g.worth_answering(), "an even fight destroys both");
    g.reg.edit(sexton).def = 1500;
    g.board.player.monsters[0].as_mut().unwrap().attack_position = false;
    assert!(
        !g.worth_answering(),
        "an even fight in defense destroys nothing"
    );
    g.reg.edit(sexton).def = 1400;
    assert!(g.worth_answering());
}

#[test]
fn a_set_trap_that_answers_the_event_is_worth_it() {
    let mut g = board(500, ATTACK_ON_0);
    let sexton = with_atk(&mut g, "sexton", 2000);
    let downbeat = costly_downbeat(&mut g);
    g.board.player.monsters[0] = monster(sexton);
    g.board.player.spell_traps[0] = Some(FieldSpellTrap {
        set_half_turn: 99,
        ..set_card(downbeat, true, 0).unwrap()
    });
    assert!(!g.worth_answering(), "Downbeat's cost can't be paid");
    g.board.player.graveyard = vec![id(&g, "lyre_wraith")];
    assert!(g.worth_answering());
}

#[test]
fn a_quick_effect_is_worth_it_when_it_can_aim_at_the_card_the_window_is_about() {
    let mut g = board(500, DIRECT);
    let (maestro, sexton) = (id(&g, "maestro_of_dust"), id(&g, "sexton"));
    g.queue.window = Some(Window::OwnDestroyed { card: sexton });
    g.board.player.monsters[1] = monster(maestro);
    g.board.player.graveyard = vec![sexton; 3];
    assert!(
        !g.worth_answering(),
        "your destroyed monster: nothing to aim at"
    );
    let toothbearer = g.board.enemy.monsters[0].as_ref().unwrap().card;
    g.queue.window = Some(Window::OpponentSpecialSummoned {
        card: toothbearer,
        zone: 0,
    });
    assert!(g.worth_answering());
    g.board.player.graveyard.clear();
    assert!(!g.worth_answering(), "Maestro's cost can't be paid");
}
