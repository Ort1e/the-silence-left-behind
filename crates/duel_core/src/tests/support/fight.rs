//! Fights set up for tests: the starter fight, an empty board, cards by id, prompts and windows answered.

use crate::game::{FieldMonster, FieldSpellTrap};
use crate::test_support::test_content;
use crate::*;

pub(in crate::tests) fn starter(seed: u64, player_first: bool) -> Game {
    fight(
        test_content(),
        "dirgewrought",
        "ringborn",
        seed,
        Some(player_first),
    )
    .unwrap()
}

pub(in crate::tests) fn monster(card: CardId) -> Option<FieldMonster> {
    Some(FieldMonster::new(card, true))
}

pub(in crate::tests) fn set_card(
    card: CardId,
    face_down: bool,
    counters: u32,
) -> Option<FieldSpellTrap> {
    Some(FieldSpellTrap {
        card,
        face_down,
        set_half_turn: 0,
        equipped_to: None,
        counters,
        waiting: false,
    })
}

/// A fight with empty enemy pools and an empty board: tests place exactly the cards they need.
pub(in crate::tests) fn quiet(seed: u64, player_first: bool) -> Game {
    let mut g = starter(seed, player_first);
    g.enemy_ai.def_mut().pools = Default::default();
    let z = g.rules.zones;
    for s in [&mut g.board.player, &mut g.board.enemy] {
        s.monsters = vec![None; z];
        s.spell_traps = vec![None; z];
        s.field_spell = None;
    }
    g.board.player.hand.clear();
    g.board.player.graveyard.clear();
    g
}

pub(in crate::tests) fn id(g: &Game, s: &str) -> CardId {
    g.reg.id(s)
}

/// Gives a card this ATK in this fight only. Tests of battle numbers need a body, not a card's
/// stats: since the role rewrite (2026-11-26, docs/BALANCE.md#roles) no level-4 Dirgewrought
/// monster has 1900 ATK, so a test that was written for Sexton's old 1900 asks for it here.
pub(in crate::tests) fn with_atk(g: &mut Game, s: &str, atk: i32) -> CardId {
    let c = id(g, s);
    g.reg.edit(c).atk = atk;
    c
}

/// Downbeat as it was with a cost: banish 1 Dirgewrought monster from your graveyard to negate the attack (the cost
/// rules are tested on it, since no set trap has a cost now).
pub(in crate::tests) fn costly_downbeat(g: &mut Game) -> CardId {
    let d = id(g, "downbeat");
    g.reg.edit(d).effects[0].cost = Some(crate::card::Cost::Banish {
        count: 1,
        filter: crate::card::Filter {
            archetype: Some("dirgewrought".into()),
            monster: true,
            ..Default::default()
        },
    });
    d
}

pub(in crate::tests) fn pool(ids: &[&str]) -> content::Pool {
    content::Pool {
        monsters: ids.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    }
}

pub(in crate::tests) fn run_out_windows(g: &mut Game) {
    while g.queue.window.is_some() {
        g.apply(PlayerAction::Pass).unwrap();
    }
}

/// Answers the open prompts: takes `pick` when it is offered (else the first card), and uses
/// every trigger with its first target.
pub(in crate::tests) fn answer_prompts(g: &mut Game, pick: Option<CardId>) {
    while g.queue.prompt.is_some() {
        let acts = g.legal_actions();
        let a = acts
            .iter()
            .find(|a| matches!(a, PlayerAction::Pick { card } if Some(*card) == pick))
            .or_else(|| {
                acts.iter()
                    .find(|a| matches!(a, PlayerAction::ActivateTrigger { .. }))
            })
            .or(acts.first())
            .cloned()
            .expect("a prompt has answers");
        g.apply(a).unwrap();
    }
}
