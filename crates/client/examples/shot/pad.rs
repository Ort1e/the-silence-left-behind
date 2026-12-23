//! `pad` among the arguments: a controller is in the picture, its focus shown. Letters after `pad:`
//! are pushed one by one: `u`, `d`, `l`, `r` on the D-pad, `a` and `s` for A and Start.

use bevy::input::gamepad::{
    GamepadButton, GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent,
    RawGamepadEvent,
};
use bevy::prelude::*;

/// Frames from one push to the next, and before the first.
const APART: u32 = 4;
const FIRST: u32 = 6;

#[derive(Resource)]
pub struct Script(Vec<GamepadButton>);

/// The pushes asked for, if the picture is of a controller. The first one only shows the focus.
pub fn asked(args: &mut Vec<String>) -> Option<Script> {
    let is_pad = |a: &String| a == "pad" || a.starts_with("pad:");
    let found = args.iter().find(|a| is_pad(a))?.clone();
    args.retain(|a| !is_pad(a));
    let pushes = found.trim_start_matches("pad").trim_start_matches(':');
    let pushes = pushes.chars().filter_map(|c| match c {
        'u' => Some(GamepadButton::DPadUp),
        'd' => Some(GamepadButton::DPadDown),
        'l' => Some(GamepadButton::DPadLeft),
        'r' => Some(GamepadButton::DPadRight),
        'a' => Some(GamepadButton::South),
        's' => Some(GamepadButton::Start),
        _ => None,
    });
    let wake = std::iter::once(GamepadButton::DPadDown);
    Some(Script(wake.chain(pushes).collect()))
}

/// Frames the pushes take.
pub fn frames(script: Option<&Script>) -> u32 {
    script.map_or(0, |s| FIRST + APART * s.0.len() as u32)
}

/// Where the pushes are: the frame, and the controller once it is connected.
#[derive(Default)]
pub struct Pushed {
    frame: u32,
    pad: Option<Entity>,
}

pub fn push(
    script: Option<Res<Script>>,
    mut state: Local<Pushed>,
    mut commands: Commands,
    mut connections: MessageWriter<GamepadConnectionEvent>,
    mut events: MessageWriter<RawGamepadEvent>,
) {
    let Some(script) = script else { return };
    state.frame += 1;
    let Some(gamepad) = state.pad else {
        let gamepad = commands.spawn_empty().id();
        let connected = GamepadConnection::Connected {
            name: "Picture".into(),
            vendor_id: None,
            product_id: None,
        };
        connections.write(GamepadConnectionEvent::new(gamepad, connected));
        state.pad = Some(gamepad);
        return;
    };
    let Some(since) = state.frame.checked_sub(FIRST) else {
        return;
    };
    // Down on a push's first frame, up on the next.
    let value = match since % APART {
        0 => 1.0,
        1 => 0.0,
        _ => return,
    };
    if let Some(&button) = script.0.get((since / APART) as usize) {
        let event = RawGamepadButtonChangedEvent::new(gamepad, button, value);
        events.write(RawGamepadEvent::Button(event));
    }
}
