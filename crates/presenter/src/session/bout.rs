//! The fight in progress and what was told about it: the engine's `Game`, what it was dealt with, its record, and
//! the events not yet taken.

use super::story::{Story, Update};
use super::{Answers, Header};
use crate::view::{EventView, Table};
use duel_core::record::{FightRecord, Move};
use duel_core::run::{NodeRef, Run};
use duel_core::{Content, Game, GameEvent, Outcome, PlayerAction, Setup};

#[derive(Default)]
pub struct Bout {
    game: Option<Game>,
    /// What the current fight was started with (for "Replay seed").
    setup: Setup,
    enemy: String,
    archetype: String,
    /// The last fight shown, and everything done to it: the report replays it.
    record: Option<FightRecord>,
    /// The run as it was before the fight began: the powers can be changed until the first action.
    start: Option<(Run, NodeRef)>,
    /// What the question bar tells.
    story: Story,
    /// The turn starts of the log, oldest first: the log panel's colors.
    headers: Vec<Header>,
    events: Vec<EventView>,
}

/// The fight a session was on, set aside while a record's is shown.
pub(super) struct SetAside {
    archetype: String,
    enemy: String,
    record: Option<FightRecord>,
}

impl Bout {
    /// The engine's fight in progress; a front end reads it through `table`.
    pub fn game(&self) -> Option<&Game> {
        self.game.as_ref()
    }

