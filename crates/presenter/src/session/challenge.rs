//! Racing Mirror Bot (`docs/design/game-design.md`): the bot plays every run beside the player (`racer.rs`), and its
//! end adds a record. The records and their comparison, the bot's part shown only if the options say so.

use super::{Screen, Session};
use crate::save::{Badge, ChallengeSave};
use crate::text::Challenge as Text;
use duel_core::run::challenge::{Record, RunResult, Stamp};
use std::cmp::Ordering;

/// A record opened: the comparison screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengeOver {
    pub record: Record,
    /// The badges this challenge earned (none of them earned before).
    pub new_badges: Vec<Badge>,
    /// Was it then the best result of the class?
    pub best: bool,
    /// Challenges of the class won against the bot in a row, this one included.
    pub streak: usize,
}

impl Session {
    /// Is the saved run one that goes in the records?
    pub fn saved_race(&self) -> bool {
        self.keeper.save.challenge.racing.is_some()
    }

    /// The run ended with `player`: its record and its analytics (`outcome`), once. A cheated run has neither.
    pub(super) fn record_race(&mut self, player: RunResult, outcome: &'static str) {
        let Some((challenge, trail)) = self.flow.take_race() else {
            return;
        };
        let save = &mut self.keeper.save.challenge;
        save.racing = None;
        save.trail.clear();
        if let Some(run) = self.flow.run().filter(|r| !r.cheated).cloned() {
            save.records.push(challenge.finish(player, trail));
            self.emit_analytics(&run, outcome);
        }
        self.keeper.write();
    }

    /// A recorded run about to be replaced is given up: a loss at its floors.
    pub(super) fn give_up_saved_race(&mut self) {
        let Some(racing) = self.keeper.save.challenge.racing.take() else {
            return;
        };
        let trail = std::mem::take(&mut self.keeper.save.challenge.trail);
        let saved = self.keeper.save.run.as_ref();
        let run = saved.and_then(|r| r.restore(&self.content).ok());
        if let Some(run) = run.filter(|r| !r.cheated) {
            let record = racing.finish(RunResult::lost(&run), trail);
            self.keeper.save.challenge.records.push(record);
            self.emit_analytics(&run, "abandoned");
        }
    }

    /// The history of the challenges, from its first page (the newest).
    pub fn open_records(&mut self) {
        self.pages.show_records_page(0);
        self.screen = Screen::ChallengeRecords;
    }

    /// The comparison of the record `i`, in the order played.
    pub fn open_record(&mut self, i: usize) {
        let records = &self.keeper.save.challenge.records;
        let Some(record) = records.get(i).cloned() else {
            return;
        };
        let now = Stamp::now(&self.content);
        let mut over = ChallengeOver {
            record,
            new_badges: Vec::new(),
            best: false,
            streak: 0,
        };
        // What it earned when it was played: the records up to it.
        if over.record.stamp == now && over.record.mirror.is_some() {
            let then = |n: usize| ChallengeSave {
                records: records[..n].to_vec(),
                ..ChallengeSave::default()
            };
            let (before, save) = (then(i).badges(now), then(i + 1));
            let class = over.record.archetype.as_str();
            let last = save.records.last();
            let best = save.best(now, class).zip(last);
            over.best = best.is_some_and(|(b, l)| std::ptr::eq(b, l));
            if self.shows_mirror() {
                over.streak = save.streak(now, class);
                over.new_badges = save.badges(now);
                over.new_badges.retain(|b| !before.contains(b));
            }
        }
        self.flow.open_record(over);
        self.screen = Screen::ChallengeOver;
    }

    /// The comparison open reads its record again: Mirror Bot's result came.
    pub(super) fn refresh_record(&mut self) {
        if self.screen != Screen::ChallengeOver {
            return;
        }
        let Some(over) = self.flow.challenge_over() else {
            return;
        };
        let (what, player) = (over.record.challenge(), over.record.player);
        let records = &self.keeper.save.challenge.records;
        let same = |r: &Record| r.challenge() == what && r.player == player;
        if let Some(i) = records.iter().rposition(same) {
            self.open_record(i);
        }
    }

    /// Do the records show Mirror Bot (the options)?
    pub fn shows_mirror(&self) -> bool {
        self.settings().show_mirror
    }

    /// From the comparison back to the records, on the page it was opened from.
    pub fn close_record(&mut self) {
        self.flow.close_record();
        self.screen = Screen::ChallengeRecords;
    }

    /// Asks before the challenge history is erased.
    pub fn ask_challenge_reset(&mut self) {
        self.screen = Screen::ResetChallenge;
    }

    /// Is there a record to erase, and may it be?
    pub fn can_reset_challenge(&self) -> bool {
        self.keeper.can_write() && self.keeper.holds_records()
    }

    /// Erases the records, nothing else.
    pub fn reset_challenge(&mut self) {
        if self.can_reset_challenge() {
            self.keeper.reset_records();
            self.open_records();
        }
    }

    /// A record's class and seed.
    pub fn record_head(&self, record: &Record) -> String {
        let class = self.voice().archetype_of(&record.archetype);
        let seed = record.seed;
        self.say(Text::RecordHead { class, seed })
    }

    /// Who did better: nothing while the bot is hidden or still playing.
    pub fn verdict(&self, record: &Record) -> Option<String> {
        let outcome = record.outcome().filter(|_| self.shows_mirror())?;
        Some(self.say(match outcome {
            Ordering::Greater => Text::Better,
            Ordering::Less => Text::Worse,
            Ordering::Equal => Text::Tie,
        }))
    }

    /// The line of a daily run to copy (the version, the day, the class, the results), `None` for any other run.
    pub fn daily_line(&self, record: &Record, version: &str) -> Option<String> {
        let day = record.day.clone()?;
        let class = self.voice().archetype_of(&record.archetype);
        let result = self.result_lines(record).join(" / ");
        let version = version.to_owned();
        Some(self.say(Text::DailyResult {
            version,
            day,
            class,
            result,
        }))
    }

    /// The player's result, then Mirror Bot's if it is shown.
    pub fn result_lines(&self, record: &Record) -> Vec<String> {
        // Every floor of every biome, the boss's included.
        let all = self.content.biomes.len() * (self.content.rules.map.floors + 1);
        let you = record.player;
        let mut lines = vec![self.say(if you.won {
            Text::YouWon { life: you.life }
        } else {
            let floors = you.floors;
            Text::YouLost { floors, all }
        })];
        if self.shows_mirror() {
            lines.push(self.say(match record.mirror {
                Some(bot) if bot.won => Text::BotWon { life: bot.life },
                Some(bot) => {
                    let floors = bot.floors;
                    Text::BotLost { floors, all }
                }
                None if record.stamp == Stamp::now(&self.content) => Text::StillPlaying,
                None => Text::BotNoResult,
            }));
        }
        lines
    }
}

#[cfg(test)]
impl Session {
    /// Waits for Mirror Bot to have played everything.
    pub(crate) fn finish_mirror(&mut self) {
        while self.mirror_busy() {
            let _ = self.mirror_wait();
        }
    }
}
