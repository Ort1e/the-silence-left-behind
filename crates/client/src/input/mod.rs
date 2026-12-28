//! Pointer, keys, controller (`pad/`) and fingers (`touch.rs`) to `Fight` calls. No rules here.

pub mod hover;
pub mod pad;
pub mod roles;
pub mod scroll;
pub mod touch;

use crate::fight::sync::Slot;
use crate::layout::Layout;
use crate::look::terms::Told;
use crate::screens::Detail;
use crate::state::Fight;
use crate::target::{Key, Target};
use crate::{Playing, Read, Step};
use bevy::ecs::system::SystemParam;
use bevy::picking::events::{
    PointerClick, PointerDrag, PointerDragDrop, PointerDragEnd, PointerDragStart, PointerOut,
    PointerOver,
};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// What a click or a drop on this entity is about.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Clickable(pub Target);

/// The card last clicked: its buttons open on it, not on another card that shows the same target.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Clicked(pub Option<Slot>);

/// Dragging it picks it.
#[derive(Component)]
pub struct Draggable;

/// What the pointer is on.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Hover(pub Option<Target>);

/// Where the dragged card is, from its place, in design pixels.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct DragOffset(pub Vec2);

/// The pointer on the design screen.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct PointerAt(pub Option<Vec2>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Hover>()
        .init_resource::<Clicked>()
        .init_resource::<DragOffset>()
        .init_resource::<PointerAt>()
        .add_observer(click)
        .add_observer(over)
        .add_observer(out)
        .add_observer(drag_start)
        .add_observer(drag)
        .add_observer(drop)
        .add_observer(drag_end)
        .add_systems(
            Update,
            (scale.in_set(Read::Scale), (typing, keys).chain()).in_set(Step::Input),
        )
        .add_plugins((touch::plugin, pad::plugin, scroll::plugin));
}

/// What a click reads of the screen.
#[derive(SystemParam)]
struct OnScreen<'w, 's> {
    clickables: Query<'w, 's, &'static Clickable>,
    slots: Query<'w, 's, &'static Slot>,
    details: Query<'w, 's, (), With<Detail>>,
    swipes: Res<'w, touch::Swipes>,
    parents: Query<'w, 's, &'static ChildOf>,
    scrolls: Query<'w, 's, (), With<scroll::Scrollable>>,
}

fn click(
    e: On<PointerClick>,
    screen: OnScreen,
    mut fight: ResMut<Playing>,
    mut clicked: ResMut<Clicked>,
) {
    let OnScreen {
        clickables: q,
        slots,
        details,
        swipes,
        parents,
        scrolls,
    } = screen;
    let scrolled = || {
        let mut up = parents.iter_ancestors(e.event_target());
        swipes.swiped(e.pointer.id) && up.any(|a| scrolls.contains(a))
    };
    if e.button == PointerButton::Primary
        && let Ok(c) = q.get(e.event_target())
        && !scrolled()
    {
        // A long press reads: the panel stays for the taps on its words.
        if touch::reading(e.pointer.id, e.duration, &fight, c.0, !details.is_empty()) {
            fight.picking.pin(Some(c.0));
        } else {
            clicked.0 = slots.get(e.event_target()).ok().copied();
            fight.click(c.0);
        }
    }
}

fn over(e: On<PointerOver>, q: Query<&Clickable>, mut hover: ResMut<Hover>) {
    if let Ok(c) = q.get(e.event_target()) {
        hover.0 = Some(c.0);
    }
}

fn out(e: On<PointerOut>, q: Query<&Clickable>, mut hover: ResMut<Hover>) {
    if let Ok(c) = q.get(e.event_target())
        && hover.0 == Some(c.0)
    {
        hover.0 = None;
    }
}

fn drag_start(
    e: On<PointerDragStart>,
    q: Query<&Clickable, With<Draggable>>,
    mut fight: ResMut<Playing>,
    mut offset: ResMut<DragOffset>,
) {
    if e.button == PointerButton::Primary
        && let Ok(c) = q.get(e.event_target())
    {
        offset.0 = Vec2::ZERO;
        fight.drag_start(c.0);
    }
}

fn drag(
    e: On<PointerDrag>,
    q: Query<(), With<Draggable>>,
    scale: Res<UiScale>,
    mut fight: ResMut<Playing>,
    mut offset: ResMut<DragOffset>,
) {
    if e.button == PointerButton::Primary && q.contains(e.event_target()) {
        let live = fight.picking.drag().is_some_and(|d| d.live);
        if !live && touch::shaking(e.pointer.id, e.distance) {
            return;
        }
        // Drag distances are in window pixels.
        offset.0 = e.distance / scale.0;
        fight.drag_move(offset.0.length());
    }
}

