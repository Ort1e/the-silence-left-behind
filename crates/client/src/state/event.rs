//! An event's clicks that show something: a choice with a roll, whose moment on screen any click or key skips.

use super::Fight;
use super::playback::Roll;
use crate::motion;
use presenter::view::{EventStopView, ScreenView};

impl Fight {
    /// Takes the choice `i`; its roll, if it has one, is shown before what follows.
    pub(super) fn choose_event(&mut self, i: usize) {
        let odds = match EventStopView::of(&self.session) {
            Some(EventStopView::Choose { mut choices, .. }) if i < choices.len() => {
                choices.swap_remove(i).odds
            }
            _ => None,
        };
        let before = ScreenView::of(&self.session).event_rolls.len();
        self.session.choose_event(i);
        let rolls = ScreenView::of(&self.session).event_rolls;
        let good = rolls.get(before).copied();
        if let (Some(odds), Some(good), false) = (odds, good, motion::reduced()) {
            self.playback.start_roll(Roll { odds, good });
        }
    }

    /// Skips the roll on screen. False if there was none.
    pub(crate) fn end_roll(&mut self) -> bool {
        let ended = self.playback.end_roll();
        if ended {
            self.touched();
        }
        ended
    }
}
