//! Ringborn cards and enemy behaviour.

use super::*;

/// The enemy's Toothbearer attacks, then tags out: Overgrown Ring gains a counter only below its cap.
fn ring_counters_after_tag_out(start: u32) -> u32 {
    let mut g = starter(8, true);
    let ring = g.reg.id("rb_overgrown_ring");
    let toothbearer = g.reg.id("rb_toothbearer");
    g.board.enemy.monsters[0] = monster(toothbearer);
    g.board.enemy.field_spell = set_card(ring, false, start);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert!(g.log().iter().any(|l| l.contains("tags out")));
    g.board.enemy.field_spell.as_ref().unwrap().counters
}

#[test]
fn ring_counters_stop_at_cap() {
    let c = test_content();
    let Action::CounterBoost { max_counters, .. } =
        &c.cards.get(c.cards.id("rb_overgrown_ring")).effects[0].action
    else {
        panic!("Overgrown Ring should have CounterBoost");
    };
    let cap = u32::from(max_counters.expect("Overgrown Ring has a cap"));
    assert!((1..=cap).contains(&ring_counters_after_tag_out(0)));
    assert_eq!(ring_counters_after_tag_out(cap - 1), cap);
    assert_eq!(ring_counters_after_tag_out(cap), cap);
}

#[test]
fn evade_and_tag_out_once_per_fight() {
    let mut g = starter(9, false);
    let tactics = g.reg.id("rb_yield");
    let sexton = g.reg.id("sexton");
    let toothbearer = g.reg.id("rb_toothbearer");
    g.board.player.monsters[0] = monster(sexton);
    g.board.player.monsters[1] = monster(sexton);
    g.board.enemy.monsters = vec![None; g.rules.zones];
    g.board.enemy.monsters[0] = monster(toothbearer);
    g.board.enemy.spell_traps = vec![None; g.rules.zones];
    g.board.enemy.spell_traps[0] = set_card(tactics, true, 0);
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    let used = |g: &Game| {
        g.log()
            .iter()
            .filter(|l| l.contains("activates Ringborn Yield"))
            .count()
    };
    assert_eq!(used(&g), 1);

    // Set again by hand: it doesn't react a second time.
    g.board.enemy.spell_traps[0] = set_card(tactics, true, 0);
    let target = (0..g.rules.zones).find(|&z| g.board.enemy.monsters[z].is_some());
    g.apply(PlayerAction::Attack {
        attacker: 1,
        target,
    })
    .unwrap();
    assert_eq!(used(&g), 1);

    // And the enemy no longer sets it from its pool.
    g.board.enemy.spell_traps = vec![None; g.rules.zones];
    g.apply(PlayerAction::EndTurn).unwrap();
    assert!(
        !g.board
            .enemy
            .spell_traps
            .iter()
            .flatten()
            .any(|st| st.card == tactics)
    );
}

#[test]
fn sandspur_pierces_defense() {
    let mut g = quiet(3, true);
    let (toothbearer, sandspur, sexton) = (
        id(&g, "rb_toothbearer"),
        id(&g, "rb_sandspur"),
        id(&g, "sexton"),
    );
    g.board.enemy.monsters[0] = monster(toothbearer);
    g.board.enemy.spell_traps[0] = Some(FieldSpellTrap {
        equipped_to: Some(0),
        ..set_card(sandspur, false, 0).unwrap()
    });
    g.board.player.monsters[0] = Some(FieldMonster::new(sexton, false));
    g.apply(PlayerAction::EndTurn).unwrap();
    assert_eq!(g.board.player.life_points, 8000 - 1100);
    assert!(g.board.player.monsters[0].is_none());
}

#[test]
fn twinblade_attacks_twice() {
    let mut g = quiet(4, true);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_twinblade"));
    g.apply(PlayerAction::EndTurn).unwrap();
    assert_eq!(g.board.player.life_points, 8000 - 2 * 1600);
}

#[test]
fn lash_burns_when_a_beast_is_destroyed() {
    let mut g = quiet(5, false);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.board.enemy.spell_traps[0] = set_card(id(&g, "rb_sandlash"), true, 0);
    g.board.player.monsters[0] = monster(id(&g, "scepter_of_silence"));
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    // Scepter of Silence burns 500 on its own; Sandlash burns the player 500.
    assert_eq!(g.board.player.life_points, 8000 - 500);
    assert!(g.board.enemy.graveyard.contains(&id(&g, "rb_sandlash")));
}

#[test]
fn taming_stops_a_special_summoned_attacker() {
    let mut g = quiet(6, false);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "rb_oathbind"), true, 0);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    let cortege = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::CortegeSummon { .. }))
        .expect("Lullaby Engine from Sexton");
    g.apply(cortege).unwrap();
    let z = (0..g.rules.zones)
        .find(|&z| g.board.player.monsters[z].is_some())
        .unwrap();
    assert!(g.board.player.monsters[z].as_ref().unwrap().cannot_attack);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, PlayerAction::Attack { .. }))
    );
}