fn drop(e: On<PointerDragDrop>, q: Query<&Clickable>, mut fight: ResMut<Playing>) {
    if e.button == PointerButton::Primary
        && e.dropped != e.event_target()
        && let Ok(c) = q.get(e.event_target())
    {
        fight.drop_on(c.0);
    }
}

fn drag_end(
    e: On<PointerDragEnd>,
    q: Query<(), With<Draggable>>,
    mut fight: ResMut<Playing>,
    mut offset: ResMut<DragOffset>,
) {
    if e.button == PointerButton::Primary && q.contains(e.event_target()) {
        offset.0 = Vec2::ZERO;
        fight.drag_end();
    }
}

fn scale(
    window: Query<&Window, With<PrimaryWindow>>,
    mut fight: ResMut<Playing>,
    mut scale: ResMut<UiScale>,
    mut at: ResMut<PointerAt>,
) {
    let Ok(w) = window.single() else { return };
    // The window's size chooses the layout (a phone turned or entering fullscreen changes it).
    if w.width() > 0.0 && w.height() > 0.0 {
        let wanted = Layout::for_window(w.width(), w.height());
        if fight.bypass_change_detection().layout != wanted {
            fight.set_layout(wanted);
        }
    }
    let k = fight.layout.scale(w.width(), w.height());
    if k > 0.0 && scale.0 != k {
        scale.0 = k;
    }
    let p = PointerAt(w.cursor_position().map(|p| p / scale.0));
    if *at != p {
        *at = p;
    }
}

/// The keys that have no role (`roles::ROLES` has the others) and what they are (the digits apart): the
/// help lists them all (`state::help::KEYS`).
pub const BINDINGS: [(KeyCode, Key); 6] = [
    (KeyCode::KeyE, Key::EndTurn),
    (KeyCode::Space, Key::Skip),
    (KeyCode::Backspace, Key::Erase),
    (KeyCode::KeyL, Key::Log),
    (KeyCode::KeyD, Key::Deck),
    (KeyCode::KeyI, Key::Read),
];

/// Every key the keyboard reads: the roles first.
pub fn key_of(code: KeyCode) -> Option<Key> {
    roles::key_of(code).or_else(|| BINDINGS.iter().find(|(c, _)| *c == code).map(|&(_, k)| k))
}

pub const DIGITS: [KeyCode; 10] = [
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// What the keyboard still does while the console takes the letters: close, run, page, erase.
const WHILE_TYPING: [KeyCode; 8] = [
    KeyCode::Escape,
    KeyCode::Enter,
    KeyCode::NumpadEnter,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::Backspace,
];

/// The characters the keyboard types, into the report's message while it is open, or into the console
/// under the journal. Before `keys`: the key that opens the journal is not its first letter.
fn typing(
    mut typed: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut fight: ResMut<Playing>,
) {
    // Only reading must not mark the fight as changed.
    let report = fight.nav.report().is_some();
    let console = fight.typing();
    for key in typed.read() {
        if key.state.is_pressed()
            && let Some(text) = &key.text
        {
            if report {
                fight.type_report(text);
            } else if console {
                fight.type_text(text);
            }
        }
    }
}

/// Pins the panel of what is pointed at, or lets the pinned one go.
pub(super) fn pin(fight: &mut Fight, at: Option<Target>) {
    let at = at.filter(|&t| fight.picking.pinned().is_none() && touch::readable(fight, t));
    fight.picking.pin(at);
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    hover: Res<Hover>,
    term: Res<Told>,
    mut fight: ResMut<Playing>,
) {
    // A click beside everything only fast-forwards.
    if mouse.just_released(MouseButton::Left) && hover.0.is_none() && !term.pointing() {
        fight.picking.pin(None);
        fight.flush();
        fight.close_drawer();
    }
    let console = fight.typing();
    for k in keys.get_just_pressed() {
        // The console takes every letter and digit.
        if console && !WHILE_TYPING.contains(k) {
            continue;
        }
        let bound = key_of(*k);
        let digit = || {
            DIGITS
                .iter()
                .position(|d| d == k)
                .map(|i| Key::Digit(i as u8))
        };
        match bound.or_else(digit) {
            Some(Key::Read) => pin(&mut fight, hover.0),
            Some(key) => fight.key(key),
            None => {}
        }
    }
    if mouse.just_pressed(MouseButton::Right) {
        // With nothing to close, on a card: pins its panel.
        let reads = hover.0.is_some_and(|t| touch::readable(&fight, t));
        if reads && !fight.can_cancel() && fight.picking.pinned().is_none() {
            pin(&mut fight, hover.0);
        } else {
            fight.key(Key::Cancel);
        }
    }
}
