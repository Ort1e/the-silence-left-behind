mod question;
mod tribute;

use super::*;
use crate::state::Step;
use crate::target::Pile;
use crate::target::{Key, Row};
use duel_core::{PlayerAction, Who};
use presenter::Item;
use presenter::Verb;
use presenter::Zone;
use presenter::intent::Button;
use presenter::nav::{Overlay, Sheet};
use presenter::view::CardKind;

use crate::tests::{start, start_as, test_content};

/// Every place on screen where `item` can be touched.
pub fn targets(f: &Fight, item: Item) -> Vec<Target> {
    let g = f.game().expect("a fight");
    match item {
        Item::Hand(c) => (0..g.player().hand.len())
            .filter(|&i| g.player().hand[i] == c)
            .map(Target::Hand)
            .collect(),
        Item::Monster(w, z) => vec![Target::Field(w, Zone::Monster(z))],
        Item::SpellTrap(w, z) => vec![Target::Field(w, Zone::SpellTrap(z))],
        Item::Field(w) => vec![Target::Field(w, Zone::Field)],
        Item::Power => vec![Target::Power],
        Item::Button(Button::EndTurn) => vec![Target::EndTurn],
        Item::Button(b) => vec![Target::Answer(b)],
        _ => vec![Target::Card(item)],
    }
}

/// Plays 12 fights per enemy; `check` sees every decision before the bot's choice is clicked.
/// 12 seeds: with fewer, no fight leaves the enemy's field empty (a direct attack) or draws two copies.
pub fn each_decision(check: impl FnMut(&mut Fight)) {
    each_decision_of(0, check);
}

/// The same with the class at `class` in the data.
pub fn each_decision_of(class: usize, mut check: impl FnMut(&mut Fight)) {
    let c = test_content();
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..12 {
            let mut f =
                Fight::new(c.clone(), start_as(c, class, &enemy, seed, true), true).instant();
            let mut steps = 0;
            while !f.over() {
                steps += 1;
                assert!(steps < 5000, "{enemy} {seed}: never ends");
                if f.session.bout.busy() {
                    f.click(Target::Next);
                    continue;
                }
                check(&mut f);
                if f.over() || f.session.bout.busy() {
                    continue;
                }
                let g = f.game().expect("a fight");
                let i = duel_core::bot::pick(g);
                f.play(Step::Act(i));
                assert!(f.session.error.is_none(), "{:?}", f.session.error);
            }
        }
    }
}

pub fn state(f: &Fight) -> (usize, usize, i32, usize) {
    let g = f.game().expect("a fight");
    let enemy = g.enemy().life_points;
    (
        g.log().len(),
        g.player().hand.len(),
        enemy,
        g.legal_actions().len(),
    )
}

pub fn sources(f: &Fight) -> Vec<Target> {
    let items = f.picking.selection().map_or(vec![], Selection::sources);
    items.into_iter().flat_map(|i| targets(f, i)).collect()
}

/// A drag let go over nothing, or cancelled on the way, plays nothing. The click that comes with
/// the release doesn't either.
#[test]
fn a_drag_to_nowhere_changes_nothing() {
    let mut drags = 0;
    each_decision(|f| {
        let before = state(f);
        for t in sources(f) {
            f.drag_start(t);
            f.drag_move(DRAG_START + 1.0);
            assert!(
                f.picking.dragging() == Some(t) && f.picking.held() == Some(t),
                "{t:?}"
            );
            f.click(t);
            f.drag_end();
            assert!(f.picking.held().is_none() && f.picking.drag().is_none() && state(f) == before);

            f.drag_start(t);
            f.drag_move(50.0);
            f.cancel();
            f.drag_move(80.0);
            assert!(
                f.picking.dragging().is_none() && f.picking.held().is_none(),
                "{t:?} picked again"
            );
            f.drag_end();
            assert!(state(f) == before);
            drags += 1;
        }
    });
    assert!(drags > 500, "{drags}");
}

/// A click beside everything closes the open pile, but not while a card is held.
#[test]
fn a_click_beside_closes_the_drawer() {
    each_decision(|f| {
        f.session.nav.open(Overlay::Drawer(Pile::Graveyard));
        f.close_drawer();
        assert!(f.picking.held().is_some() || !f.session.nav.has(Sheet::Drawer));
    });
}

