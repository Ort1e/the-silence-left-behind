//! What a click on a screen asks for.

use crate::{Speed, TextSize};
use duel_core::CardId;
use duel_core::run::NodeRef;

/// The controls of Mirror Bot's replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Watch {
    /// From the comparison of a record.
    Start,
    /// And resume.
    Pause,
    Speed,
    /// The rest of the fight at once.
    Skip,
    /// Back to the comparison.
    Stop,
}

/// The route screen, and the way to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// Mirror Bot's (`true`) or the player's.
    Of(bool),
    /// This biome of it.
    Biome(usize),
    /// What happened at this node.
    Stop(NodeRef),
    /// The fight of the stop picked: played again, or watched.
    Replay,
}

/// A click on a screen (or at the end of a fight), by area of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Go {
    /// Mirror Bot's replay.
    Watch(Watch),
    /// The route of a record.
    Route(Route),
    /// The run: its map and stops.
    Run(RunGo),
    /// What opens over a screen (`crate::nav`), and what its buttons do.
    Over(OverGo),
    /// From one screen to another, around a run.
    Nav(NavGo),
    /// The options screen.
    Set(OptionGo),
    /// What is chosen before a run or a single fight.
    Setup(SetupGo),
    /// The records of the challenges.
    Challenge(ChallengeGo),
}

/// The run: its map and stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunGo {
    Node(NodeRef),
    /// Picks or unpicks a reward slot.
    Reward(usize),
    /// Upgrade screen: picks this one.
    Upgrade(usize),
    /// Takes what is picked (reward and upgrade screens).
    Take,
    /// Chest screen: keeps the relic offered.
    TakeRelic,
    /// Chest screen: refuses the relic offered, back to the map.
    SkipRelic,
    /// The map's inventory button.
    Inventory,
    /// The map's button to the traveler's page.
    Traveler,
    /// Traveler page: picks or unpicks the stat at this place (`Stat::ALL`).
    Stat(usize),
    /// Traveler page: puts the point in the picked stat.
    PlacePoint,
    /// Traveler page: shows the Power tree.
    Tree,
    /// The Power tree: shows the run's power at this place.
    TreePower(usize),
    /// The Power tree: picks or unpicks this place (the root, then the branches).
    TreeBranch(usize),
    /// The Power tree: chooses what is picked.
    ChooseBranch,
    /// The boss's piece of gear in this slot of the offer.
    Found(usize),
    /// The traveler's page: the piece at this place (the three slots, then the bag).
    Piece(usize),
    /// Wears the picked piece, or takes it off.
    ChangeGear,
    /// Reminder: shows the bag to sell from it, or the shelves again.
    SellGear,
    /// The fight's button to pick the powers again, before the first move.
    ChangePowers,
    /// Event screen: takes a choice.
    EventChoice(usize),
    /// Rest screen: takes the life.
    Rest,
    /// Rest screen: to the card removal.
    Prepare,
    /// Picks or unpicks the card to remove or to take.
    PickCard(CardId),
    /// Removes or takes the picked card.
    TakeCard,
    /// Reminder: picks or unpicks a slot of the shelves.
    Shelf(usize),
    /// Reminder: buys what is picked.
    Buy,
    /// Reminder: shows the deck, to pick the card to remove.
    RemoveForShards,
    /// Reminder: back to the map (at Back's place: buying is the main action).
    LeaveShop,
    /// Leaves the chest, the rest site or the event.
    Leave,
    /// After a run fight.
    Continue,
    /// Menu: goes on with the saved run.
    ContinueRun,
}

/// What opens over a screen (`crate::nav`), and what its buttons do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverGo {
    /// The finished fight's board, and back to its result screen.
    Board,
    /// The run menu, open or closed.
    RunMenu,
    /// The run's deck over the screen (in place of the offer on the reward screen), or closed again.
    Deck,
    /// The journal over the screen, or closed again.
    Log,
    /// The traveler's page: from the map, or only read over another screen of the run.
    Traveler,
    /// The journal: shows this page (0 = the oldest).
    LogPage(usize),
    /// The run's relics, read over a screen of the run (the RunBar's chip).
    Relics,
    /// A card of that deck: only looked at.
    Look(CardId),
    /// The report's screen over any other, or closed again.
    Report,
    /// Report: to the clipboard, or into a file.
    CopyReport,
    SaveReport,
    /// Report: to the maintainer's server.
    SendReport,
    /// Gives the run up, asking first (`ConfirmDialog`).
    Abandon,
    /// The answers of that question.
    AbandonYes,
    AbandonNo,
    /// Options: opens this setting's choice list, or closes the list open.
    OptionsPick(OptionPick),
}

