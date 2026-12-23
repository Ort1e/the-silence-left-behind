//! When the fight stops to let you answer: the engine opens its windows as always, the session passes the ones the
//! setting skips (a recorded `Pass`, so the report replays the fight exactly).

use super::Session;
use super::story::Update;
use serde::{Deserialize, Serialize};

/// The front end's button cycles through them; kept in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Answers {
    /// Every window the engine opens.
    #[default]
    Always,
    /// Only the windows `Game::worth_answering` keeps.
    WorthIt,
    /// None: every window is passed.
    Never,
}

impl Answers {
    pub const ALL: [Answers; 3] = [Answers::Always, Answers::WorthIt, Answers::Never];

    /// The one after it, back to the first after the last.
    pub fn next(self) -> Answers {
        let i = Answers::ALL.iter().position(|&a| a == self).unwrap_or(0);
        Answers::ALL[(i + 1) % Answers::ALL.len()]
    }
}

impl Session {
    /// Passes the open windows the setting skips, one after the other; what they let happen is added to `update`.
    pub(super) fn skip_windows(&mut self, update: &mut Update) {
        // Mirror Bot answers its own windows: the setting is the player's.
        if self.mirror.watching() || self.demoing() {
            return;
        }
        let mode = self.settings().answers;
        while let Some(passed) = self.bout.pass_window(mode) {
            if let Err(e) = passed {
                self.error = Some(e);
                return;
            }
            update.merge(self.read_events());
        }
    }
}
