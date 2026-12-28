//! What the player can touch and press, and the piles and rows it names. Shared by the state, the stage
//! and the layout.

use presenter::Zone;
use presenter::intent::Button;
pub use presenter::intent::{
    ChallengeGo, Go, NavGo, OptionGo, OptionPick, OverGo, Pile, Route, RunGo, SetupGo, Watch,
};
use presenter::view::Table;
use presenter::{CardId, Who};
use presenter::{Item, Verb};

/// The two zone rows of a side, and its field zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Monsters,
    SpellTraps,
    Field,
}

/// Everything the pointer can touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Hand(usize),
    Field(Who, Zone),
    /// A card being played, not on the field yet.
    Played(Who, usize),
    /// A card on the shelf, in the picker, or the same card in an open drawer.
    Card(Item),
    /// A card that can only be read (the deck's).
    Look(CardId),
    Row(Who, Row),
    Life(Who),
    Pile(Pile),
    Power,
    /// One of the run's relics, only read; `Relics` all of them (a phone's one chip).
    Relic(usize),
    Relics,
    EndTurn,
    Next,
    Skip,
    Speed,
    /// When the fight stops to let you answer.
    Answers,
    Verb(Verb),
    /// A card that answers the window, from its button in the bar.
    Respond(Item),
    /// Pass, Decline.
    Answer(Button),
    Confirm,
    Cancel,
    Mute,
    NewFight,
    Replay,
    LookAtBoard,
    /// "Got it" on a tutorial step.
    TutorialRead,
    Screen(Go),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    EndTurn,
    Skip,
    Enter,
    Cancel,
    /// The run menu (a role: `input::roles`).
    Menu,
    Mute,
    Log,
    /// The run's deck, open or closed.
    Deck,
    /// The journal's page before, or after.
    Older,
    Newer,
    /// A hand card in a fight, a digit of the seed before a run.
    Digit(u8),
    Erase,
    /// Keeps the panel of what is pointed at, or lets it go.
    Read,
}

/// What a controller's button does (the D-pad and the left stick move the focus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    /// Clicks what is focused.
    Click,
    Key(Key),
}

impl Target {
    /// What a click here picks in the fight on screen.
    pub fn item(self, table: Option<Table>) -> Option<Item> {
        let g = table?;
        Some(match self {
            Target::Hand(i) => Item::Hand(g.hand_card(i)?),
            Target::Field(w, Zone::Monster(z)) => Item::Monster(w, z),
            Target::Field(w, Zone::SpellTrap(z)) => Item::SpellTrap(w, z),
            Target::Field(w, Zone::Field) => Item::Field(w),
            Target::Card(i) => i,
            Target::Power => Item::Power,
            Target::EndTurn => Item::Button(Button::EndTurn),
            Target::Answer(b) => Item::Button(b),
            _ => return None,
        })
    }
}