/// Waiting for a target or a material: a second click or Esc lets go of the card, in this
/// order: the card, then the drawer.
#[test]
fn held_cards_are_let_go() {
    let mut held = 0;
    each_decision(|f| {
        let before = state(f);
        for t in sources(f) {
            let mut s = f.picking.selection().cloned().expect("a fight");
            let _ = s.pick(t.item(f.session.bout.table()).expect("an item"));
            // A button, or the answer to a question: played at once.
            let answer = s
                .verbs()
                .iter()
                .all(|v| !matches!(v, Verb::Summon | Verb::Activate | Verb::Set | Verb::Attack));
            let asked = f.game().is_some_and(|g| g.prompt().is_some());
            if s.complete().is_some() && (answer || asked) {
                continue;
            }
            f.click(t);
            assert_eq!(f.picking.held(), Some(t));
            f.click(t);
            assert_eq!(f.picking.held(), None);
            f.click(t);
            f.session.nav.open(Overlay::Drawer(Pile::Graveyard));
            f.cancel();
            assert!(f.picking.held().is_none() && f.session.nav.has(Sheet::Drawer));
            f.cancel();
            assert!(!f.session.nav.has(Sheet::Drawer) && state(f) == before);
            held += 1;
        }
    });
    assert!(held > 50, "{held}");
}

/// A hand that shakes while clicking still clicks.
#[test]
fn a_tiny_drag_is_a_click() {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 1, true);
    let mut f = Fight::new(c.clone(), start, true).instant();
    while f.session.bout.busy() {
        f.click(Target::Next);
    }
    let before = state(&f);
    f.drag_start(Target::EndTurn);
    f.drag_move(DRAG_START - 1.0);
    f.click(Target::EndTurn);
    assert_ne!(state(&f), before);
    f.drag_end();
    assert!(f.picking.drag().is_none());
}

/// A deck pick shows all its options, and only there: a copy in the hand is not one.
#[test]
fn deck_picks_are_in_the_picker() {
    let (mut picks, mut copies) = (0, 0);
    each_decision(|f| {
        let g = f.game().expect("a fight");
        let Some(duel_core::Prompt::Pick { options, .. }) = &g.prompt() else {
            return;
        };
        let options: Vec<Item> = options.iter().copied().map(Item::Card).collect();
        let shown: Vec<Item> = f.picker().iter().map(|s| s.item).collect();
        assert!(options.iter().all(|o| shown.contains(o)) && shown.len() == options.len());
        assert!(f.shelf().is_empty());
        for (i, &c) in g.player().hand.iter().enumerate() {
            assert!(!f.glows(Target::Hand(i)));
            copies += usize::from(options.contains(&Item::Card(c)));
        }
        let before = state(f);
        for i in 0..before.1 {
            f.click(Target::Hand(i));
        }
        assert!(state(f) == before, "a hand card answers nothing");
        picks += 1;
    });
    assert!(picks > 10 && copies > 0, "{picks} {copies}");
}

/// Only the clicked copy is held.
#[test]
fn copies_are_held_one_at_a_time() {
    let mut seen = 0;
    each_decision(|f| {
        let hand = f.game().expect("a fight").player().hand.clone();
        for i in 0..hand.len() {
            let Some(j) = (i + 1..hand.len()).find(|&j| hand[j] == hand[i]) else {
                continue;
            };
            f.drag_start(Target::Hand(j));
            f.drag_move(20.0);
            if f.picking.held().is_some() {
                assert!(f.selected(Target::Hand(j)) && !f.selected(Target::Hand(i)));
                seen += 1;
            }
            f.drag_end();
        }
    });
    assert!(
        seen > 0,
        "no pair of hand cards was dragged over each other"
    );
}

/// An attack on the enemy's life bar is a direct attack, never one on a monster.
#[test]
fn attacks_go_where_they_are_dropped() {
    let (mut direct, mut refused, mut aimed) = (0, 0, 0);
    // The second class: the first one's starters are too weak to clear the enemy's field.
    each_decision_of(1, |f| {
        for z in 0..f.game().expect("a fight").player().monsters.len() {
            let source = Target::Field(Who::Player, Zone::Monster(z));
            let acts = f.game().expect("a fight").legal_actions();
            let attacks: Vec<_> = acts
                .iter()
                .filter_map(|a| match a {
                    PlayerAction::Attack { attacker, target } if *attacker == z => Some(*target),
                    _ => None,
                })
                .collect();
            if attacks.is_empty() || f.over() || f.session.bout.busy() {
                continue;
            }
            let before = state(f);
            f.drag_start(source);
            f.drag_move(50.0);
            let log = f.game().expect("a fight").log().len();
            if let Some(Some(t)) = attacks.first() {
                f.drop_on(Target::Life(Who::Enemy));
                if !attacks.contains(&None) {
                    f.drag_end();
                    assert!(state(f) == before);
                    refused += 1;
                    f.drag_start(source);
                    f.drag_move(50.0);
                    f.drop_on(Target::Field(Who::Enemy, Zone::Monster(*t)));
                    aimed += 1;
                }
            } else {
                f.drop_on(Target::Life(Who::Enemy));
                direct += 1;
            }
            f.drag_end();
            assert!(
                f.game().expect("a fight").log().len() > log,
                "the attack is played"
            );
            break;
        }
        while f.session.bout.busy() {
            f.click(Target::Next);
        }
    });
    assert!(
        direct > 0 && refused > 0 && aimed > 0,
        "{direct} {refused} {aimed}"
    );
}

