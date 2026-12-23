//! Fingers: what `input/touch.rs` adds to the picking events.

use super::pointer::{entity, hit, pointer, ready};
use super::{fight, start};
use crate::input::touch::HOLD;
use crate::input::{Hover, PointerAt};
use crate::state::Fight;
use crate::target::{Go, RunGo, Target};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::picking::events::{PointerClick, PointerDrag, PointerDragStart, PointerOver};
use bevy::picking::pointer::{PointerButton, PointerId};
use bevy::prelude::*;
use duel_core::run::{EventState, EventStep, RunState};
use presenter::{Item, Screen};
use std::time::Duration;

const FINGER: PointerId = PointerId::Touch(7);

fn touch(app: &mut App, phase: TouchPhase, position: Vec2) {
    app.world_mut().write_message(TouchInput {
        phase,
        position,
        window: Entity::PLACEHOLDER,
        force: None,
        id: 7,
    });
    app.update();
}

fn hovered(app: &App) -> Option<Target> {
    app.world().resource::<Hover>().0
}

fn over(app: &mut App, t: Target) {
    let entity = entity(app, t);
    app.world_mut().trigger(PointerOver {
        entity,
        pointer: pointer(FINGER),
        hit: hit(),
    });
}

fn drag_start(app: &mut App, entity: Entity) {
    app.world_mut().trigger(PointerDragStart {
        entity,
        pointer: pointer(FINGER),
        button: PointerButton::Primary,
        hit: hit(),
    });
}

fn drag(app: &mut App, entity: Entity, id: PointerId, distance: f32) -> bool {
    app.world_mut().trigger(PointerDrag {
        entity,
        pointer: pointer(id),
        button: PointerButton::Primary,
        distance: Vec2::new(0.0, -distance),
        delta: Vec2::ZERO,
    });
    fight(app).picking.drag().is_some_and(|d| d.live)
}

/// A press of this long, then lifted.
fn press(app: &mut App, t: Target, id: PointerId, duration: Duration) {
    let entity = entity(app, t);
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: pointer(id),
        button: PointerButton::Primary,
        hit: hit(),
        duration,
        count: 1,
    });
    app.update();
}

const TAP: Duration = Duration::from_millis(150);

/// A hand card that a click takes.
fn playable(app: &mut App) -> Target {
    let f = fight(app);
    let next = f.next_picks();
    let hand = &f.game().expect("a fight").player().hand;
    let i = hand.iter().position(|&c| next.contains(&Item::Hand(c)));
    Target::Hand(i.expect("a playable card"))
}

#[test]
fn a_long_press_on_a_card_only_reads_it() {
    let mut app = ready();
    let card = playable(&mut app);
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    over(&mut app, card);
    press(&mut app, card, FINGER, HOLD);
    touch(&mut app, TouchPhase::Ended, Vec2::ZERO);
    assert_eq!(fight(&mut app).picking.held(), None);
    assert_eq!(hovered(&app), Some(card), "its preview stays");
    press(&mut app, card, FINGER, TAP);
    assert_eq!(fight(&mut app).picking.held(), Some(card), "a tap takes it");
}

#[test]
fn a_slow_mouse_and_a_slow_button_still_act() {
    let mut app = ready();
    let card = playable(&mut app);
    press(&mut app, card, PointerId::Mouse, HOLD);
    assert_eq!(fight(&mut app).picking.held(), Some(card));
    press(&mut app, Target::EndTurn, FINGER, HOLD);
    assert!(fight(&mut app).session.bout.busy(), "nothing to read there");
}

#[test]
fn a_long_press_on_a_map_node_does_not_enter_it() {
    let mut app = crate::tests::kit::run(20);
    let w = app.world_mut();
    let nodes: Vec<Target> = w
        .query::<&crate::input::Clickable>()
        .iter(w)
        .map(|c| c.0)
        .filter(|t| matches!(t, Target::Screen(Go::Run(RunGo::Node(_)))))
        .collect();
    let open = nodes.into_iter().find(|t| match t {
        Target::Screen(go) => fight(&mut app).can(*go),
        _ => false,
    });
    let open = open.expect("a node to enter");
    let on_map = |app: &mut App| {
        let f = fight(app);
        let state = f.session.flow.run().map(|r| &r.state);
        f.session.screen == Screen::Map && matches!(state, Some(RunState::Map))
    };
    press(&mut app, open, FINGER, HOLD);
    assert!(on_map(&mut app));
    press(&mut app, open, FINGER, TAP);
    assert!(!on_map(&mut app), "a tap does");
    let Target::Screen(go) = open else {
        unreachable!()
    };
    assert!(
        crate::screens::about(&fight(&mut app), go).is_none(),
        "the node left hovered tells nothing over the next screen"
    );
}

