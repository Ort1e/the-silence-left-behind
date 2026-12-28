//! A controller: the D-pad and the left stick move a focus over what can be clicked, A clicks it
//! (the same path as a click), the other buttons are keys. The focus is the hover: it shows the same
//! previews. It shows once a controller is used and goes when the mouse or a finger is.

mod cursor;
mod spots;

use super::{Hover, PointerAt, roles};
use crate::input::scroll::Reveal;
use crate::state::focus::{self, Context, Dir};
use crate::target::{Does, Key, Target};
use crate::{Playing, Read};
use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton};
use bevy::input::touch::TouchInput;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
pub use cursor::Cursor;
pub use spots::{Spot, Spots};

/// The buttons apart from the D-pad: the help lists them (`state::help::PAD`).
pub const BUTTONS: [(GamepadButton, Does); 7] = [
    (GamepadButton::South, Does::Click),
    (GamepadButton::North, Does::Key(Key::EndTurn)),
    (GamepadButton::West, Does::Key(Key::Skip)),
    (GamepadButton::LeftTrigger2, Does::Key(Key::Log)),
    (GamepadButton::Select, Does::Key(Key::Deck)),
    (GamepadButton::LeftThumb, Does::Key(Key::Mute)),
    (GamepadButton::RightThumb, Does::Key(Key::Read)),
];

/// What a button does: the roles first (`roles::ROLES`).
pub fn does_of(button: GamepadButton) -> Option<Does> {
    roles::does_of(button).or_else(|| BUTTONS.iter().find(|(b, _)| *b == button).map(|&(_, d)| d))
}

const ARROWS: [(GamepadButton, Dir); 4] = [
    (GamepadButton::DPadUp, Dir::Up),
    (GamepadButton::DPadDown, Dir::Down),
    (GamepadButton::DPadLeft, Dir::Left),
    (GamepadButton::DPadRight, Dir::Right),
];

/// How far the stick goes before it counts.
const PUSH: f32 = 0.55;
/// Seconds a direction is held before it repeats, then between two repeats.
const WAIT: f32 = 0.4;
const AGAIN: f32 = 0.13;
/// Frames before a new screen is all laid out.
const SETTLE: u8 = 3;

/// The controller's focus.
#[derive(Resource, Default, Debug)]
pub struct Pad {
    /// The last input came from a controller: the focus shows.
    pub active: bool,
    /// What is focused, once there is something to focus.
    pub focus: Option<Spot>,
    context: Option<Context>,
    /// The start is found again for a few frames, while the new screen is laid out; and once more
    /// after the events it was found during.
    settling: u8,
    early: bool,
    /// Where the focus goes back to, instead of a start.
    back: Option<Spot>,
    /// The focus before something was opened over the screen.
    under: Option<(Context, Spot)>,
    /// The direction held, and the seconds until it moves again.
    held: Option<(Dir, f32)>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Pad>()
        .add_systems(
            Update,
            // `follow` first: what is on screen was drawn from the state as it is, which a button
            // pressed now will change.
            (leave, follow, buttons).chain().in_set(Read::Pad),
        )
        .add_plugins(cursor::plugin);
}

/// The mouse and the fingers: whether one was used, and where the mouse was.
#[derive(SystemParam)]
struct Pointing<'w, 's> {
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: MessageReader<'w, 's, TouchInput>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    was: Local<'s, Option<Vec2>>,
}

impl Pointing<'_, '_> {
    /// True if the mouse moved or clicked, or a finger touched, since the last call.
    fn used(&mut self) -> bool {
        let at = self.window.single().ok().and_then(Window::cursor_position);
        let moved = matches!((*self.was, at), (Some(a), Some(b)) if a.distance(b) > 1.0);
        *self.was = at.or(*self.was);
        let touched = self.touches.read().count() > 0;
        moved || touched || self.mouse.get_just_pressed().next().is_some()
    }
}

/// The mouse or a finger: the focus goes, and what is under the pointer is hovered again.
fn leave(
    mut pointing: Pointing,
    mut pad: ResMut<Pad>,
    mut hover: ResMut<Hover>,
    under: Option<Res<HoverMap>>,
    spots: Spots,
) {
    // Read even with no pad in use: the mouse's place is kept, and the touches are not left over.
    let used = pointing.used();
    if !pad.active || !used {
        return;
    }
    pad.active = false;
    pad.held = None;
    // A mouse resting on something says nothing until it leaves it.
    let hits = under.as_ref().and_then(|u| u.get(&PointerId::Mouse));
    let hits = hits.into_iter().flatten();
    let top = hits.min_by(|a, b| a.1.depth.total_cmp(&b.1.depth));
    hover.0 = top.and_then(|(&hit, _)| spots.target_of(hit));
}

/// What was pressed on any controller: the buttons, and the direction held.
fn read<'a>(pads: impl Iterator<Item = &'a Gamepad>) -> (Vec<GamepadButton>, Option<(Dir, bool)>) {
    let mut pressed = Vec::new();
    let mut held = None;
    for g in pads {
        pressed.extend(g.get_just_pressed().copied());
        let arrow = ARROWS.iter().find(|(b, _)| g.pressed(*b));
        let axis = |a| g.get(a).unwrap_or(0.0);
        let stick = Vec2::new(axis(GamepadAxis::LeftStickX), axis(GamepadAxis::LeftStickY));
        // Up is positive on a stick.
        let way = match () {
            () if stick.length() < PUSH => None,
            () if stick.x.abs() > stick.y.abs() => {
                Some(if stick.x > 0.0 { Dir::Right } else { Dir::Left })
            }
            () => Some(if stick.y > 0.0 { Dir::Up } else { Dir::Down }),
        };
        let tapped = ARROWS.iter().find(|(b, _)| g.just_pressed(*b));
        let now = tapped.map(|&(_, d)| (d, true));
        held = held.or(now).or(arrow.map(|&(_, d)| (d, false)));
        held = held.or(way.map(|d| (d, false)));
    }
    (pressed, held)
}

