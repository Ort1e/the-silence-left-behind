//! The ConfirmDialog: in the middle of a dimmed screen, two buttons: Cancel (left, focused first) and
//! the action. Esc is Cancel. Abandon and resets use the danger role.

use crate::layout::confirm_dialog::Answer;
use crate::look::button::Role;
use crate::look::part::State;

/// A question asked before an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConfirmDialog {
    /// The action can't be undone (Abandon, a reset).
    pub danger: bool,
    pub focus: Answer,
}

impl ConfirmDialog {
    pub fn new(danger: bool) -> ConfirmDialog {
        ConfirmDialog {
            danger,
            focus: Answer::Cancel,
        }
    }

    pub fn role(self, a: Answer) -> Role {
        match a {
            Answer::Cancel => Role::Secondary,
            Answer::Action if self.danger => Role::Danger,
            Answer::Action => Role::Main,
        }
    }

    pub fn state(self, a: Answer) -> State {
        if a == self.focus {
            State::Focused
        } else {
            State::Normal
        }
    }

    /// Enter takes the focused button.
    pub fn enter(self) -> Answer {
        self.focus
    }

    /// Esc always cancels.
    pub fn escape(self) -> Answer {
        Answer::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_comes_first_and_on_escape() {
        let d = ConfirmDialog::new(true);
        assert_eq!((d.enter(), d.escape()), (Answer::Cancel, Answer::Cancel));
        assert_eq!(d.state(Answer::Cancel), State::Focused);
        assert_eq!(d.role(Answer::Action), Role::Danger);
        assert_eq!(ConfirmDialog::new(false).role(Answer::Action), Role::Main);
    }
}
