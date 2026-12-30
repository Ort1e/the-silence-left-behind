//! Gear: the pieces, on the traveler's page, after a boss and at the Reminder.

super::keys::keys! { "Gear";
pub enum Gear {
    Tool,
    Garb,
    Token,
    Empty,
    Bag,
    /// One stat of a piece: `+1 Vigor`.
    Points { n: String, stat: String },
    SetLowest { n: i32 },
    SetSteps { first: u32, second: u32 },
    Set { name: String, two: String, three: String },
    /// The boss's pieces: what to do, and the button.
    FoundHint,
    StartHint,
    /// The heading of a binder's sets.
    Sets,
    Tempered,
    Foil,
    /// On a piece offered that the binder didn't hold when the run began.
    NewInBinder,
    /// Under a piece offered: what its slot holds.
    Worn { name: String, stats: String },
    WornNone,
    Take { name: String },
    TakeNone,
    /// On the traveler's page.
    Wear { name: String },
    TakeOff { name: String },
    Change { stat: String, from: i32, to: i32 },
    NoChange,
    NoLifeLeft,
    /// At the Reminder.
    Sell { name: String, price: u32 },
    SellTag { price: u32 },
    /// The button that shows the bag, and the one back.
    SellGear,
    Shelves,
    /// A piece's slot and stats.
    About { slot: String, stats: String },
    /// A piece with what it gives, when picked.
    Line { name: String, text: String },
}}
