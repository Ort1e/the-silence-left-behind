//! The message line: one error (icon and text) or hint, cleared by the next input. Where it is:
//! `layout/message.rs`.

use crate::look::theme;
use bevy::color::Color;
use presenter::Icon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Error,
    Hint,
}

impl Kind {
    /// An error is told by its icon, not only by its color.
    pub fn icon(self) -> Option<Icon> {
        match self {
            Kind::Error => Some(Icon::HazardSign),
            Kind::Hint => None,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Kind::Error => theme::error(),
            Kind::Hint => theme::MUTED,
        }
    }
}

/// The line shown, if any.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Message(Option<(Kind, String)>);

impl Message {
    pub fn show(&mut self, kind: Kind, text: impl Into<String>) {
        self.0 = Some((kind, text.into()));
    }

    /// Any input clears it.
    pub fn on_input(&mut self) {
        self.0 = None;
    }

    pub fn shown(&self) -> Option<(Kind, &str)> {
        self.0.as_ref().map(|(k, t)| (*k, t.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_input_clears_it() {
        let mut m = Message::default();
        m.show(Kind::Error, "x");
        assert_eq!(m.shown(), Some((Kind::Error, "x")));
        assert!(Kind::Error.icon().is_some());
        m.on_input();
        assert_eq!(m.shown(), None);
    }
}
