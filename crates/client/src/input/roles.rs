//! The roles: what each input is for, the same on every screen (`docs/design/ui/system.md` §3). Keys and
//! controller buttons are bound here, to a role; what a role does on a screen is in `state/` (`Fight::key`).

use crate::target::{Does, Key};
use bevy::input::gamepad::GamepadButton;
use bevy::prelude::KeyCode;

/// What an input is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// One step back, or closes the top overlay; with nothing to go back to, opens the run menu.
    Back,
    /// The run menu, on every screen of a run.
    Menu,
    /// The main action: confirm, continue, play.
    Main,
    /// The page or tab before, where there is a pager.
    PageBack,
    /// The page or tab after.
    PageNext,
}

/// One row: a role, the key it sends, the keyboard keys and the controller buttons that have it.
pub struct Row {
    pub role: Role,
    pub key: Key,
    pub keys: &'static [KeyCode],
    pub buttons: &'static [GamepadButton],
}

/// The table of roles: the one place that says which input has which role.
pub const ROLES: [Row; 5] = [
    Row {
        role: Role::Back,
        key: Key::Cancel,
        keys: &[KeyCode::Escape],
        buttons: &[GamepadButton::East],
    },
    Row {
        role: Role::Menu,
        key: Key::Menu,
        keys: &[KeyCode::KeyM],
        buttons: &[GamepadButton::Start],
    },
    Row {
        role: Role::Main,
        key: Key::Enter,
        keys: &[KeyCode::Enter, KeyCode::NumpadEnter],
        buttons: &[GamepadButton::RightTrigger2],
    },
    Row {
        role: Role::PageBack,
        key: Key::Older,
        keys: &[KeyCode::PageUp, KeyCode::ArrowLeft],
        buttons: &[GamepadButton::LeftTrigger],
    },
    Row {
        role: Role::PageNext,
        key: Key::Newer,
        keys: &[KeyCode::PageDown, KeyCode::ArrowRight],
        buttons: &[GamepadButton::RightTrigger],
    },
];

impl Role {
    /// The key this role sends to `Fight::key`.
    pub fn key(self) -> Key {
        ROLES
            .iter()
            .find(|r| r.role == self)
            .map_or(Key::Cancel, |r| r.key)
    }
}

/// The key of a keyboard key that has a role.
pub fn key_of(code: KeyCode) -> Option<Key> {
    ROLES.iter().find(|r| r.keys.contains(&code)).map(|r| r.key)
}

/// What a controller button with a role does.
pub fn does_of(button: GamepadButton) -> Option<Does> {
    let row = ROLES.iter().find(|r| r.buttons.contains(&button))?;
    Some(Does::Key(row.key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_input_has_two_roles() {
        let keys: Vec<KeyCode> = ROLES.iter().flat_map(|r| r.keys.iter().copied()).collect();
        let pads: Vec<GamepadButton> = ROLES
            .iter()
            .flat_map(|r| r.buttons.iter().copied())
            .collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[i + 1..].contains(k), "{k:?}");
        }
        for (i, b) in pads.iter().enumerate() {
            assert!(!pads[i + 1..].contains(b), "{b:?}");
        }
        assert_eq!(key_of(KeyCode::Escape), Some(Key::Cancel));
        assert_eq!(does_of(GamepadButton::Start), Some(Does::Key(Key::Menu)));
        assert_eq!(Role::Main.key(), Key::Enter);
    }
}
