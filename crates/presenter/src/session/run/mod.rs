//! The run glue: new run → map → fight → reward (or chest, event, rest site) → map ... → boss → upgrade → the next
//! biome's map, or run over.
//! Every rule (reachable nodes, the offer, how many cards to take) comes from `duel_core::run`.

use super::{Screen, Session};
use crate::text::Notice;
use duel_core::Outcome;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::record::FightRecord;
use duel_core::run::challenge::Challenge;
use duel_core::run::daily::Day;
use duel_core::run::{NodeKind, NodeRef, Run, RunState};

impl Session {
    /// The highest difficulty level open to the class chosen.
    pub fn open_level(&self) -> u32 {
        let binder = self.keeper.save.progress.binders.get(&self.setup.archetype);
        binder.map_or(0, |b| b.level)
    }

    /// The level the next run is played at.
    pub fn level(&self) -> u32 {
        let open = self.open_level();
        self.setup.level.map_or(open, |l| l.min(open))
    }

    pub fn pick_level(&mut self, level: u32) {
        self.setup.level = Some(level.min(self.open_level()));
    }

    /// Starts a new run (class, seed and level of `setup`).
    pub fn start_run(&mut self) {
        let Some(seed) = self.setup.seed() else {
            self.setup.error = Some(self.say(Notice::SeedNumber));
            return;
        };
        let (c, class) = (&self.content, &self.setup.archetype);
        let unlocked = &self.keeper.save.progress.unlocked;
        let binder = self.keeper.save.progress.binders.get(class);
        let start = binder.map_or_else(Default::default, |b| b.start(self.level()));
        match Challenge::new(c, class, seed, unlocked, start) {
            Ok((race, run)) => self.begin_run(run, race),
            Err(e) => self.setup.error = Some(e),
        }
    }

    /// Starts the daily run of the UTC day of `time` (seconds since 1970): the same for everyone.
    pub fn start_daily(&mut self, time: u64) {
        match Challenge::daily(&self.content, &Day::of(time)) {
            Ok((race, run)) => self.begin_run(run, race),
            Err(e) => self.error = Some(e),
        }
    }

    /// A new run on the map, raced against Mirror Bot: it replaces the saved one.
    fn begin_run(&mut self, run: Run, race: Challenge) {
        self.give_up_saved_race();
        self.seed = run.seed;
        self.bout.set_archetype(run.archetype.clone());
        self.flow.begin(run, race);
        self.bout.end_game();
        self.bout.forget_record();
        self.setup.error = None;
        self.error = None;
        self.screen = self.map_screen();
        self.reset_analytics_trace();
        self.begin_journal();
        self.see_run();
        self.keep_run();
    }

    /// Map: goes to `node` and starts its fight, or opens its chest, event or rest site.
    pub fn pick_node(&mut self, node: NodeRef) {
        let before = self.before(node);
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        let visit = match run.map.node(node).map(|n| n.kind) {
            Some(NodeKind::Chest) => Some((run.open_chest(&self.content, node), Screen::Chest)),
            Some(NodeKind::Event) => Some((run.open_event(node), Screen::Event)),
            Some(NodeKind::Rest) => Some((run.open_rest(node), Screen::Rest)),
            Some(NodeKind::Reminder) => {
                Some((run.open_reminder(&self.content, node), Screen::Shop))
            }
            _ => None,
        };
        if let Some((result, screen)) = visit {
            match result {
                Ok(()) => {
                    self.error = None;
                    self.screen = screen;
                    self.see_run();
                    self.keep_gone(before);
                    self.trace(TrailStep::Do(Choice::Node(node)));
                }
                Err(e) => self.error = Some(e),
            }
            return;
        }
        self.enter_fight(node);
    }

