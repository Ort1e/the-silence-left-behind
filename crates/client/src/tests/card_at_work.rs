//! A card at work is read in the left panel, as a pointed one.

use super::animation::{choice, timed, wait};
use super::{fight, test_content};
use crate::fight::hud::{PanelCard, Preview, at_work};
use crate::fight::prompt::Panel;
use crate::input::Hover;
use crate::state::{Step, Tone};
use crate::target::Target;
use bevy::prelude::*;
use duel_core::{CardId, Kind, PlayerAction, Who};
use presenter::Speed;

/// The card drawn at the top of the preview panel.
fn panel_card(app: &mut App) -> Option<CardId> {
    let w = app.world_mut();
    let mut q = w.query::<&PanelCard>();
    q.iter(w).next().and_then(|c| c.0)
}

#[test]
fn a_card_at_work_is_read_in_the_left_panel() {
    let c = test_content();
    for seed in 0..200 {
        let mut app = timed(c, &c.enemies[0].id, seed, Speed::Normal);
        wait(&mut app);
        app.update();
        let spell = {
            let f = fight(&mut app);
            let g = f.game().expect("a fight");
            let hand = &f.playback.stage().player.hand;
            g.legal_actions().iter().position(|a| {
                matches!(a, PlayerAction::ActivateSpell { hand: i, .. }
                    if hand[*i].view.card.is_some_and(|c| g.card(c).kind == Kind::Spell))
            })
        };
        let Some(i) = spell else { continue };
        fight(&mut app).play(Step::Act(i));
        for _ in 0..200 {
            app.update();
            let f = fight(&mut app);
            let Some(t) = at_work(&f) else { continue };
            let card = f.card_at(t);
            app.update();
            assert_eq!(panel_card(&mut app), card);
            return;
        }
        panic!("the spell is never at work");
    }
    panic!("no seed offers a spell");
}

/// Plays until an enemy card is at work with the pointer resting on a card of the hand.
fn work_under_a_resting_pointer(app: &mut App, trap: bool) -> Option<CardId> {
    for _ in 0..100 {
        wait(app);
        app.update();
        if fight(app).over() {
            return None;
        }
        let (_, i) = choice(app);
        app.world_mut().resource_mut::<Hover>().0 = Some(Target::Hand(0));
        app.update();
        fight(app).play(Step::Act(i));
        for _ in 0..600 {
            app.update();
            let f = fight(app);
            let seen = at_work(&f).and_then(|t| match t {
                Target::Played(Who::Enemy, _) => f.card_at(t),
                _ => None,
            });
            let is_trap = |c: CardId| f.game().is_some_and(|g| g.card(c).kind == Kind::Trap);
            if let Some(card) = seen.filter(|&c| is_trap(c) == trap) {
                app.update();
                return Some(card);
            }
            if !f.playback.playing() {
                break;
            }
        }
    }
    None
}

/// The card activated takes the panel from the card under a resting pointer, and keeps it until the
/// pointer moves onto another card.
fn an_enemy_card_takes_the_panel(trap: bool) {
    let c = test_content();
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..5 {
            let mut app = timed(c, &enemy, seed, Speed::Normal);
            let Some(card) = work_under_a_resting_pointer(&mut app, trap) else {
                continue;
            };
            assert_eq!(panel_card(&mut app), Some(card));
            wait(&mut app);
            app.update();
            if fight(&mut app).over() || fight(&mut app).frozen() {
                continue;
            }
            assert_eq!(panel_card(&mut app), Some(card), "it stays once done");
            let other = Some(Target::Hand(1));
            let under = fight(&mut app).card_at(Target::Hand(1));
            app.world_mut().resource_mut::<Hover>().0 = other;
            app.update();
            assert_eq!(panel_card(&mut app), under, "another card takes it back");
            return;
        }
    }
    panic!("no enemy card is at work");
}

#[test]
fn an_enemy_activation_takes_the_panel_from_a_resting_pointer() {
    an_enemy_card_takes_the_panel(false);
}

#[test]
fn an_enemy_trap_takes_the_panel_from_a_resting_pointer() {
    an_enemy_card_takes_the_panel(true);
}

/// A question about a card at work is written on the right: the card keeps its panel, words and all.
#[test]
fn a_question_leaves_the_card_at_work_whole() {
    let c = test_content();
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..5 {
            let mut app = timed(c, &enemy, seed, Speed::Fast);
            for _ in 0..100 {
                wait(&mut app);
                app.update();
                if fight(&mut app).over() {
                    break;
                }
                let f = fight(&mut app);
                if f.prompt().tone != Tone::Quiet && at_work(&f).is_some() {
                    app.update();
                    let w = app.world_mut();
                    let mut q = w.query_filtered::<&Node, With<Preview>>();
                    let height = q.single(w).expect("one panel").height;
                    assert_eq!(height, px(crate::layout::TABLE.preview.height()));
                    let mut q = w.query::<(&Panel, &Node)>();
                    let note = q.iter(w).find(|(p, _)| **p == Panel::Note);
                    let left = note.map(|(_, n)| n.left);
                    assert_eq!(left, Some(px(crate::layout::note_bar().min.x)));
                    let mut q = w.query_filtered::<&Children, With<Preview>>();
                    let children = q.single(w).expect("one panel").len();
                    assert!(children > 1, "the card lost its words");
                    return;
                }
                let (_, i) = choice(&mut app);
                fight(&mut app).play(Step::Act(i));
            }
        }
    }
    panic!("no question is asked with a card at work");
}
