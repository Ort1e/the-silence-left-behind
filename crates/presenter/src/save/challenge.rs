//! Mirror Bot's part of the save (`docs/design/game-design.md`): what the saved run races against and the records.
//! Bests, streaks, ranking and badges are read from the records, never stored: only the records with the stamp of
//! this game (`Stamp::now`) count; the others stay in the history.

use duel_core::mirror::TrailStep;
use duel_core::run::challenge::{Challenge, Record, Stamp, compare};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// New fields need a default: an older save doesn't have them.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ChallengeSave {
    /// The saved run's race against Mirror Bot, if it is recorded: only beside `Save::run`.
    pub racing: Option<Challenge>,
    /// What the player did in that run, as `Save::run` stands.
    pub trail: Vec<TrailStep>,
    /// Every finished challenge, in the order played.
    pub records: Vec<Record>,
}

/// A challenge-only title: no gameplay. The words come with the screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// Did better than the bot once.
    FirstWin,
    /// Did better than the bot three times in a row with a class.
    Streak,
    /// Won a whole run while the bot lost its.
    Outlasted,
}

/// Wins in a row for `Badge::Streak`.
pub const STREAK: usize = 3;

impl ChallengeSave {
    /// The records that count against this bot on this data, with the class `archetype`, in the order played: those the
    /// bot is done with.
    pub fn current(&self, now: Stamp, archetype: &str) -> Vec<&Record> {
        self.records
            .iter()
            .filter(|r| r.stamp == now && r.archetype == archetype && r.mirror.is_some())
            .collect()
    }

    /// The current records of the class, the highest level first, then the best result (`compare`); equal ones in
    /// the order played.
    pub fn ranking(&self, now: Stamp, archetype: &str) -> Vec<&Record> {
        let mut out = self.current(now, archetype);
        out.sort_by(|a, b| {
            let level = b.start.level.cmp(&a.start.level);
            level.then_with(|| compare(b.player, a.player))
        });
        out
    }

    pub fn best(&self, now: Stamp, archetype: &str) -> Option<&Record> {
        self.ranking(now, archetype).into_iter().next()
    }

    /// Current challenges of the class won against the bot in a row, up to the last one.
    pub fn streak(&self, now: Stamp, archetype: &str) -> usize {
        self.current(now, archetype)
            .iter()
            .rev()
            .take_while(|r| r.outcome() == Some(Ordering::Greater))
            .count()
    }

    /// The badges earned against this bot on this data, any class.
    pub fn badges(&self, now: Stamp) -> Vec<Badge> {
        let counts = |r: &&Record| r.stamp == now && r.mirror.is_some();
        let current = || self.records.iter().filter(counts);
        let mut out = Vec::new();
        if current().any(|r| r.outcome() == Some(Ordering::Greater)) {
            out.push(Badge::FirstWin);
        }
        if streaks(current()).any(|n| n >= STREAK) {
            out.push(Badge::Streak);
        }
        if current().any(|r| r.player.won && r.mirror.is_some_and(|bot| !bot.won)) {
            out.push(Badge::Outlasted);
        }
        out
    }
}

