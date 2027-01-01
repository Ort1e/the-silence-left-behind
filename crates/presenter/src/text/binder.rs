//! The gear screen of the start menu: what each traveler's binder keeps.

super::keys::keys! { "Binder";
pub enum Binder {
    /// The menu's button, and the title.
    Open,
    /// The heading of the book's content table, before a traveler is chosen.
    Contents,
    /// The heading of the loadout on the book's right page.
    Loadout,
    /// The mark on a piece chosen as the starting one of its slot.
    Starting,
    /// What a piece is there for, and how it is tempered.
    Hint,
    /// How to choose the starting loadout.
    StartingHint,
    /// A traveler and how many of their pieces were found.
    Tab { name: String, n: usize, all: usize },
    /// An unfound piece: a boss or the Reminder shows it.
    FromRoad,
    /// A signature piece: who wears it.
    WornBy { name: String },
    WornByStranger,
    /// A piece's number, and its slot.
    Numbered { n: usize, slot: String },
    SetFound { n: usize, all: usize },
}}
