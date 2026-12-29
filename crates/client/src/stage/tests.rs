use super::*;
use crate::layout::{Card, Stage};
use crate::state::Fight;
use crate::tests::{start, test_content};

/// Fights shown event by event: after the last one the board is the game (`settle` panics), ids
/// are unique, and no card the player may not know is ever on the enemy's side.
#[test]
fn the_shown_board_ends_as_the_game() {
    let c = test_content();
    let mut strikes = 0;
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..6 {
            let start = start(c, &enemy, seed, seed % 2 == 1);
            let mut session = Fight::new(c.clone(), start, true).session;
            session.replay();
            let events = session.bout.take_events();
            let g = session.bout.game().expect("a fight");
            let mut stage = Stage::opening(g, &events);
            let mut events = events;
            for _ in 0..5000 {
                let g = session.bout.game().expect("a fight");
                for e in &events {
                    let fx = stage.apply(g, e);
                    strikes += fx
                        .iter()
                        .filter(|f| matches!(f, Effect::Strike { .. }))
                        .count();
                    check_ids(&stage);
                }
                stage.settle(g);
                let asked = g.window().is_some() || g.prompt().is_some() || g.outcome().is_some();
                assert!(
                    stage.chain.is_empty() || asked,
                    "{enemy} {seed}: a number left"
                );
                if g.outcome().is_some() {
                    break;
                }
                if g.busy() {
                    session.next();
                } else {
                    let i = duel_core::bot::pick(g);
                    session.apply(i);
                }
                events = session.bout.take_events();
            }
            assert!(stage.outcome.is_some(), "{enemy} {seed}");
        }
    }
    assert!(strikes > 50, "{strikes}");
}

fn check_ids(s: &Stage) {
    let mut ids = Vec::new();
    for side in [&s.player, &s.enemy] {
        let zones = side.monsters.iter().chain(&side.spell_traps);
        let zones = zones.chain([&side.field_spell]).flatten();
        ids.extend(
            side.hand
                .iter()
                .chain(&side.played)
                .chain(zones)
                .map(|c| c.id),
        );
    }
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n, "a card is there twice");
    for c in s.enemy.spell_traps.iter().flatten() {
        assert!(
            !c.view.face_down || c.view.card.is_none(),
            "a set card is known"
        );
    }
}

/// Two copies of a monster: the label of a negated attack goes on the one that attacked.
#[test]
fn a_negation_is_shown_on_the_copy_that_attacked() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let session = Fight::new(c.clone(), start(c, &enemy, 3, false), true).session;
    let g = session.bout.game().expect("a fight");
    let card = g.player().deck[0];
    let mut stage = Stage::opening(g, &[]);
    for (zone, id) in [(0, 101), (1, 102)] {
        stage.player.monsters[zone] = Some(Card {
            id,
            view: presenter::view::CardView::of(g, card),
            born: Default::default(),
        });
    }
    let attack = EventView::Attack {
        who: Who::Player,
        zone: 1,
        target: None,
        attacker: card,
        defender: None,
    };
    let negated = EventView::Negated { card, by: None };
    let _ = stage.apply(g, &attack);
    let fx = stage.apply(g, &negated);
    assert!(
        matches!(fx.as_slice(), [Effect::Negated { id: Some(102), .. }]),
        "{fx:?}"
    );
}

/// An event naming a zone the board does not have is skipped, not a panic.
#[test]
fn a_move_to_a_missing_zone_is_skipped() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let session = Fight::new(c.clone(), start(c, &enemy, 3, false), true).session;
    let g = session.bout.game().expect("a fight");
    let card = g.player().deck[0];
    let mut stage = Stage::opening(g, &[]);
    let before = stage.player.monsters.clone();
    for spot in [Spot::Monster(99), Spot::SpellTrap(99)] {
        let moved = EventView::Moved {
            card: Some(card),
            from: Place {
                who: Who::Player,
                spot: Spot::Hand(0),
            },
            to: Place {
                who: Who::Player,
                spot,
            },
            face_down: false,
        };
        let _ = stage.apply(g, &moved);
    }
    assert_eq!(stage.player.monsters, before);
}

/// Turned face-down, a monster keeps its card and loses its negation and its changed numbers; it is still readable.
#[test]
fn a_monster_turned_face_down_is_shown_as_new() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let session = Fight::new(c.clone(), start(c, &enemy, 3, false), true).session;
    let g = session.bout.game().expect("a fight");
    let card = c.cards.id("sexton");
    let mut stage = Stage::opening(g, &[]);
    stage.enemy.monsters[0] = Some(Card {
        id: 101,
        view: presenter::view::CardView::of(g, card),
        born: Default::default(),
    });
    let who = Who::Enemy;
    let _ = stage.apply(
        g,
        &EventView::StatsChanged {
            who,
            zone: 0,
            atk: 50,
            def: 60,
            cannot_attack: true,
            negated: true,
        },
    );
    let shown = |s: &Stage| s.enemy.monsters[0].as_ref().unwrap().view.clone();
    assert!(shown(&stage).negated);
    let fx = stage.apply(g, &EventView::TurnedDown { who, zone: 0, card });
    assert!(matches!(fx.as_slice(), [Effect::Pulse { id: 101 }]));
    let v = shown(&stage);
    assert_eq!((v.card, v.atk), (Some(card), Some(c.cards.get(card).atk)));
    assert!(v.face_down && !v.attack_position && !v.negated && !v.cannot_attack);
}

/// The copy of a card that acts from its zone doesn't fly: it appears on the played spot.
#[test]
fn the_copy_of_a_card_at_work_appears_in_place() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let session = Fight::new(c.clone(), start(c, &enemy, 3, false), true).session;
    let g = session.bout.game().expect("a fight");
    let card = g.player().deck[0];
    let mut stage = Stage::opening(g, &[]);
    let view = presenter::view::CardView::of(g, card);
    let born = Default::default();
    stage.player.monsters[0] = Some(Card {
        id: 101,
        view,
        born,
    });
    let place = presenter::Place {
        who: Who::Player,
        spot: presenter::Spot::Monster(0),
    };
    let activated = EventView::Activated {
        who: Who::Player,
        card: Some(card),
        place: Some(place),
    };
    let _ = stage.apply(g, &activated);
    let copy = stage.player.played.first().expect("a copy");
    assert_eq!(copy.born, crate::layout::preview_card());
}
