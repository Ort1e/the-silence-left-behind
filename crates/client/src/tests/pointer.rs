//! Real pointer events on the entities.

use super::{app, fight, start, test_content};
use crate::input::{Clickable, Hover};
use crate::state::Fight;
use crate::target::Target;
use bevy::camera::NormalizedRenderTarget;
use bevy::picking::backend::HitData;
use bevy::picking::events::{
    Pointer, PointerClick, PointerDrag, PointerDragDrop, PointerDragEnd, PointerDragStart,
    PointerOver,
};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;
use duel_core::Who;
use presenter::Item;

pub fn pointer(id: PointerId) -> Pointer {
    let location = Location {
        target: NormalizedRenderTarget::None {
            width: 1920,
            height: 1080,
        },
        position: Vec2::ZERO,
    };
    Pointer::new(id, location)
}

pub fn hit() -> HitData {
    HitData::new(Entity::PLACEHOLDER, 0.0, None, None)
}

pub fn entity(app: &mut App, t: Target) -> Entity {
    let w = app.world_mut();
    let mut q = w.query::<(Entity, &Clickable)>();
    let found = q.iter(w).find(|(_, c)| c.0 == t);
    found.unwrap_or_else(|| panic!("no {t:?}")).0
}

fn click(app: &mut App, t: Target, button: PointerButton) {
    let entity = entity(app, t);
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: pointer(PointerId::Mouse),
        button,
        hit: hit(),
        duration: default(),
        count: 1,
    });
    app.update();
}

pub fn ready() -> App {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    let mut app = app(Fight::new(c.clone(), start, true).instant());
    while fight(&mut app).session.bout.busy() {
        click(&mut app, Target::Next, PointerButton::Primary);
    }
    app
}

#[test]
fn clicks_and_hovers_reach_the_fight() {
    let mut app = ready();
    click(&mut app, Target::EndTurn, PointerButton::Secondary);
    assert!(
        !fight(&mut app).session.bout.busy(),
        "only the left button acts"
    );
    let entity = entity(&mut app, Target::Hand(0));
    app.world_mut().trigger(PointerOver {
        entity,
        pointer: pointer(PointerId::Mouse),
        hit: hit(),
    });
    assert_eq!(app.world().resource::<Hover>().0, Some(Target::Hand(0)));
    click(&mut app, Target::EndTurn, PointerButton::Primary);
    assert!(fight(&mut app).session.bout.busy(), "the enemy plays");
}

/// Half-size window: 100 window pixels are 200 design pixels.
#[test]
fn a_drag_follows_the_window_scale_and_drops() {
    let mut app = ready();
    let source = {
        let f = fight(&mut app);
        let hand = f.game().expect("a fight").player().hand.clone();
        let next = f.next_picks();
        let i = hand.iter().position(|&c| next.contains(&Item::Hand(c)));
        Target::Hand(i.expect("a playable card"))
    };
    let dragged = entity(&mut app, source);
    app.world_mut().resource_mut::<UiScale>().0 = 0.5;
    let w = app.world_mut();
    w.trigger(PointerDragStart {
        entity: dragged,
        pointer: pointer(PointerId::Mouse),
        button: PointerButton::Primary,
        hit: hit(),
    });
    let home = w
        .get::<crate::fight::sync::Home>(dragged)
        .expect("a card")
        .rect
        .min;
    w.trigger(PointerDrag {
        entity: dragged,
        pointer: pointer(PointerId::Mouse),
        button: PointerButton::Primary,
        distance: Vec2::new(0.0, -100.0),
        delta: Vec2::ZERO,
    });
    app.update();
    let node = app.world().get::<Node>(dragged).expect("a node");
    assert_eq!(node.top, px(home.y - 200.0));
    // Let go on the enemy's deck side: nothing there takes a hand card.
    let onto = entity(&mut app, Target::Life(Who::Player));
    let w = app.world_mut();
    w.trigger(PointerDragDrop {
        entity: onto,
        pointer: pointer(PointerId::Mouse),
        button: PointerButton::Primary,
        dropped: dragged,
        hit: hit(),
    });
    w.trigger(PointerDragEnd {
        entity: dragged,
        pointer: pointer(PointerId::Mouse),
        button: PointerButton::Primary,
        distance: Vec2::new(0.0, -100.0),
    });
    // It goes back smoothly.
    let frame = std::time::Duration::from_millis(100);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(frame));
    for _ in 0..6 {
        app.update();
    }
    let node = app.world().get::<Node>(dragged).expect("a node");
    assert_eq!(node.top, px(home.y), "back in the hand");
    assert!(fight(&mut app).picking.held().is_none());
}