    /// Starts the fight of `node` with the equipped powers.
    pub(super) fn enter_fight(&mut self, node: NodeRef) {
        let before = self.before(node);
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        let start = run.clone();
        // Read before `enter`, which moves the run on.
        let setup = run.fight_setup(&self.content, node, true);
        let seed = run.next_fight_seed(node);
        let game = run.enter(&self.content, node, true);
        if let Some(n) = run.map.node(node) {
            self.bout.set_enemy(n.enemy.clone());
        }
        let record = FightRecord::new(&run.archetype, self.bout.enemy(), seed, &setup);
        match game {
            Ok(g) => {
                self.keep_gone(before);
                self.trace(TrailStep::Do(Choice::Node(node)));
                self.show_fight(Ok(g), record);
                self.bout.set_start(start, node);
                self.screen = Screen::Fight;
            }
            Err(e) => {
                self.error = Some(e);
                self.screen = Screen::Map;
            }
        }
    }

    /// Does the finished fight on screen go on by itself to its result screen? A run's own fights do; a single
    /// fight, a practice one, a watched one and a demonstration wait for a button.
    pub fn ends_by_itself(&self) -> bool {
        self.screen == Screen::Fight
            && self.flow.run().is_some()
            && !self.mirror.practicing()
            && !self.mirror.watching()
            && !self.demoing()
    }

    /// End of a run fight: the reward (the upgrade after a boss), or the end of the run.
    pub fn continue_run(&mut self) {
        if let Some((outcome, life)) = self.bout.ended() {
            self.finish_run(outcome, life);
        }
    }

    /// Dev tool: the run fight is won now, with this many life points left.
    pub fn win_fight(&mut self, life: i32) {
        let Some(run) = self.flow.run().filter(|r| r.state == RunState::Fight) else {
            return;
        };
        let life = life.clamp(1, run.start_life.max(1));
        self.finish_run(Outcome::Won, life);
        // The fight isn't over: nothing of it may go on.
        self.bout.close();
    }

    pub(super) fn finish_run(&mut self, outcome: Outcome, life: i32) {
        // Practice is that one fight.
        if self.mirror.practicing() {
            self.stop_watch();
            return;
        }
        let power = self.bout.power();
        self.record_analytics_fight(outcome, life);
        let Some(run) = self.flow.run_in_progress() else {
            return;
        };
        run.remember_power(power.clone());
        if let Err(e) = run.finish(&self.content, outcome, life) {
            self.error = Some(e);
            return;
        }
        self.trace(TrailStep::fought(outcome, life, power));
        self.flow.clear_picked();
        self.show_run();
    }

    /// The run on the map: its first pieces, while they are on offer.
    pub(super) fn map_screen(&self) -> Screen {
        match self.flow.run().and_then(Run::gear_offered) {
            Some(_) => Screen::Gear,
            None => Screen::Map,
        }
    }

    /// The screen of the run's state.
    pub(super) fn show_run(&mut self) {
        self.see_run();
        let Some(run) = self.flow.run() else { return };
        self.screen = match run.state {
            RunState::Reward(_) => Screen::Reward,
            RunState::Chest(_) => Screen::Chest,
            RunState::Rest(_) => Screen::Rest,
            RunState::Event(_) => Screen::Event,
            RunState::Upgrade(_) => Screen::Upgrade,
            RunState::Gear(_) => Screen::Gear,
            RunState::Won | RunState::Lost => Screen::RunOver,
            RunState::Shop(_) => Screen::Shop,
            RunState::Map | RunState::Fight => self.map_screen(),
        };
        // Back on a map, the next biome's included: closed here, the game comes back here.
        if matches!(self.screen, Screen::Map | Screen::Gear)
            && self.flow.run().is_some_and(|r| r.state == RunState::Map)
        {
            self.keep_run();
        }
        // The bot's run, watched, ends nothing.
        if self.screen == Screen::RunOver && !self.mirror.detached() {
            self.end_run();
        }
    }
}

mod reward;
mod shop;

pub use shop::Shelved;
mod site;
