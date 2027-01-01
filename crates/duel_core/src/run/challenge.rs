//! Racing Mirror Bot: how two runs of the same seed are compared (`docs/design/game-design.md`, "Saved progress").

use std::cmp::Ordering;

use super::action::TrailStep;
use super::daily::Day;
use super::mirror;
use super::{Run, RunState, Start, Unlock};
use crate::bot::{self, Limits};
use crate::content::Content;
use serde::{Deserialize, Serialize};

/// How a run ended, as the comparison reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    pub won: bool,
    /// Floors of the whole run cleared (the floor of the loss if lost).
    pub floors: usize,
    /// Life points the run ends with (0 if lost).
    pub life: i32,
}

impl RunResult {
    /// The result of a run that is over; `None` while it is still going.
    pub fn of(run: &Run) -> Option<RunResult> {
        match run.state {
            RunState::Won => Some(RunResult {
                won: true,
                floors: run.run_floors_cleared(),
                life: run.start_life,
            }),
            RunState::Lost => Some(RunResult::lost(run)),
            _ => None,
        }
    }

    /// The run lost where it is: a fight just lost (its state is still `Fight`), or the run given up.
    pub fn lost(run: &Run) -> RunResult {
        RunResult {
            won: false,
            floors: run.run_floors_cleared(),
            life: 0,
        }
    }
}

/// The player's result against the bot's: `Greater` when the player did better. A win beats any loss, then more floors
/// reached, then more life left; equal on all three is a tie.
pub fn compare(player: RunResult, bot: RunResult) -> Ordering {
    (player.won, player.floors, player.life).cmp(&(bot.won, bot.floors, bot.life))
}

/// What a result was played against: results with another stamp don't compare (`docs/design/game-design.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {
    /// `mirror::VERSION`.
    pub bot: u32,
    /// `bot::VERSION`: the planner Mirror Bot plays with.
    #[serde(default)]
    pub planner: u32,
    /// `Content::data_hash`.
    pub data: u64,
    /// `Content::scores_hash`.
    pub scores: u64,
}

impl Stamp {
    /// The stamp of this game: this bot on this data.
    pub fn now(c: &Content) -> Stamp {
        Stamp {
            bot: mirror::VERSION,
            planner: bot::VERSION,
            data: c.data_hash,
            scores: c.scores_hash,
        }
    }
}

/// A run raced against Mirror Bot, not over yet: what both start with, and the bot's result once it has played it
/// (hidden until the player's run ends).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Challenge {
    pub seed: u64,
    pub archetype: String,
    /// The unlocks both runs started with.
    pub unlocks: Vec<Unlock>,
    /// The binder and level both runs started with.
    #[serde(default)]
    pub start: Start,
    pub stamp: Stamp,
    /// The day of the daily run (`Day::label`), `None` for any other run.
    #[serde(default)]
    pub day: Option<String>,
    /// `None` until Mirror Bot is done.
    #[serde(default)]
    pub mirror: Option<RunResult>,
    /// What the bot did, with `mirror`.
    #[serde(default)]
    pub mirror_trail: Vec<TrailStep>,
}

/// A finished challenge, kept in the challenge history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub seed: u64,
    pub archetype: String,
    pub unlocks: Vec<Unlock>,
    #[serde(default)]
    pub start: Start,
    pub stamp: Stamp,
    /// The day of the daily run, `None` for any other run.
    #[serde(default)]
    pub day: Option<String>,
    pub player: RunResult,
    /// `None` if the run ended before Mirror Bot was done: it is played again.
    #[serde(default)]
    pub mirror: Option<RunResult>,
    /// What the player did, and the bot (with `mirror`).
    #[serde(default)]
    pub trail: Vec<TrailStep>,
    #[serde(default)]
    pub mirror_trail: Vec<TrailStep>,
}

impl Challenge {
    /// The player's run, and the challenge it is raced in: Mirror Bot plays it apart (`job`).
    pub fn new(
        c: &Content,
        archetype: &str,
        seed: u64,
        unlocks: &[Unlock],
        start: Start,
    ) -> Result<(Challenge, Run), String> {
        let mut run = Run::new_with(c, archetype, seed, unlocks)?;
        run.begin_with(c, &start);
        let challenge = Challenge {
            seed,
            archetype: archetype.to_owned(),
            unlocks: unlocks.to_vec(),
            start,
            stamp: Stamp::now(c),
            day: None,
            mirror: None,
            mirror_trail: Vec::new(),
        };
        Ok((challenge, run))
    }

    /// The run of `day`, the same for everyone: its seed, its class, no unlock, three pieces and level 0.
    pub fn daily(c: &Content, day: &Day) -> Result<(Challenge, Run), String> {
        let class = day.class(c).ok_or("no class for the daily run")?;
        let start = day.start(c, &class);
        let (mut challenge, run) = Challenge::new(c, &class, day.seed(), &day.unlocks(c), start)?;
        challenge.day = Some(day.label());
        Ok((challenge, run))
    }

    /// Mirror Bot's run of this challenge, to play. The game passes `Limits::default()`; tests pass smaller ones.
    pub fn job(&self, c: &Content, limits: Limits) -> Result<mirror::Job, String> {
        let mut run = Run::of_any_class(c, &self.archetype, self.seed, &self.unlocks)?;
        run.begin_with(c, &self.start);
        Ok(mirror::Job::new(run, limits))
    }

    /// The record of the challenge once the player's run ended with `player`, having done `trail`.
    pub fn finish(&self, player: RunResult, trail: Vec<TrailStep>) -> Record {
        Record {
            seed: self.seed,
            archetype: self.archetype.clone(),
            unlocks: self.unlocks.clone(),
            start: self.start.clone(),
            stamp: self.stamp,
            day: self.day.clone(),
            player,
            mirror: self.mirror,
            trail,
            mirror_trail: self.mirror_trail.clone(),
        }
    }
}

impl Record {
    /// What was raced, without a result: the same for the run and for its record.
    pub fn challenge(&self) -> Challenge {
        Challenge {
            seed: self.seed,
            archetype: self.archetype.clone(),
            unlocks: self.unlocks.clone(),
            start: self.start.clone(),
            stamp: self.stamp,
            day: self.day.clone(),
            mirror: None,
            mirror_trail: Vec::new(),
        }
    }

    /// The player's result against the bot's (`compare`), once there is one.
    pub fn outcome(&self) -> Option<Ordering> {
        self.mirror.map(|bot| compare(self.player, bot))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(won: bool, floors: usize, life: i32) -> RunResult {
        RunResult { won, floors, life }
    }

    #[test]
    fn a_win_beats_a_loss_then_floors_then_life() {
        assert_eq!(
            compare(r(true, 11, 100), r(false, 10, 900)),
            Ordering::Greater
        );
        assert_eq!(compare(r(false, 5, 0), r(false, 6, 0)), Ordering::Less);
        assert_eq!(
            compare(r(true, 11, 900), r(true, 11, 800)),
            Ordering::Greater
        );
        assert_eq!(compare(r(true, 11, 800), r(true, 11, 800)), Ordering::Equal);
    }
}
