#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The start menu: the game opens on it.
    Menu,
    /// Class and seed of a new run.
    NewRun,
    /// Before the first new run: play the first-fight tutorial, or not.
    TutorialOffer,
    /// A record opened: the player's result beside Mirror Bot's.
    ChallengeOver,
    /// The nodes of a record's run, yours or Mirror Bot's, and what happened at each.
    Route,
    /// Every challenge played, and its result beside the bot's.
    ChallengeRecords,
    /// Asks before the challenge records are erased.
    ResetChallenge,
    /// Asks before the progression is erased.
    ResetProgress,
    /// A single fight, set up by hand (dev builds).
    Setup,
    /// Run map: pick the next node.
    Map,
    /// The traveler's stats, from the map: where the points are placed.
    Traveler,
    /// The powers owned and equipped, and the deck: from the map, or before the first move of a fight.
    Inventory,
    Fight,
    /// Card reward after a run fight.
    Reward,
    /// A chest node: the relic found.
    Chest,
    /// A rest site: life back, or a card removed.
    Rest,
    /// An event node.
    Event,
    /// The Reminder: what memory shards buy.
    Shop,
    /// The boss is beaten: the upgrade to take.
    Upgrade,
    /// The boss is beaten: the piece of gear to take.
    Gear,
    /// The run is won or lost.
    RunOver,
    /// Sound, enemy speed, window, language. Over a fight or the map it is the pause.
    Options,
    /// Controls and pointer help, opened from Options.
    Help,
    /// How the game works, by sections: from the menu, the options and the tools.
    Guide,
    /// Every card seen so far (the others face down), the powers, the relics.
    Collection,
    /// The gear each traveler found, for good, and how tempered it is.
    Binder,
    /// The patch notes: once after an update, or every release.
    Notes,
    /// Who made the game and what it uses: one page, from the menu.
    Credits,
}

impl Screen {
    /// The map, a fight or a stop of a run under way: where a run watched moves on.
    pub fn in_run(self) -> bool {
        matches!(
            self,
            Screen::Map
                | Screen::Fight
                | Screen::Reward
                | Screen::Chest
                | Screen::Rest
                | Screen::Event
                | Screen::Shop
                | Screen::Upgrade
                | Screen::Gear
        )
    }
}