/// The cards of an event at this step, once a long press was made on the first one: is it picked?
fn held_at(step: EventStep) -> bool {
    let mut app = crate::tests::kit::run(20);
    let mut f = fight(&mut app);
    let event = f.session.content.events[0].id.clone();
    let state = EventState {
        event,
        step,
        gains: vec![],
    };
    f.session.flow.run_mut().expect("a run").state = RunState::Event(state);
    f.session.screen = Screen::Event;
    f.touched();
    app.update();
    let all = 0..fight(&mut app).session.content.cards.cards.len();
    let mut offered = all
        .map(|c| Go::Run(RunGo::PickCard(c)))
        .filter(|&g| fight(&mut app).can(g));
    let go = offered.next().expect("a card to pick");
    press(&mut app, Target::Screen(go), FINGER, HOLD);
    fight(&mut app).chosen(go)
}

/// An offer has its texts beside the cards and no detail box: a slow tap is a tap.
#[test]
fn a_long_press_reads_only_where_the_text_is_shown() {
    let staple = super::test_content().cards_from(duel_core::content::GENERIC)[0];
    assert!(held_at(EventStep::Staple(vec![staple])));
    assert!(held_at(EventStep::Rare(vec![staple])));
    assert!(!held_at(EventStep::Remove), "the deck has a detail box");
    assert!(!held_at(EventStep::Swap), "the deck has a detail box");
}

#[test]
fn a_tapped_card_stays_hovered_until_the_next_touch() {
    let mut app = ready();
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    over(&mut app, Target::Hand(0));
    touch(&mut app, TouchPhase::Ended, Vec2::ZERO);
    assert_eq!(hovered(&app), Some(Target::Hand(0)), "its preview is read");
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    assert_eq!(hovered(&app), None, "beside everything");
}

/// A phone: 12 design pixels are about 4 on the screen.
#[test]
fn a_shaking_finger_does_not_drag() {
    let mut app = ready();
    app.world_mut().resource_mut::<UiScale>().0 = 0.36;
    let card = entity(&mut app, Target::Hand(0));
    drag_start(&mut app, card);
    assert!(!drag(&mut app, card, FINGER, 9.0), "a tap");
    assert!(drag(&mut app, card, FINGER, 11.0), "a drag");
    assert!(drag(&mut app, card, FINGER, 2.0), "and it stays one");
    fight(&mut app).drag_end();
    drag_start(&mut app, card);
    assert!(drag(&mut app, card, PointerId::Mouse, 5.0), "a mouse does");
}

#[test]
fn a_cancelled_touch_ends_its_drag() {
    let mut app = ready();
    let card = entity(&mut app, Target::Hand(0));
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    drag_start(&mut app, card);
    assert!(drag(&mut app, card, FINGER, 100.0));
    touch(&mut app, TouchPhase::Canceled, Vec2::ZERO);
    assert!(fight(&mut app).picking.drag().is_none() && fight(&mut app).picking.held().is_none());
}

#[test]
fn the_arrow_follows_the_finger() {
    let mut app = ready();
    app.world_mut().resource_mut::<UiScale>().0 = 0.5;
    let at = |app: &App| app.world().resource::<PointerAt>().0;
    touch(&mut app, TouchPhase::Moved, Vec2::new(10.0, 20.0));
    assert_eq!(at(&app), Some(Vec2::new(20.0, 40.0)));
    app.update();
    assert!(at(&app).is_some(), "while it is down");
}

#[test]
fn a_tap_beside_everything_fast_forwards() {
    let c = super::test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    let mut app = super::app(Fight::new(c.clone(), start, true));
    assert!(fight(&mut app).playback.playing(), "the opening is shown");
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    over(&mut app, Target::Hand(0));
    touch(&mut app, TouchPhase::Ended, Vec2::ZERO);
    assert!(fight(&mut app).playback.playing(), "not on a card");
    touch(&mut app, TouchPhase::Started, Vec2::ZERO);
    touch(&mut app, TouchPhase::Ended, Vec2::ZERO);
    assert!(!fight(&mut app).playback.playing());
}