fn buttons(
    time: Res<Time>,
    pads: Query<&Gamepad>,
    spots: Spots,
    mut pad: ResMut<Pad>,
    (mut fight, mut reveal): (ResMut<Playing>, ResMut<Reveal>),
) {
    let (pressed, held) = read(pads.iter());
    // A direction moves at once, then after a wait, again and again.
    let step = match (held, pad.held) {
        (None, _) => {
            pad.held = None;
            None
        }
        (Some((d, tapped)), Some((was, left))) if was == d && !tapped => {
            let left = left - time.delta_secs();
            pad.held = Some((d, if left <= 0.0 { AGAIN } else { left }));
            (left <= 0.0).then_some(d)
        }
        (Some((d, _)), _) => {
            pad.held = Some((d, WAIT));
            Some(d)
        }
    };
    let used = |b: &GamepadButton| does_of(*b).is_some();
    if step.is_none() && !pressed.iter().any(used) {
        return;
    }
    fight.pad_used();
    // The first push after the mouse only shows the focus: nothing is clicked unseen.
    let shown = pad.active;
    pad.active = true;
    if !shown {
        pad.context = None;
    }
    if let Some(dir) = step.filter(|_| shown) {
        move_focus(&mut pad, &spots, &fight, dir);
        reveal.0 = pad.focus.map(|s| s.entity);
        (pad.settling, pad.early) = (0, false);
    }
    for button in pressed {
        let Some(does) = does_of(button) else {
            continue;
        };
        match does {
            Does::Click => {
                if let Some(t) = pad.focus.filter(|_| shown).map(|s| s.target) {
                    click(&mut fight, t);
                }
            }
            Does::Key(Key::Read) => super::pin(&mut fight, pad.focus.map(|s| s.target)),
            Does::Key(k) => fight.key(k),
        }
    }
}

/// As a click of the mouse; on nothing that answers, it fast-forwards as a click beside everything.
fn click(fight: &mut Playing, t: Target) {
    if !fight.answers(t) {
        fight.flush();
    }
    fight.click(t);
}

fn move_focus(pad: &mut Pad, spots: &Spots, fight: &Playing, dir: Dir) {
    let all = spots.all(fight.layout);
    let Some(from) = pad.focus else { return };
    let others: Vec<Spot> = all
        .into_iter()
        .filter(|s| s.entity != from.entity)
        .collect();
    let boxes: Vec<Rect> = others.iter().map(|s| s.nav).collect();
    if let Some(i) = focus::next(from.nav, &boxes, dir) {
        pad.focus = Some(others[i]);
    }
}

/// Keeps the focus on something that is there, and hovers it.
fn follow(
    spots: Spots,
    fight: Res<Playing>,
    mut pad: ResMut<Pad>,
    mut hover: ResMut<Hover>,
    mut at: ResMut<PointerAt>,
) {
    if !pad.active {
        return;
    }
    let all = spots.all(fight.layout);
    if all.is_empty() {
        // The new screen isn't laid out yet.
        return;
    }
    let context = fight.focus_context();
    if pad.context != Some(context) {
        // Back from what was over the screen: where the focus was.
        let leaving = pad.context.zip(pad.focus);
        pad.back = pad.under.filter(|(c, _)| *c == context).map(|(_, s)| s);
        if let Some(left) = leaving.filter(|(c, _)| c.bare() && !context.bare()) {
            pad.under = Some(left);
        }
        pad.context = Some(context);
        pad.settling = SETTLE;
        pad.early = pad.back.is_none() && fight.playback.playing();
    }
    if pad.early && !fight.playback.playing() {
        pad.early = false;
        pad.settling = SETTLE;
    }
    if pad.settling > 0 {
        pad.settling -= 1;
        pad.focus = pad.back;
    }
    let boxes = || all.iter().map(|s| s.rect).enumerate();
    let found = match pad.focus {
        // The same entity, or the same thing drawn again, or what is where it was.
        Some(was) => {
            let same = all
                .iter()
                .position(|s| s.entity == was.entity && s.target == was.target);
            let drawn = || {
                let same = boxes().filter(|&(i, _)| all[i].target == was.target);
                focus::nearest(was.rect.center(), same)
            };
            same.or_else(drawn)
                .or_else(|| focus::nearest(was.rect.center(), boxes()))
        }
        None => {
            let named: Vec<(Target, Rect)> = all.iter().map(|s| (s.target, s.rect)).collect();
            fight.focus_start(&named)
        }
    };
    pad.focus = found.map(|i| all[i]);
    let target = pad.focus.map(|s| s.target);
    if hover.0 != target {
        hover.0 = target;
    }
    // The detail boxes keep away from it, and an attack's arrow points at it.
    at.set_if_neq(PointerAt(pad.focus.map(|s| s.rect.center())));
}