    /// The fight in progress, as a front end reads it.
    pub fn table(&self) -> Option<Table<'_>> {
        self.game.as_ref().map(Table::from)
    }

    pub fn busy(&self) -> bool {
        self.game.as_ref().is_some_and(Game::busy)
    }

    /// The events since the last call, oldest first.
    pub fn take_events(&mut self) -> Vec<EventView> {
        std::mem::take(&mut self.events)
    }

    /// The turn that this log line starts, if it does.
    pub fn header(&self, line: usize) -> Option<Header> {
        self.headers.iter().copied().find(|h| h.line == line)
    }

    /// Nothing dealt yet: what the next fight is dealt with.
    pub(super) fn new(setup: Setup, enemy: String, archetype: String) -> Bout {
        Bout {
            setup,
            enemy,
            archetype,
            ..Bout::default()
        }
    }

    /// The fights to come are dealt with these.
    pub(super) fn choose(&mut self, setup: Setup, enemy: String, archetype: String) {
        self.setup = setup;
        self.enemy = enemy;
        self.archetype = archetype;
    }

    pub(super) fn set_archetype(&mut self, archetype: String) {
        self.archetype = archetype;
    }

    pub(super) fn enemy(&self) -> &str {
        &self.enemy
    }

    pub(super) fn set_enemy(&mut self, enemy: String) {
        self.enemy = enemy;
    }

    /// Deals the fight of this archetype, enemy and setup, with the record it starts.
    pub(super) fn deal(&self, content: &Content, seed: u64) -> (Result<Game, String>, FightRecord) {
        let game = duel_core::fight_with(content, &self.archetype, &self.enemy, seed, &self.setup);
        let record = FightRecord::new(&self.archetype, &self.enemy, seed, &self.setup);
        (game, record)
    }

    /// Takes a new fight, nothing told of it yet; or the error that kept it from starting.
    pub(super) fn begin(
        &mut self,
        game: Result<Game, String>,
        record: FightRecord,
    ) -> Result<(), String> {
        self.forget_told();
        match game {
            Ok(g) => {
                self.game = Some(g);
                self.record = Some(record);
                Ok(())
            }
            Err(e) => {
                self.game = None;
                Err(e)
            }
        }
    }

    /// Takes a fight to show, with no record and nothing told of it yet.
    pub(super) fn show(&mut self, game: Game) {
        self.forget_told();
        self.game = Some(game);
    }

    /// Forgets what was told of the last fight.
    fn forget_told(&mut self) {
        self.story = Story::default();
        self.headers.clear();
        self.events.clear();
    }

    /// Drops the fight in progress and what was told of it.
    pub(super) fn close(&mut self) {
        self.game = None;
        self.forget_told();
    }

    /// The fight is over with: what was told of it stays to be taken.
    pub(super) fn end_game(&mut self) {
        self.game = None;
    }

    pub(super) fn record(&self) -> Option<&FightRecord> {
        self.record.as_ref()
    }

    pub(super) fn forget_record(&mut self) {
        self.record = None;
    }

    pub(super) fn set_start(&mut self, run: Run, node: NodeRef) {
        self.start = Some((run, node));
    }

    /// The run as it was before the fight, for the console to mark too.
    pub(super) fn start_run_mut(&mut self) -> Option<&mut Run> {
        self.start.as_mut().map(|(run, _)| run)
    }

    pub(super) fn take_start(&mut self) -> Option<(Run, NodeRef)> {
        self.start.take()
    }

    /// A run fight not yet played: no move made, no outcome, and the run before it kept.
    pub(super) fn unplayed(&self) -> bool {
        let fresh = self.record.as_ref().is_some_and(|r| r.moves.is_empty());
        let open = self.game.as_ref().is_some_and(|g| g.outcome().is_none());
        fresh && open && self.start.is_some()
    }

    fn record_move(&mut self, m: Move) {
        if let Some(r) = &mut self.record {
            r.moves.push(m);
        }
    }

    /// Plays the action at `index` of `legal_actions()`. `None` without a fight; else whether it was
    /// your move to make (no window was open), and whether it could be played.
    pub(super) fn act(&mut self, index: usize) -> Option<(bool, Result<(), String>)> {
        let g = self.game.as_mut()?;
        // The turn start (your draw) is told until you act.
        self.story = Story::default();
        // Answering the enemy is not acting first: what follows isn't its answer.
        let acting = g.window().is_none();
        let played = match g.legal_actions().get(index) {
            Some(a) => g.apply(a.clone()),
            None => Err(format!("no action {index}")),
        };
        if played.is_ok() {
            self.record_move(Move::Act(index));
        }
        Some((acting, played))
    }

    /// Runs one enemy step, if there is one to run.
    pub(super) fn step(&mut self) -> bool {
        let Some(g) = self.game.as_mut().filter(|g| g.busy()) else {
            return false;
        };
        g.step();
        self.record_move(Move::Step);
        true
    }

    /// Passes the open window if the setting skips it. `None`: nothing was passed.
    pub(super) fn pass_window(&mut self, mode: Answers) -> Option<Result<(), String>> {
        let g = self.game.as_mut()?;
        let skip = g.window().is_some()
            && match mode {
                Answers::Always => false,
                Answers::WorthIt => !g.worth_answering(),
                Answers::Never => true,
            };
        let acts = g.legal_actions();
        let pass = acts.iter().position(|a| *a == PlayerAction::Pass);
        let index = pass.filter(|_| skip)?;
        let passed = g.apply(PlayerAction::Pass);
        if passed.is_ok() {
            self.record_move(Move::Act(index));
        }
        Some(passed)
    }

    /// What the engine did since the last call.
    pub(super) fn engine_events(&mut self) -> Vec<GameEvent> {
        self.game.as_mut().map_or_else(Vec::new, Game::take_events)
    }

    pub(super) fn add_header(&mut self, header: Header) {
        self.headers.push(header);
    }

    /// Adds to what `update` tells, and keeps the event for the front end.
    pub(super) fn keep_event(&mut self, event: GameEvent, update: &mut Update) {
        let Some(g) = &self.game else { return };
        let e = EventView::of(event);
        update.read(g, &e);
        self.events.push(e);
    }

    pub(super) fn story(&self) -> &Story {
        &self.story
    }

    /// What the enemy step did: what answered your last action is over.
    pub(super) fn tell_step(&mut self, update: Update) {
        self.story = Story {
            step: update.told,
            answer: Vec::new(),
            turn_start: update.turn_start,
        };
    }

    /// An enemy card answered your action.
    pub(super) fn tell_answer(&mut self, update: Update) {
        self.story.answer = update.told;
    }

    /// How the fight ended, and your life points then.
    pub(super) fn ended(&self) -> Option<(Outcome, i32)> {
        let g = self.game.as_ref()?;
        g.outcome().map(|o| (o, g.player().life_points))
    }

    /// Your power in this fight.
    pub(super) fn power(&self) -> Option<String> {
        let g = self.game.as_ref()?;
        g.current_power().map(|p| p.id.clone())
    }

    /// Sets the fight's names and record aside, for another class's.
    pub(super) fn set_aside(&mut self, archetype: String) -> SetAside {
        SetAside {
            archetype: std::mem::replace(&mut self.archetype, archetype),
            enemy: std::mem::take(&mut self.enemy),
            record: self.record.take(),
        }
    }

    pub(super) fn restore(&mut self, aside: SetAside) {
        self.archetype = aside.archetype;
        self.enemy = aside.enemy;
        self.record = aside.record;
    }
}

/// Sets a fight up as a test needs it.
#[cfg(any(test, feature = "test-support"))]
impl Bout {
    pub fn drop_game(&mut self) {
        self.game = None;
    }

    pub fn game_mut(&mut self) -> Option<&mut Game> {
        self.game.as_mut()
    }
}
