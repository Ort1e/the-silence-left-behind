//! Racing Mirror Bot: the comparison, records and their reset, the badge titles.

use crate::save::Badge;

super::keys::keys! { "Challenge";
pub enum Challenge {
    /// New run, when the saved one is recorded.
    ReplacesRecorded,
    OverTitle,
    /// The comparison's title with Mirror Bot hidden.
    YourRun,
    /// In the place of Mirror Bot's result, until it is done; then for a result it never gave.
    StillPlaying,
    BotNoResult,
    Better,
    Worse,
    Tie,
    YouWon { life: i32 },
    YouLost { floors: usize, all: usize },
    BotWon { life: i32 },
    BotLost { floors: usize, all: usize },
    NewBest,
    Streak { n: usize },
    NewBadge { title: String },
    /// Abandon in a recorded run.
    GiveUpIsLoss,
    /// The menu button of the daily run.
    Daily,
    /// The button that copies the daily run's line.
    CopyResult,
    /// The line to copy: the version, the day, the class, then the results.
    DailyResult { version: String, day: String, class: String, result: String },
    Records,
    NoRecords,
    RecordHead { class: String, seed: u64 },
    /// A record of another bot or other game data.
    NotRanked,
    ResetRecords,
    ResetTitle,
    ResetErases,
    EraseRecords,
    FirstWin,
    StreakBadge,
    Outlasted,
    /// Comparison screen: to Mirror Bot's replay.
    Watch,
    Watching,
    PauseReplay,
    ResumeReplay,
    SkipFight,
    StopWatching,
    ReplaySlow,
    ReplayNormal,
    ReplayFast,
    /// On a card Mirror Bot takes.
    BotPick,
    BotTakesNothing,
    /// Comparison screen: to the route.
    SeeRoute,
    /// The two routes: their titles, and the buttons between them.
    YourRoute,
    BotRoute,
    You,
    MirrorBot,
    PickStop,
    StopFloor { n: usize },
    FightWon,
    FightLost,
    FightLeft,
    Gained { list: String },
    Removed { list: String },
    LifeChange { from: i32, to: i32 },
    NothingChanged,
    /// Route screen: the fight of the stop picked, yours or the bot's.
    PlayAgain,
    WatchFight,
}}

impl Challenge {
    /// The title a badge gives.
    pub fn badge(b: Badge) -> Challenge {
        match b {
            Badge::FirstWin => Challenge::FirstWin,
            Badge::Streak => Challenge::StreakBadge,
            Badge::Outlasted => Challenge::Outlasted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_challenge() {
        assert!(Challenge::KEYS.iter().all(|k| k.group == "Challenge"));
    }

    #[test]
    fn badge_maps_first_win() {
        assert!(matches!(
            Challenge::badge(Badge::FirstWin),
            Challenge::FirstWin
        ));
    }

    #[test]
    fn badge_maps_streak() {
        assert!(matches!(
            Challenge::badge(Badge::Streak),
            Challenge::StreakBadge
        ));
    }

    #[test]
    fn badge_maps_outlasted() {
        assert!(matches!(
            Challenge::badge(Badge::Outlasted),
            Challenge::Outlasted
        ));
    }

    #[test]
    fn say_simple_variant() {
        let line = Challenge::OverTitle.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Challenge");
        assert_eq!(line.name, "OverTitle");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Challenge::YouWon { life: 20 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Challenge");
        assert_eq!(line.name, "YouWon");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "life");
        assert_eq!(line.values[0].1, "20");
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Challenge::YouLost { floors: 3, all: 5 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Challenge");
        assert_eq!(line.name, "YouLost");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "floors");
        assert_eq!(line.values[0].1, "3");
        assert_eq!(line.values[1].0, "all");
        assert_eq!(line.values[1].1, "5");
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Challenge::NewBadge {
            title: "Champion".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Challenge");
        assert_eq!(line.name, "NewBadge");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "title");
        assert_eq!(line.values[0].1, "Champion");
    }
}
