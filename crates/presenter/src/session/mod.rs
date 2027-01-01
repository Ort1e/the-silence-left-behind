//! The game being played: setup, run, fight, and what happened in the last update. The run
//! glue is in `run/`, the choices before a run or a fight in `setup.rs`, the fight in progress in `fight.rs`.

use crate::nav::Navigation;
use crate::save::{Keeper, Store};
use crate::text::Notice;
use duel_core::record::FightRecord;
use duel_core::{Content, Game, Setup, Who};

mod analytics;
mod answers;
mod bot;
mod bout;
mod challenge;
mod changes;
mod console;
mod credits;
mod demo;
mod fight;
mod flavor;
mod flow;
mod fresh;
mod gear;
mod guide;
mod inventory;
pub mod journal;
mod menu;
mod notes;
mod pages;
mod racer;
mod report;
mod route;
mod run;
pub use run::Shelved;
mod save;
mod screen;
mod seen;
mod settings;
mod setup;
mod speed;
mod story;
mod traveler;
mod tree;
pub use tree::TreePage;
mod tutorial;
mod watch;
pub use answers::Answers;
pub use bot::MirrorBot;
pub use bout::Bout;
pub use challenge::ChallengeOver;
pub use console::{ConsoleState, Effect as ConsoleEffect};
pub use flow::RunFlow;
pub use inventory::Inventory;
pub use journal::Journal;
pub use notes::Notes;
pub use pages::{BookLocation, Pages};
pub use racer::THREADED as MIRROR_THREADED;
pub use report::{ReportMeta, report_name};
pub use route::{Leg, RouteStop, RouteView};
pub use screen::Screen;
pub use setup::{PowerChoice, SetupState, clock_seed};
pub use speed::Speed;
pub use story::told;

/// The log line that starts a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub line: usize,
    pub who: Who,
    pub turn: u32,
}

pub struct Session {
    pub content: Content,
    pub seed: u64,
    pub screen: Screen,
    pub setup: SetupState,
    /// The save; kept nowhere until `keep_in`.
    pub keeper: Keeper,
    pub error: Option<String>,
    /// The pace of the enemy turn now: the saved one when a session starts.
    pub speed: Speed,
    /// The fight in progress.
    pub bout: Bout,
    /// The run in progress.
    pub flow: RunFlow,
    /// What is open over the screen: the deck, the journal, the run menu, the options…
    pub nav: Navigation,
    /// The screens beside the game.
    pub pages: Pages,
    /// Mirror Bot.
    pub mirror: MirrorBot,
    /// The run's journal, and what it was last compared with.
    record: journal::Record,
    /// The console under the journal.
    pub console: ConsoleState,
    /// The queue's revision, bumped on every change: the front end retries a failed send
    /// on the next change, not every frame. Starts at 1 so a queue loaded from the save is sent once.
    analytics_revision: u64,
    /// The game's version (`set_game_version`), for the analytics.
    game_version: String,
    /// Tests: drawn seeds count up from this instead of following the clock.
    steady: Option<u64>,
}

impl Session {
    /// `seed: Some` starts a fight right away with the default setup; `None` opens the start menu.
    pub fn new(content: Content, seed: Option<u64>) -> Session {
        Self::build(content, seed, None, None, None)
    }

    /// Starts a fight right away: `archetype`/`enemy` default to the setup screen's first
    /// choices; `setup` comes from the command line (`client/src/arguments.rs`). The enemy turn is always stepped.
    pub fn start(
        content: Content,
        seed: u64,
        archetype: Option<String>,
        enemy: Option<String>,
        setup: Setup,
    ) -> Session {
        Self::build(content, Some(seed), archetype, enemy, Some(setup))
    }

    fn build(
        content: Content,
        seed: Option<u64>,
        archetype: Option<String>,
        enemy: Option<String>,
        fight_setup: Option<Setup>,
    ) -> Session {
        let first_seed = seed.unwrap_or_else(clock_seed);
        let setup = SetupState::new(&content, first_seed);
        let fight_setup = fight_setup.map_or_else(
            || setup.to_setup(),
            |s| Setup {
                stepping: true,
                ..s
            },
        );
        let keeper = Keeper::open(Store::None);
        let bout = Bout::new(
            fight_setup,
            enemy.unwrap_or_else(|| setup.enemy.clone()),
            archetype.unwrap_or_else(|| setup.archetype.clone()),
        );
        let mut session = Session {
            bout,
            setup,
            content,
            seed: first_seed,
            screen: if seed.is_none() {
                Screen::Menu
            } else {
                Screen::Fight
            },
            flow: RunFlow::default(),
            nav: Navigation::default(),
            pages: Pages::default(),
            mirror: MirrorBot::default(),
            error: None,
            speed: keeper.save.settings.speed,
            keeper,
            record: journal::Record::default(),
            console: ConsoleState::default(),
            analytics_revision: 1,
            game_version: String::new(),
            steady: None,
        };
        // No clock, no thread in a test: the seeds count, the bot moves when asked.
        #[cfg(test)]
        session.set_steady();
        if seed.is_some() {
            session.restart();
        }
        session
    }

    /// Starts a fight from the setup screen.
    pub fn start_from_setup(&mut self) {
        let Some(seed) = self.setup.seed() else {
            self.setup.error = Some(self.say(Notice::SeedNumber));
            return;
        };
        self.seed = seed;
        self.bout.choose(
            self.setup.to_setup(),
            self.setup.enemy.clone(),
            self.setup.archetype.clone(),
        );
        self.flow.replace_run(None);
        self.restart();
        match &self.error {
            Some(e) if self.bout.game().is_none() => self.setup.error = Some(e.clone()),
            _ => {
                self.setup.error = None;
                self.screen = Screen::Fight;
            }
        }
    }

    /// The same single fight with another seed.
    pub fn again(&mut self, seed: u64) {
        if self.flow.run().is_none() {
            self.seed = seed;
            self.restart();
        }
    }

    /// Plays the same fight again. A run fight can't be replayed: the run moves on.
    pub fn replay(&mut self) {
        if self.flow.run().is_none() {
            self.restart();
        }
    }

    /// (Re)starts the fight with the current seed and setup.
    fn restart(&mut self) {
        let (game, record) = self.bout.deal(&self.content, self.seed);
        self.show_fight(game, record);
    }

    /// Shows a new fight (or the error that kept it from starting).
    fn show_fight(&mut self, game: Result<Game, String>, record: FightRecord) {
        match self.bout.begin(game, record) {
            Ok(()) => {
                self.error = None;
                self.mark_fight();
            }
            Err(e) => self.error = Some(e),
        }
        self.read_events();
    }
}

#[cfg(test)]
mod tests;
