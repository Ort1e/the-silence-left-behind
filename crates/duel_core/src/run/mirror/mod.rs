//! Mirror Bot: plays a whole `Run` to its end alone, to race the player (`docs/design/game-design.md`, "Saved progress").
//!
//! The fights are the planner's and the choices are the sensible [`Chooser`]'s (as in `devtools runs`). Same run, same data, same limits: same result, on any machine.

mod brain;
mod trail;

pub use brain::{Brain, Choice, FightBrain};
pub use trail::TrailStep;

use super::Run;
use super::challenge::RunResult;
use crate::bot::Limits;
use crate::content::Content;
use crate::game::Game;
use crate::record::Move;

/// Bumped when the bot plays differently: results against another version don't compare.
pub const VERSION: u32 = 4;

/// Plays `run` (new, on the map) to `Won` or `Lost`, picking by its Doctrine's `c.mirror_scores`.
pub fn play(c: &Content, run: Run, limits: Limits) -> Result<(Run, RunResult), String> {
    let mut job = Job::new(run, limits);
    loop {
        if let Some(result) = job.step(c)? {
            return Ok((job.run, result));
        }
    }
}

/// `play` a step at a time, so a front end can draw between them (the web build has no threads).
pub struct Job {
    run: Run,
    brain: Brain,
    /// The fight it is in.
    fight: Option<Box<(Game, FightBrain)>>,
    /// What it did so far.
    trail: Vec<TrailStep>,
}

impl Job {
    /// `run` is new, on the map.
    pub fn new(run: Run, limits: Limits) -> Job {
        Job {
            brain: Brain::new(&run, limits),
            run,
            fight: None,
            trail: Vec::new(),
        }
    }

    /// What the bot did, once `step` gave its result.
    pub fn take_trail(&mut self) -> Vec<TrailStep> {
        std::mem::take(&mut self.trail)
    }

    /// One bot action in a fight, or one choice on the way: the result once the run is over.
    pub fn step(&mut self, c: &Content) -> Result<Option<RunResult>, String> {
        if let Some(fight) = &mut self.fight {
            let (game, brain) = &mut **fight;
            match brain.next(game) {
                Some(Move::Step) => {
                    game.step();
                }
                Some(Move::Act(i)) => {
                    let action = game.legal_actions().swap_remove(i);
                    game.apply(action)?;
                }
                None => {}
            }
            game.take_events();
            if let Some((outcome, life)) = brain.end(game) {
                let power = game.current_power().map(|p| p.id.clone());
                self.fight = None;
                self.run.remember_power(power.clone());
                self.run.finish(c, outcome, life)?;
                self.trail.push(TrailStep::fought(outcome, life, power));
            }
            return Ok(None);
        }
        if let Some(result) = RunResult::of(&self.run) {
            return Ok(Some(result));
        }
        let choice = self.brain.choose(c, &self.run)?;
        // Asked before the run enters the fight.
        let brain = match choice {
            Choice::Node(node) => Some(self.brain.fight(&self.run, node)),
            _ => None,
        };
        let game = choice.apply(c, &mut self.run)?;
        self.fight = game.zip(brain).map(Box::new);
        self.trail.push(TrailStep::Do(choice));
        Ok(None)
    }
}
