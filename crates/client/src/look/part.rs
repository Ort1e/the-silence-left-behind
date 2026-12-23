//! What every part of a screen shares (`docs/design/ui/system.md` section 2): its five states with the marks that
//! show them by more than color; `node` puts a part at its rect (`layout/`) and `paint` colors it.

use crate::look::button::Role;
use crate::look::theme;
use bevy::prelude::*;
use presenter::Icon;

/// The five states of a clickable part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Normal,
    /// Under the mouse or the finger.
    Pointed,
    /// Has the controller's or Tab's focus.
    Focused,
    /// Does nothing now: no hover either.
    Disabled,
    /// The one taken among several.
    Chosen,
}

impl State {
    pub const ALL: [State; 5] = [
        State::Normal,
        State::Pointed,
        State::Focused,
        State::Disabled,
        State::Chosen,
    ];
}

/// The states a part is in at once (a chosen tab can be pointed too).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct States {
    pub disabled: bool,
    pub pointed: bool,
    pub focused: bool,
    pub chosen: bool,
}

impl From<State> for States {
    fn from(s: State) -> States {
        States {
            disabled: s == State::Disabled,
            pointed: s == State::Pointed,
            focused: s == State::Focused,
            chosen: s == State::Chosen,
        }
    }
}

/// How a part of a role looks in its states. Each state adds a mark that is not only a color: a ring,
/// a lift, a dashed edge, a check mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marks {
    pub fill: Color,
    pub text: Color,
    pub edge: Color,
    pub edge_width: f32,
    /// Disabled: the edge is drawn in dashes.
    pub dashed: bool,
    /// Around the edge: white `RING` when pointed, the role's color `FOCUS_RING` when focused.
    pub ring: Option<(Color, f32)>,
    /// Up by this much when pointed.
    pub lift: f32,
    /// Chosen: a check mark on the part.
    pub check: bool,
    /// The role's own icon, beside the label.
    pub icon: Option<Icon>,
}

impl Marks {
    pub fn new(role: Role, s: States) -> Marks {
        let on = !s.disabled;
        let ring = if on && s.focused {
            Some((role.accent(), theme::FOCUS_RING))
        } else if on && s.pointed {
            Some((theme::POINTED, theme::RING))
        } else {
            None
        };
        Marks {
            fill: if on { role.fill() } else { theme::BUTTON_OFF },
            text: if on { role.text() } else { theme::MUTED },
            edge: if s.chosen { theme::CHOSEN } else { role.edge() },
            edge_width: theme::EDGE,
            dashed: s.disabled,
            ring,
            lift: if on && s.pointed { theme::LIFT } else { 0.0 },
            check: s.chosen,
            icon: role.icon(),
        }
    }

    /// What tells the state apart without color: ring width, lift, dashes, check mark.
    pub fn shape(&self) -> (u32, u32, bool, bool) {
        let ring = self.ring.map_or(0, |(_, w)| w as u32);
        (ring, self.lift as u32, self.dashed, self.check)
    }
}

/// The node of a part placed at its design rect, over the screen.
pub fn node(r: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(r.min.x),
        top: px(r.min.y),
        width: px(r.width()),
        height: px(r.height()),
        ..default()
    }
}

/// Its colors and edge as Bevy components (the ring, dashes and check mark are drawn by the screen).
pub fn paint(m: &Marks) -> (BackgroundColor, BorderColor) {
    (BackgroundColor(m.fill), BorderColor::all(m.edge))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_state_is_told_by_more_than_color() {
        for role in Role::ALL {
            let shapes: Vec<_> = State::ALL
                .iter()
                .map(|&s| Marks::new(role, s.into()).shape())
                .collect();
            for (i, a) in shapes.iter().enumerate() {
                for b in &shapes[i + 1..] {
                    assert_ne!(a, b, "{role:?}: two states share a shape");
                }
            }
        }
    }

    #[test]
    fn disabled_takes_no_hover() {
        let s = States {
            disabled: true,
            pointed: true,
            focused: true,
            chosen: false,
        };
        let m = Marks::new(Role::Main, s);
        assert_eq!((m.ring, m.lift, m.dashed), (None, 0.0, true));
    }
}
