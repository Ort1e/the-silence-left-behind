//! Mirror Bot's screens: the records, the comparison of one, and the words of its replay.

use crate::Session;
use crate::save::Badge;
use crate::text::{Challenge, Menu, Notes, Route};
use duel_core::run::challenge::{Record, Stamp};
use std::cmp::Ordering;

/// A record in the list.
pub struct RecordRow {
    /// Its place in the order played.
    pub index: usize,
    /// Class, seed, and who did better.
    pub head: String,
    /// Each side's result.
    pub results: String,
    /// The record was played on other data.
    pub not_ranked: Option<String>,
}

pub struct RecordsView {
    pub title: String,
    /// The line shown when there is no record.
    pub empty: Option<String>,
    /// The records of the page shown, newest first.
    pub rows: Vec<RecordRow>,
    /// The button that erases them, if there are any.
    pub reset: Option<String>,
    /// The page shown, from 0, and how many there are.
    pub at: usize,
    pub all: usize,
    pub page: String,
    pub previous: String,
    pub next: String,
}

impl RecordsView {
    /// A page holds `per` records.
    pub fn of(s: &Session, per: usize) -> RecordsView {
        let records = &s.keeper.save.challenge.records;
        let all = records.len().div_ceil(per).max(1);
        let at = s.pages.records_page().min(all - 1);
        let now = Stamp::now(&s.content);
        let row = |(index, record): (usize, &Record)| {
            let mut head = vec![s.record_head(record)];
            head.extend(s.verdict(record));
            let old = record.stamp != now && s.shows_mirror();
            RecordRow {
                index,
                head: head.join("  ·  "),
                results: s.result_lines(record).join("  ·  "),
                not_ranked: old.then(|| s.say(Challenge::NotRanked)),
            }
        };
        let newest = records.iter().enumerate().rev();
        RecordsView {
            title: s.say(Challenge::Records),
            empty: records.is_empty().then(|| s.say(Challenge::NoRecords)),
            rows: newest.skip(at * per).take(per).map(row).collect(),
            reset: (!records.is_empty()).then(|| s.say(Challenge::ResetRecords)),
            at,
            all,
            page: s.say(Notes::Page { n: at + 1, all }),
            previous: s.say(Notes::Previous),
            next: s.say(Notes::Next),
        }
    }
}

/// The question before the records are erased.
pub struct ResetRecordsView {
    pub title: String,
    pub lines: [String; 2],
    pub cancel: String,
    pub erase: String,
}

impl ResetRecordsView {
    pub fn of(s: &Session) -> ResetRecordsView {
        ResetRecordsView {
            title: s.say(Challenge::ResetTitle),
            lines: [s.say(Challenge::ResetErases), s.say(Menu::ResetFinal)],
            cancel: s.say(Menu::Cancel),
            erase: s.say(Challenge::EraseRecords),
        }
    }
}

/// A record opened: the player's result beside Mirror Bot's.
pub struct ChallengeOverView {
    pub title: String,
    /// How the player did against the bot; `None`: not known.
    pub outcome: Option<Ordering>,
    pub verdict: Option<String>,
    /// Each side's result.
    pub results: Vec<String>,
    /// What this challenge earned: a new best, a streak, badges.
    pub earned: Vec<String>,
    /// The button that watches the bot's run, if it can be.
    pub watch: Option<String>,
    /// The side whose route can be shown (the bot's?), and the button's words.
    pub route: Option<(bool, String)>,
    pub back: String,
    /// A daily run: its line to copy, and the button that copies it.
    pub daily: Option<(String, String)>,
}

impl ChallengeOverView {
    pub fn of(s: &Session, version: &str) -> Option<ChallengeOverView> {
        let over = s.flow.challenge_over()?;
        let say = |m: Challenge| s.say(m);
        let mut earned = Vec::new();
        if over.best {
            earned.push(say(Challenge::NewBest));
        }
        if over.streak > 1 {
            earned.push(say(Challenge::Streak { n: over.streak }));
        }
        let badge = |&badge: &Badge| {
            let title = say(Challenge::badge(badge));
            say(Challenge::NewBadge { title })
        };
        earned.extend(over.new_badges.iter().map(badge));
        // Yours first; the bot's alone if yours was not kept.
        let side = !s.has_route(false);
        Some(ChallengeOverView {
            title: say(match s.shows_mirror() {
                true => Challenge::OverTitle,
                false => Challenge::YourRun,
            }),
            outcome: over.record.outcome(),
            verdict: s.verdict(&over.record),
            results: s.result_lines(&over.record),
            earned,
            watch: s.can_watch().then(|| say(Challenge::Watch)),
            route: s.has_route(side).then(|| (side, say(Challenge::SeeRoute))),
            back: s.say(Route::Back),
            daily: s
                .daily_line(&over.record, version)
                .map(|line| (line, say(Challenge::CopyResult))),
        })
    }
}

/// The words of a replay's controls, and whether the bot's pick is marked.
pub struct WatchView {
    pub pick_shown: bool,
    pub bot_pick: String,
    pub watching: String,
    pub pause: String,
    pub resume: String,
    pub slow: String,
    pub normal: String,
    pub fast: String,
    pub skip: String,
    pub stop: String,
}

impl WatchView {
    pub fn of(s: &Session) -> WatchView {
        let say = |m: Challenge| s.say(m);
        WatchView {
            pick_shown: s.mirror.watch_pick_shown(),
            bot_pick: say(Challenge::BotPick),
            watching: say(Challenge::Watching),
            pause: say(Challenge::PauseReplay),
            resume: say(Challenge::ResumeReplay),
            slow: say(Challenge::ReplaySlow),
            normal: say(Challenge::ReplayNormal),
            fast: say(Challenge::ReplayFast),
            skip: say(Challenge::SkipFight),
            stop: say(Challenge::StopWatching),
        }
    }
}
