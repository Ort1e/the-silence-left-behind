//! The help screen, opened from the options: the keys of `input`, the controller's buttons, what the
//! pointer does.

use super::Fight;
use crate::target::{Does, Key};
use presenter::text::Help;

/// Each key the player can press, its name and what it does, in the order of the help.
pub const KEYS: [(Key, Help, Help); 13] = [
    (Key::EndTurn, Help::KeyEndTurn, Help::EndTurn),
    (Key::Skip, Help::KeySkip, Help::Skip),
    (Key::Enter, Help::KeyEnter, Help::Enter),
    (Key::Cancel, Help::KeyCancel, Help::Cancel),
    (Key::Digit(1), Help::KeyHand, Help::Hand),
    (Key::Deck, Help::KeyDeck, Help::Deck),
    (Key::Log, Help::KeyLog, Help::Log),
    (Key::Traveler, Help::KeyTraveler, Help::Traveler),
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

/// What the pointer does.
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
}