/// From one screen to another, around a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavGo {
    /// The keys, the controller and what the pointer does, opened from the options.
    Controls,
    /// How the game works, by sections.
    Guide,
    /// The help, opened on the section with this id of `help.ron` (the `?` of a question).
    GuideAt(&'static str),
    /// The help: shows this section.
    GuideSection(usize),
    /// Help: back to the contents spread.
    GuideContents,
    /// Help: close the book on its cover.
    GuideCover,
    /// The help: shows this page of the section.
    /// The help: plays the scenario of this line of the section shown, on the fight screen ("Show me").
    ShowMe(usize),
    /// The first-fight tutorial, replayed from the menu or the help.
    Tutorial,
    /// The offer: plays the tutorial, then goes on to "New run".
    PlayTutorial,
    /// Back from the card removal to the choices, from the powers to the map, or to the menu.
    Back,
    /// To the start menu: the run stays saved.
    Menu,
    /// Menu: class and seed of a new run.
    NewRun,
    /// Menu: asks before `Reset`.
    AskReset,
    /// Erases the progression.
    Reset,
    /// Analytics consent prompt: accept sending anonymous analytics.
    AnalyticsAccept,
    /// Analytics consent prompt: decline sending anonymous analytics.
    AnalyticsDecline,
    /// The options: from the menu, or the pause of a fight or of the map.
    Options,
    /// Menu: every card seen so far.
    Collection,
    /// Collection: shows this page.
    CollectionPage(usize),
    /// Collection: back to the contents spread.
    CollectionContents,
    /// Collection: close the book on its cover.
    CollectionCover,
    /// Menu: the gear found.
    Binder,
    /// Gear screen: shows this traveler's.
    BinderPage(usize),
    /// Gear screen: back to the contents spread.
    BinderContents,
    /// Gear screen: close the book on its cover.
    BinderCover,
    /// Menu: the powers and the relics, as their own book.
    Powers,
    /// Powers book: shows this page.
    PowersPage(usize),
    /// Powers book: back to the contents spread.
    PowersContents,
    /// Powers book: close the book on its cover.
    PowersCover,
    /// Gear screen: toggles this piece (index in `content.gear`) as the starting one of its slot.
    StartingPiece(usize),
    /// Collection: a power or a relic, gear screen: a piece or a set. Only read.
    Entry(usize),
    /// Menu: who made the game.
    Credits,
    /// Menu: every release's patch notes.
    Notes,
    /// Closes the game.
    Quit,
}

/// The options screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionGo {
    /// Options: do the records show Mirror Bot?
    ShowMirror(bool),
    ReducedMotion(bool),
    Colorblind(bool),
    /// Options: the size of every text.
    TextSize(TextSize),
    /// Menu and options: the other language.
    Language,
    /// Options: the volume at this percentage.
    Volume(u8),
    /// The music's level, in percent.
    MusicVolume(u8),
    /// Options: sound off, or back on.
    Mute,
    /// Options: the pace of the enemy turn.
    Speed(Speed),
    /// Options: the window fills the screen, or not.
    Fullscreen(bool),
    /// Options: anonymous balance analytics consent.
    Analytics(crate::save::AnalyticsConsent),
}

/// The options whose choice list can open (`OverGo::OptionsPick`): a setting shown as a selector,
/// not as a row of buttons. Language, the volumes and mute stay buttons of their own line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionPick {
    Motion,
    Speed,
    Window,
    TextSize,
    Palette,
    Mirror,
    Analytics,
}

/// What is chosen before a run or a single fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupGo {
    StartRun,
    /// A single fight, or the inventory's Done.
    StartFight,
    RandomSeed,
    /// The seed on screen, without a keyboard: one more digit, or one less.
    SeedDigit(u8),
    SeedErase,
    Class(usize),
    /// A difficulty level of the chosen traveler, on a new run.
    Level(u32),
    Enemy(usize),
    /// A reward card added to the starter of a single fight.
    AddCard(usize),
    /// Picks or unpicks a power of the setup or powers screen.
    Power(usize),
    /// Marks a picked power of those screens to start the fight.
    StartPower(usize),
}

/// The records of the challenges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeGo {
    /// Menu: the daily run.
    Daily,
    /// A daily run's result: copies its line.
    CopyDaily,
    /// Menu: every run recorded.
    Records,
    /// Records: the comparison of this one, in the order played.
    Record(usize),
    /// Records: shows this page.
    RecordsPage(usize),
    /// Records: asks before `ResetRecords`.
    AskResetRecords,
    ResetRecords,
}
