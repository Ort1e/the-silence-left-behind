//! A keyword in a card's text tells what it means, and a pinned panel stays for the pointer to reach it.

use super::pointer::{entity, hit, pointer, ready};
use super::{fight, kit};
use crate::input::Hover;
use crate::look::terms::{Term, Told};
use crate::target::{Key, Target};
use bevy::picking::events::{PointerOut, PointerOver};
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;

fn hover(app: &mut App, t: Option<Target>) {
    app.world_mut().resource_mut::<Hover>().0 = t;
    app.update();
}

fn terms(app: &mut App) -> Vec<Entity> {
    let w = app.world_mut();
    let mut q = w.query_filtered::<Entity, With<Term>>();
    q.iter(w).collect()
}

/// A card of the hand whose text has a term.
fn a_worded_card(app: &mut App) -> Target {
    for i in 0..fight(app).game().expect("a fight").player().hand.len() {
        hover(app, Some(Target::Hand(i)));
        if !terms(app).is_empty() {
            return Target::Hand(i);
        }
    }
    panic!("no card in hand says a keyword");
}

#[test]
fn pointing_at_a_term_tells_it_and_leaving_takes_it_back() {
    let mut app = ready();
    a_worded_card(&mut app);
    let term = terms(&mut app)[0];
    let before = kit::texts(&mut app).len();
    app.world_mut().trigger(PointerOver {
        entity: term,
        pointer: pointer(PointerId::Mouse),
        hit: hit(),
    });
    app.update();
    assert!(app.world().resource::<Told>().pointing());
    assert_eq!(kit::texts(&mut app).len(), before + 1, "its definition");
    app.world_mut().trigger(PointerOut {
        entity: term,
        pointer: pointer(PointerId::Mouse),
        hit: hit(),
    });
    app.update();
    assert_eq!(kit::texts(&mut app).len(), before);
}

#[test]
fn a_pinned_panel_stays_until_escape() {
    let mut app = ready();
    let card = a_worded_card(&mut app);
    // Right there, pointing at the card.
    let _ = entity(&mut app, card);
    fight(&mut app).picking.pin(Some(card));
    hover(&mut app, None);
    assert!(!terms(&mut app).is_empty(), "its words are still there");
    kit::key(&mut app, Key::Cancel);
    app.update();
    assert_eq!(fight(&mut app).picking.pinned(), None);
}