/// Tollhammer tags in after its partner battled: its effect waits in a window and Swell
/// negates it; without Swell it destroys your strongest monster.
#[test]
fn tollhammer_tag_in_destroys_unless_negated() {
    for answer in [true, false] {
        let mut g = quiet(7, true);
        let (wand, hop) = (id(&g, "scepter_of_silence"), id(&g, "rb_sandwarden"));
        // A full enemy field: nothing is summoned, Tollhound is the only one that attacks.
        g.enemy_ai.def_mut().pools[0] = pool(&["rb_tollhound", "rb_tollhammer", "rb_sandwarden"]);
        g.board.enemy.monsters[0] = monster(id(&g, "rb_tollhound"));
        g.board.enemy.monsters[1] = Some(FieldMonster::new(hop, false));
        g.board.enemy.monsters[2] = Some(FieldMonster::new(hop, false));
        g.board.player.monsters[0] = monster(id(&g, "brass_lament"));
        g.board.player.monsters[1] = monster(wand);
        g.board.player.spell_traps[0] = set_card(id(&g, "swell"), true, 0);
        g.apply(PlayerAction::EndTurn).unwrap();
        while g.queue.window.is_some() {
            let act = g
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, PlayerAction::ActivateTrap { zone: 0, .. }));
            if let Some(act) = act.filter(|_| answer) {
                g.apply(act).unwrap();
            } else {
                g.apply(PlayerAction::Pass).unwrap();
            }
        }
        assert!(
            g.log().iter().any(|l| l.contains("Tollhammer tags in")),
            "{:?}",
            g.log()
        );
        assert_eq!(
            g.board.player.monsters[1].is_some(),
            answer,
            "{:?}",
            g.log()
        );
    }
}

#[test]
fn netcaster_banishes_from_your_graveyard() {
    let mut g = quiet(8, true);
    let hop = id(&g, "rb_sandwarden");
    g.enemy_ai.def_mut().pools[0] = pool(&["rb_toothbearer", "rb_netcaster", "rb_sandwarden"]);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.board.enemy.monsters[1] = Some(FieldMonster::new(hop, false));
    g.board.enemy.monsters[2] = Some(FieldMonster::new(hop, false));
    let sexton = id(&g, "sexton");
    g.board.player.graveyard.push(sexton);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.player.banished.contains(&sexton), "{:?}", g.log());
}

#[test]
fn sovereign_negates_the_first_spell_each_turn() {
    let mut g = quiet(9, true);
    let ret = id(&g, "reprise");
    g.board.enemy.monsters[0] = monster(id(&g, "rb_sovereign_of_the_ring"));
    g.board.player.hand = vec![ret, ret];
    let spell = PlayerAction::ActivateSpell {
        hand: 0,
        target: None,
    };
    g.apply(spell.clone()).unwrap();
    g.apply(spell).unwrap();
    let negated = g.log().iter().filter(|l| l.contains("negates")).count();
    let shuffled = g
        .log()
        .iter()
        .filter(|l| l.contains("into the deck"))
        .count();
    assert_eq!((negated, shuffled), (1, 1));
}

/// Sexton at `atk` attacks Toothbearer (1100 ATK / 400 DEF, attack position or not) under a set Yield.
/// Returns the game, the player's and the enemy's life lost, and whether Sexton survived.
fn yield_battle(atk: i32, in_attack: bool) -> (Game, i32, i32, bool) {
    let mut g = quiet(9, false);
    let sexton = with_atk(&mut g, "sexton", atk);
    g.board.player.monsters[0] = monster(sexton);
    let mut tb = FieldMonster::new(id(&g, "rb_toothbearer"), true);
    tb.attack_position = in_attack;
    g.board.enemy.monsters[0] = Some(tb);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "rb_yield"), true, 0);
    let (lp, elp) = (g.board.player.life_points, g.board.enemy.life_points);
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert!(
        g.log().iter().any(|l| l.contains("tags out")),
        "{:?}",
        g.log()
    );
    let alive = g.board.player.monsters[0].is_some();
    let lost = (
        lp - g.board.player.life_points,
        elp - g.board.enemy.life_points,
    );
    (g, lost.0, lost.1, alive)
}

#[test]
fn yield_shields_its_side_only_when_the_attacker_loses() {
    let (_, lost, enemy_lost, alive) = yield_battle(900, true);
    assert_eq!((lost, enemy_lost, alive), (200, 0, false));
}

#[test]
fn yield_at_equal_atk_the_attacker_alone_is_destroyed() {
    let (_, lost, enemy_lost, alive) = yield_battle(1100, true);
    assert_eq!((lost, enemy_lost, alive), (0, 0, false));
}

#[test]
fn yield_at_atk_equal_to_def_nothing_is_destroyed() {
    let (_, lost, enemy_lost, alive) = yield_battle(400, false);
    assert_eq!((lost, enemy_lost, alive), (0, 0, true));
}