/// The length of each run of wins against the bot, per class, as they come.
fn streaks<'a>(records: impl Iterator<Item = &'a Record>) -> impl Iterator<Item = usize> {
    let mut by_class: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    records.map(move |r| {
        let n = by_class.entry(r.archetype.as_str()).or_default();
        *n = if r.outcome() == Some(Ordering::Greater) {
            *n + 1
        } else {
            0
        };
        *n
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::Folder;
    use super::super::{Keeper, Progress};
    use super::*;
    use duel_core::Content;
    use duel_core::RunResult;
    use duel_core::run::Run;

    const NOW: Stamp = Stamp {
        bot: 2,
        planner: 3,
        data: 10,
        scores: 20,
    };

    fn result(won: bool, floors: usize, life: i32) -> RunResult {
        RunResult { won, floors, life }
    }

    fn record(stamp: Stamp, archetype: &str, player: RunResult, bot: RunResult) -> Record {
        Record {
            seed: 1,
            archetype: archetype.to_owned(),
            unlocks: Vec::new(),
            start: Default::default(),
            stamp,
            day: None,
            player,
            mirror: Some(bot),
            trail: Vec::new(),
            mirror_trail: Vec::new(),
        }
    }

    /// Beat the bot (`true`) or not, with `NOW` and the class "a".
    fn played(wins: &[bool]) -> ChallengeSave {
        let bot = result(false, 5, 0);
        let records = wins
            .iter()
            .map(|&w| record(NOW, "a", result(false, if w { 6 } else { 4 }, 0), bot))
            .collect();
        ChallengeSave {
            records,
            ..ChallengeSave::default()
        }
    }

    #[test]
    fn the_streak_counts_the_last_wins_in_a_row() {
        assert_eq!(played(&[]).streak(NOW, "a"), 0);
        assert_eq!(played(&[true, false, true, true]).streak(NOW, "a"), 2);
        assert_eq!(played(&[true, true, false]).streak(NOW, "a"), 0);
    }

    #[test]
    fn the_ranking_puts_the_best_first() {
        let mut s = played(&[false, true]);
        s.records.push(record(
            NOW,
            "a",
            result(true, 11, 300),
            result(true, 11, 900),
        ));
        let floors: Vec<_> = s
            .ranking(NOW, "a")
            .iter()
            .map(|r| r.player.floors)
            .collect();
        assert_eq!(floors, [11, 6, 4]);
        assert_eq!(s.best(NOW, "a").map(|r| r.player.won), Some(true));
    }

    #[test]
    fn another_bot_or_other_data_is_kept_but_does_not_count() {
        let mut s = played(&[false]);
        let won = result(true, 11, 900);
        let lost = result(false, 1, 0);
        for old in [
            Stamp { bot: 1, ..NOW },
            Stamp { planner: 2, ..NOW },
            Stamp { data: 11, ..NOW },
            Stamp { scores: 21, ..NOW },
        ] {
            s.records.push(record(old, "a", won, lost));
        }
        assert_eq!(s.records.len(), 5, "the history keeps them");
        assert_eq!(s.current(NOW, "a").len(), 1);
        assert_eq!(s.best(NOW, "a").map(|r| r.player.floors), Some(4));
        assert_eq!(s.streak(NOW, "a"), 0);
        assert!(s.badges(NOW).is_empty());
        assert_eq!(s.badges(Stamp { bot: 1, ..NOW }).len(), 2);
    }

    #[test]
    fn badges_come_from_the_records() {
        assert!(played(&[false]).badges(NOW).is_empty());
        assert_eq!(played(&[true]).badges(NOW), [Badge::FirstWin]);
        let mut s = played(&[true, true]);
        s.records
            .push(record(NOW, "b", result(false, 6, 0), result(false, 5, 0)));
        assert_eq!(s.badges(NOW), [Badge::FirstWin], "a streak is of one class");
        s.records
            .push(record(NOW, "a", result(true, 11, 5), result(false, 9, 0)));
        assert_eq!(
            s.badges(NOW),
            [Badge::FirstWin, Badge::Streak, Badge::Outlasted]
        );
    }

    #[test]
    fn a_race_and_the_records_are_written_and_read_back() {
        let c = Content::load_default().expect("data loads");
        let dir = Folder::new("challenge");
        let mut k = Keeper::open(dir.store());
        assert!(!k.holds_records());
        k.save
            .challenge
            .records
            .push(record(NOW, "a", result(true, 11, 7), result(false, 2, 0)));
        let run = Run::new(&c, "dirgewrought", 5).expect("a run");
        k.save.run = run.save();
        k.save.challenge.racing = Some(Challenge {
            seed: 5,
            archetype: "dirgewrought".to_owned(),
            unlocks: Vec::new(),
            start: Default::default(),
            stamp: Stamp::now(&c),
            day: None,
            mirror: Some(result(false, 3, 0)),
            mirror_trail: Vec::new(),
        });
        k.write();
        let back = Keeper::open(dir.store());
        assert!(back.notice.is_none(), "{:?}", back.notice);
        assert_eq!(back.save.challenge.records, k.save.challenge.records);
        assert_eq!(back.save.challenge.racing, k.save.challenge.racing);
        let saved = back.save.run.expect("the run");
        assert!(saved.restore(&c).is_ok());
    }

    #[test]
    fn an_older_save_has_no_challenge() {
        let dir = Folder::new("no-challenge");
        dir.put("(version: 2, progress: (revealed: [\"a\"]))");
        let k = Keeper::open(dir.store());
        assert!(k.notice.is_none() && !k.holds_records());
    }

    #[test]
    fn an_unreadable_run_keeps_the_records() {
        let dir = Folder::new("bad-challenge");
        dir.put(concat!(
            "(version: 2, progress: (), run: Some((seed: 3)), challenge: (racing: Some((seed: 4)), records: [(seed: 1, ",
            "archetype: \"a\", unlocks: [], stamp: (bot: 2, data: 10, scores: 20), ",
            "player: (won: true, floors: 11, life: 7), mirror: Some((won: false, floors: 2, life: 0)))]))"
        ));
        let k = Keeper::open(dir.store());
        assert!(k.notice.is_some() && k.save.run.is_none() && k.save.challenge.racing.is_none());
        assert_eq!(k.save.challenge.records.len(), 1);
    }

    #[test]
    fn the_two_resets_keep_each_others_part() {
        let c = Content::load_default().expect("data loads");
        let dir = Folder::new("resets");
        let mut k = Keeper::open(dir.store());
        k.save.progress.revealed.insert("a".to_owned());
        k.save.run = Run::new(&c, "dirgewrought", 1).expect("a run").save();
        k.save.challenge = played(&[true]);
        k.write();
        k.reset_records();
        let mut back = Keeper::open(dir.store());
        assert!(!back.holds_records());
        assert!(back.save.run.is_some() && back.save.progress.revealed.contains("a"));
        back.save.challenge = played(&[true]);
        back.reset();
        let back = Keeper::open(dir.store());
        assert_eq!(back.save.progress, Progress::default());
        assert!(back.save.run.is_none());
        assert_eq!(back.save.challenge.records.len(), 1);
    }
}