/// A short click on a card plays nothing before its button, even if it can do only one thing; a
/// drag plays at once.
#[test]
fn a_click_asks_before_playing() {
    let (mut clicked, mut dropped, mut entered) = (0, 0, 0);
    each_decision(|f| {
        let before = state(f);
        for t in sources(f) {
            let mut s = f.picking.selection().cloned().expect("a fight");
            let _ = s.pick(t.item(f.session.bout.table()).expect("an item"));
            let verbs = s.verbs();
            // A hand monster offers both summons (attack, then defense, 2026-11-28): one button each, and the
            // action is only complete once one is chosen.
            let both = verbs == [Verb::Summon, Verb::SummonDefense] && {
                // Without tributes to pick: the summon is played as soon as it is chosen.
                let mut attack = s.clone();
                attack.choose(Verb::Summon) && attack.complete().is_some()
            };
            if (s.complete().is_none() && !both) || f.game().is_some_and(|g| g.prompt().is_some()) {
                continue;
            }
            let verb = match verbs.as_slice() {
                [v @ (Verb::Summon | Verb::Activate | Verb::Set | Verb::Attack)]
                | [v @ Verb::Summon, Verb::SummonDefense] => v,
                _ => continue,
            };
            f.click(t);
            assert!(state(f) == before && f.picking.asking(), "{t:?} is played");
            assert_eq!(f.verb_buttons().len(), verbs.len(), "{t:?}");
            f.cancel();
            assert!(
                !f.picking.asking() && f.picking.held().is_none() && f.verb_buttons().is_empty()
            );
            if *verb == Verb::Summon && matches!(t, Target::Hand(_)) && dropped == 0 {
                f.drag_start(t);
                f.drag_move(50.0);
                assert!(f.verb_buttons().is_empty());
                f.drop_on(Target::Row(Who::Player, Row::Monsters));
                f.drag_end();
                dropped += 1;
            } else if clicked % 3 == 2 && !both {
                f.click(t);
                f.key(Key::Enter);
                entered += 1;
            } else if clicked % 3 == 1 || both {
                f.click(t);
                f.click(Target::Verb(*verb));
            } else {
                clicked += 1;
                continue;
            }
            clicked += 1;
            assert!(state(f) != before, "{t:?} isn't played");
            return;
        }
    });
    assert!(
        clicked > 50 && dropped > 0 && entered > 10,
        "{clicked} {dropped} {entered}"
    );
}

/// The whole deck, monsters then spells then traps by name: nothing of its order. Read only.
#[test]
fn the_deck_drawer_hides_the_order() {
    let mut seen = 0;
    each_decision(|f| {
        let g = f.game().expect("a fight");
        let shown = f.drawer_cards(Pile::Deck);
        let total: usize = shown.iter().map(|(_, n)| n).sum();
        assert_eq!(total, g.player().deck.len());
        let rank = |c| {
            [CardKind::Monster, CardKind::Spell, CardKind::Trap]
                .iter()
                .position(|k| *k == CardKind::of(g.card(c)))
        };
        let keys: Vec<_> = shown
            .iter()
            .map(|(c, _)| {
                (
                    rank(*c).expect("a main deck card"),
                    g.name(*c).to_lowercase(),
                )
            })
            .collect();
        assert!(keys.is_sorted(), "{keys:?}");
        for (i, (c, _)) in shown.iter().enumerate() {
            assert!(shown[i + 1..].iter().all(|(d, _)| d != c), "one per card");
        }
        let before = state(f);
        if let Some((c, _)) = shown.first() {
            let t = Fight::drawer_target(Pile::Deck, *c);
            let held = f.picking.held();
            f.click(t);
            assert!(!f.glows(t) && f.picking.held() == held && state(f) == before);
            assert_eq!(f.card_at(t), Some(*c));
            seen += 1;
        }
    });
    assert!(seen > 100, "{seen}");
}
