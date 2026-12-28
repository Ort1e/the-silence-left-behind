//! The help screen, opened from the options: the keys of `input`, the controller's buttons, what the
//! pointer does. And the long-press hint, shown once at the first touch in a fight.

use super::Fight;
use crate::target::{Does, Key};
use presenter::Screen;
use presenter::text::Help;

/// Each key the player can press, its name and what it does, in the order of the help.
pub const KEYS: [(Key, Help, Help); 12] = [
    (Key::EndTurn, Help::KeyEndTurn, Help::EndTurn),
    (Key::Skip, Help::KeySkip, Help::Skip),
    (Key::Enter, Help::KeyEnter, Help::Enter),
    (Key::Cancel, Help::KeyCancel, Help::Cancel),
    (Key::Digit(1), Help::KeyHand, Help::Hand),
    (Key::Deck, Help::KeyDeck, Help::Deck),
    (Key::Log, Help::KeyLog, Help::Log),
    (Key::Older, Help::KeyOlder, Help::Older),
    (Key::Newer, Help::KeyNewer, Help::Newer),
    (Key::Menu, Help::KeyMenu, Help::Menu),
    (Key::Erase, Help::KeySeed, Help::Seed),
    (Key::Read, Help::KeyRead, Help::Read),
];

/// A line of the help about the controller: what its buttons do (none for the focus's moves), their
/// names and what they do.
pub type PadLine = (&'static [Does], Help, Help);

/// The controller's buttons, in the order of the help.
pub const PAD: [PadLine; 12] = [
    (&[], Help::PadMoveName, Help::PadMove),
    (&[Does::Click], Help::PadClickName, Help::PadClick),
    (&[Does::Key(Key::Cancel)], Help::PadCancelName, Help::Cancel),
    (
        &[Does::Key(Key::EndTurn)],
        Help::PadEndTurnName,
        Help::EndTurn,
    ),
    (&[Does::Key(Key::Skip)], Help::PadSkipName, Help::Skip),
    (&[Does::Key(Key::Enter)], Help::PadEnterName, Help::Enter),
    (&[Does::Key(Key::Log)], Help::PadLogName, Help::Log),
    (
        &[Does::Key(Key::Older), Does::Key(Key::Newer)],
        Help::PadPagesName,
        Help::PadPages,
    ),
    (&[Does::Key(Key::Deck)], Help::PadDeckName, Help::Deck),
    (&[Does::Key(Key::Menu)], Help::PadMenuName, Help::PadMenu),
    (&[Does::Key(Key::Mute)], Help::PadMuteName, Help::Mute),
    (&[Does::Key(Key::Read)], Help::PadReadName, Help::Read),
];

/// What the pointer (or a finger) does.
const POINTER: [Help; 3] = [Help::Drag, Help::Point, Help::Beside];

impl Fight {
    /// The keys: their names and what they do.
    pub fn help_keys(&self) -> Vec<(String, String)> {
        let say = |h: &Help| self.session.say(h.clone());
        KEYS.iter().map(|(_, k, l)| (say(k), say(l))).collect()
    }

    /// The controller's buttons: their names and what they do.
    pub fn help_pad(&self) -> Vec<(String, String)> {
        let say = |h: &Help| self.session.say(h.clone());
        PAD.iter().map(|(_, k, l)| (say(k), say(l))).collect()
    }

    /// What the pointer does.
    pub fn help_pointer(&self) -> Vec<String> {
        POINTER
            .iter()
            .map(|h| self.session.say(h.clone()))
            .collect()
    }

    /// A finger touched the screen: the first time ever in a fight, the long-press hint shows until
    /// the next touch, and the save remembers it was shown. Nothing is redrawn for it (no `touched`): the
    /// button under the finger must stay to get its click.
    pub fn finger_touched(&mut self) {
        self.fingers = true;
        if self.touch_hint {
            self.touch_hint = false;
        } else if self.session.screen == Screen::Fight && self.session.touch_hint_due() {
            self.touch_hint = true;
            self.session.saw_touch_hint();
        }
    }

    /// The long-press hint, while it is shown: it is about the fight's cards, and covers other screens.
    pub fn touch_hint(&self) -> Option<String> {
        (self.touch_hint && self.session.screen == Screen::Fight)
            .then(|| self.session.say(Help::TouchHint))
    }
}
