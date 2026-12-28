//! The bot's summon trades and deck picks.

use super::*;

/// What the bot does on a quiet board in the player's turn. The deck is only `deck`.
fn choice(g: &mut Game, deck: &[&str], hand: &[&str]) -> PlayerAction {
    g.board.player.deck = deck.iter().map(|s| id(g, s)).collect();
    g.board.player.hand = hand.iter().map(|s| id(g, s)).collect();
    bot::choose(g, &g.legal_actions())
}

fn is_cortege(a: &PlayerAction) -> bool {
    matches!(a, PlayerAction::CortegeSummon { .. })
}

#[test]
fn no_cortege_summon_that_only_loses_attack() {
    let mut g = quiet(31, true);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.player.vestiges = vec![id(&g, "lullaby_engine")];
    // Nothing for Lullaby Engine to search.
    let a = choice(&mut g, &["viol_shade"], &["reprise"]);
    assert!(
        g.legal_actions().iter().any(is_cortege),
        "the cortege summon is legal"
    );
    assert!(!is_cortege(&a), "{a:?}");
}

#[test]
fn links_into_a_search_for_spire() {
    let mut g = quiet(31, true);
    g.board.player.monsters[0] = monster(id(&g, "clangbone"));
    g.board.player.vestiges = vec![id(&g, "lullaby_engine")];
    // The hand card stays there: it pays Lullaby Engine's discard.
    g.board.player.normal_summoned = true;
    let a = choice(&mut g, &["unfinished_spire"], &["viol_shade"]);
    assert!(is_cortege(&a), "{a:?}");
}

#[test]
fn never_spends_a_copy_of_the_same_card() {
    let mut g = quiet(32, true);
    let maestro_of_dust = id(&g, "maestro_of_dust");
    g.board.player.monsters[0] = monster(maestro_of_dust);
    g.board.player.monsters[1] = monster(id(&g, "sexton"));
    g.board.player.vestiges = vec![maestro_of_dust];
    let a = choice(&mut g, &["viol_shade"], &[]);
    assert!(
        g.legal_actions().iter().any(is_cortege),
        "the cortege summon is legal"
    );
    assert!(!is_cortege(&a), "{a:?}");
}

#[test]
fn searches_spire_over_a_body() {
    let mut g = quiet(21, true);
    g.board.player.monsters[0] = monster(id(&g, "lyre_wraith"));
    g.board.player.vestiges = vec![id(&g, "lullaby_engine")];
    g.board.player.hand = vec![id(&g, "viol_shade")];
    let spire = id(&g, "unfinished_spire");
    g.board.player.deck = vec![spire, id(&g, "hollow_plate")];
    let cortege = g.legal_actions().into_iter().find(is_cortege).unwrap();
    g.apply(cortege).unwrap();
    while g.queue.prompt.is_some() {
        g.apply(bot::choose(&g, &g.legal_actions())).unwrap();
    }
    assert!(g.board.player.hand.contains(&spire));
}

/// The card Sexton's summon sends to the graveyard.
fn sent_by_sexton(enemy_set: bool) -> CardId {
    let mut g = quiet(33, true);
    if enemy_set {
        g.board.enemy.spell_traps[0] = set_card(id(&g, "tl_truce_clause"), true, 0);
    }
    let sexton = id(&g, "sexton");
    g.board.player.deck = vec![id(&g, "knight"), id(&g, "knell_golem")];
    g.board.player.hand = vec![sexton];
    g.apply(PlayerAction::NormalSummon {
        hand: 0,
        tributes: vec![],
        defense: false,
    })
    .unwrap();
    while g.queue.prompt.is_some() {
        g.apply(bot::choose(&g, &g.legal_actions())).unwrap();
    }
    *g.board.player.graveyard.last().expect("a card sent")
}

#[test]
fn sends_removal_when_it_has_a_target() {
    let g = quiet(33, true);
    assert_eq!(sent_by_sexton(true), id(&g, "knell_golem"));
    assert_eq!(sent_by_sexton(false), id(&g, "knight"));
}

#[test]
fn summons_the_searcher_when_it_finds_spire() {
    let mut g = quiet(34, true);
    let a = choice(
        &mut g,
        &["unfinished_spire", "viol_shade", "viol_shade"],
        &["brass_lament", "viol_shade"],
    );
    assert_eq!(
        a,
        PlayerAction::NormalSummon {
            hand: 0,
            tributes: vec![],
            defense: false,
        }
    );
    let mut g = quiet(34, true);
    let a = choice(
        &mut g,
        &["cold_embers", "cold_embers", "cold_embers"],
        &["brass_lament", "viol_shade"],
    );
    assert_eq!(
        a,
        PlayerAction::NormalSummon {
            hand: 1,
            tributes: vec![],
            defense: false,
        }
    );
}

fn plays_reprise(g: &mut Game, deck: usize, banished: &[&str]) -> bool {
    g.board.player.banished = banished.iter().map(|s| id(g, s)).collect();
    g.board.player.deck = vec![id(g, "sexton"); deck];
    g.board.player.hand = vec![id(g, "reprise")];
    matches!(
        bot::choose(g, &g.legal_actions()),
        PlayerAction::ActivateSpell { .. }
    )
}

#[test]
fn reprise_stays_in_hand_with_nothing_to_take() {
    let mut g = quiet(31, true);
    assert!(!plays_reprise(&mut g, 20, &[]));
    assert!(!plays_reprise(&mut g, 1, &[]));
}

#[test]
fn reprise_with_one_card_only_near_fatigue() {
    let mut g = quiet(31, true);
    assert!(!plays_reprise(&mut g, 20, &["sexton"]));
    assert!(plays_reprise(&mut g, 2, &["sexton"]));
}

#[test]
fn reprise_with_two_cards_is_played() {
    let mut g = quiet(31, true);
    assert!(plays_reprise(&mut g, 20, &["sexton", "sexton"]));
}

/// Our Sexton (600 ATK) in zone 0, New Moon in hand, against an enemy monster with these stats.
fn with_new_moon(atk: i32, def: i32) -> Game {
    let mut g = quiet(34, true);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.player.normal_summoned = true;
    let foe = with_atk(&mut g, "rb_toothbearer", atk);
    g.reg.edit(foe).def = def;
    g.board.enemy.monsters[0] = monster(foe);
    g
}

fn flips(a: &PlayerAction, target: Target) -> bool {
    matches!(a, PlayerAction::ActivateSpell { target: Some(t), .. } if *t == target)
}

#[test]
fn new_moon_turns_a_threat_it_can_then_beat() {
    let mut g = with_new_moon(2000, 100);
    let a = choice(&mut g, &["knight"], &["new_moon"]);
    assert!(flips(&a, Target::EnemyMonster(0)), "{a:?}");
}

#[test]
fn new_moon_waits_when_it_changes_nothing() {
    for (atk, def) in [(100, 100), (2000, 2000)] {
        let mut g = with_new_moon(atk, def);
        let a = choice(&mut g, &["knight"], &["new_moon"]);
        assert!(!matches!(a, PlayerAction::ActivateSpell { .. }), "{a:?}");
    }
}

#[test]
fn new_moon_frees_its_own_negated_monster() {
    let mut g = with_new_moon(100, 100);
    g.board.player.monsters[0].as_mut().unwrap().negated = true;
    let a = choice(&mut g, &["knight"], &["new_moon"]);
    assert!(flips(&a, Target::OwnMonster(0)), "{a:?}");
}
