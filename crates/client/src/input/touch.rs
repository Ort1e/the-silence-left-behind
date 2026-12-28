//! What touch needs beyond the picking events. Bevy drops a finger's pointer when it is lifted, so no
//! `PointerOut` follows: a tapped card stays hovered, and its preview open, until the next touch.
//! A long press only reads, a swipe over a scrolled list only scrolls. A tap that starts and ends in one frame, which picking loses, is clicked here.

use super::{Clickable, DragOffset, Hover, PointerAt};
use crate::fight::hud::preview_text;
use crate::state::Fight;
use crate::target::Target;
use crate::{Playing, Read, Step, screens};
use bevy::ecs::system::SystemParam;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::picking::PickingSystems;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{PointerButton, PointerId};
use bevy::prelude::*;
use std::time::Duration;

/// Window pixels before a finger drags: it shakes more than a mouse, and a small screen makes
/// `DRAG_START` (design pixels) tiny.
const SHAKE: f32 = 10.0;

/// Too short a way to be a drag of this pointer, if it isn't one already.
pub fn shaking(pointer: PointerId, distance: Vec2) -> bool {
    pointer.is_touch() && distance.length() < SHAKE
}

/// A finger that stays this long reads what it is on: lifting it does nothing.
pub const HOLD: Duration = Duration::from_millis(400);

/// True if this click is the end of a long press on something with a text that is shown: a card of the
/// fight, or a screen's target while the screen has a detail box (`detail`).
pub fn reading(pointer: PointerId, duration: Duration, f: &Fight, t: Target, detail: bool) -> bool {
    let told = || match t {
        Target::Screen(go) => detail && screens::about(f, go).is_some(),
        t => preview_text(f, t).is_some(),
    };
    pointer.is_touch() && duration >= HOLD && told()
}

/// Is there a text to read on `t`: a card of the fight, or a screen's target that a detail box tells.
pub fn readable(f: &Fight, t: Target) -> bool {
    match t {
        Target::Screen(go) => screens::about(f, go).is_some(),
        t => preview_text(f, t).is_some(),
    }
}

/// The fingers that went too far to be tapping, and where each one came down. Kept until the finger's
/// next touch: picking clicks after the finger is lifted.
#[derive(Resource, Default)]
pub struct Swipes(Vec<(u64, Vec2, bool)>);

impl Swipes {
    /// The list under a finger moves with it, so picking clicks what the finger started on.
    pub fn swiped(&self, pointer: PointerId) -> bool {
        matches!(pointer, PointerId::Touch(id) if self.0.iter().any(|&(i, _, far)| i == id && far))
    }
}

fn swipes(mut touches: MessageReader<TouchInput>, mut swipes: ResMut<Swipes>) {
    for t in touches.read() {
        if t.phase == TouchPhase::Started {
            swipes.0.retain(|&(id, ..)| id != t.id);
            swipes.0.push((t.id, t.position, false));
        } else if let Some((_, from, far)) = swipes.0.iter_mut().find(|(id, ..)| *id == t.id) {
            *far |= from.distance(t.position) >= SHAKE;
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_message::<TouchInput>()
        .add_message::<PointerClick>()
        .init_resource::<Swipes>()
        .add_systems(First, (forget, swipes).before(PickingSystems::Input))
        .add_systems(
            Update,
            (lift.in_set(Read::Touch), quick_taps)
                .chain()
                .after(Read::Scale)
                .in_set(Step::Input),
        );
}

/// The fingers that came and left within these events, without moving far.
fn same_frame_taps<'a>(touches: impl Iterator<Item = &'a TouchInput>) -> Vec<u64> {
    let mut started: Vec<(u64, Vec2)> = Vec::new();
    let mut taps = Vec::new();
    for t in touches {
        let near = |at: &Vec2| at.distance(t.position) < SHAKE;
        match t.phase {
            TouchPhase::Started => started.push((t.id, t.position)),
            TouchPhase::Moved => started.retain(|(id, at)| *id != t.id || near(at)),
            TouchPhase::Ended => {
                if started.iter().any(|(id, at)| *id == t.id && near(at)) {
                    taps.push(t.id);
                }
                started.retain(|(id, _)| *id != t.id);
            }
            TouchPhase::Canceled => started.retain(|(id, _)| *id != t.id),
        }
    }
    taps
}

/// What is under the fingers, and what of it takes a click.
#[derive(SystemParam)]
struct Under<'w, 's> {
    map: Option<Res<'w, HoverMap>>,
    clickables: Query<'w, 's, &'static Clickable>,
    parents: Query<'w, 's, &'static ChildOf>,
}

/// Bevy's picking loses a tap that starts and ends in one frame (a slow phone): its release looks at
/// the hover map of the frame before, where a finger that just came isn't. Such a tap is clicked here,
/// on what is under it, unless picking did click.
fn quick_taps(
    mut touches: MessageReader<TouchInput>,
    mut clicks: MessageReader<PointerClick>,
    under: Under,
    mut fight: ResMut<Playing>,
) {
    let Under {
        map: under,
        clickables,
        parents,
    } = under;
    let taps = same_frame_taps(touches.read());
    let clicked: Vec<PointerId> = clicks
        .read()
        .filter(|c| c.button == PointerButton::Primary)
        .map(|c| c.pointer.id)
        .collect();
    let Some(under) = under else { return };
    for id in taps.into_iter().map(PointerId::Touch) {
        if clicked.contains(&id) {
            continue;
        }
        let hits = under.get(&id).into_iter().flatten();
        let top = hits.min_by(|a, b| a.1.depth.total_cmp(&b.1.depth));
        let Some((&hit, _)) = top else { continue };
        // As a click bubbles: the first clickable from there up.
        let up = std::iter::once(hit).chain(parents.iter_ancestors(hit));
        if let Some(c) = up.filter_map(|e| clickables.get(e).ok()).next() {
            fight.click(c.0);
        }
    }
}

/// A new touch: nothing is hovered until picking says so.
fn forget(mut touches: MessageReader<TouchInput>, mut hover: ResMut<Hover>) {
    if touches.read().any(|t| t.phase == TouchPhase::Started) {
        hover.0 = None;
    }
}

/// Where the pointer is, what it is on and how far it drags.
#[derive(SystemParam)]
pub(super) struct PointerState<'w> {
    hover: ResMut<'w, Hover>,
    offset: ResMut<'w, DragOffset>,
    at: ResMut<'w, PointerAt>,
}

pub(super) fn lift(
    mut touches: MessageReader<TouchInput>,
    scale: Res<UiScale>,
    pointer: PointerState,
    mut fight: ResMut<Playing>,
    mut finger: Local<Option<Vec2>>,
) {
    let PointerState {
        mut hover,
        mut offset,
        mut at,
    } = pointer;
    for t in touches.read() {
        if t.phase == TouchPhase::Started {
            fight.finger_touched();
        }
        *finger = match t.phase {
            TouchPhase::Started | TouchPhase::Moved => Some(t.position / scale.0),
            TouchPhase::Ended => {
                // A tap beside everything only fast-forwards.
                if hover.0.is_none() {
                    fight.flush();
                }
                None
            }
            TouchPhase::Canceled => {
                // No `PointerDragEnd` comes: the drag would stay and swallow the next clicks.
                hover.0 = None;
                offset.0 = Vec2::ZERO;
                fight.drag_end();
                None
            }
        };
    }
    // The arrow of an attack points at the finger.
    if finger.is_some() {
        at.set_if_neq(PointerAt(*finger));
    }
}
