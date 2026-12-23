//! The start menu, and the screen that says something kept the game from going on.

use crate::Session;
use crate::changelog::releases;
use crate::text::{Challenge, Menu, Notes, Report, Route};

pub struct MenuView {
    pub intro: String,
    /// The button that goes on with the saved run, if there is one.
    pub resume: Option<String>,
    pub new_run: String,
    pub daily: String,
    pub records: String,
    pub options: String,
    pub collection: String,
    pub help: String,
    pub tutorial: String,
    pub credits: String,
    pub reset: String,
    pub quit: String,
    /// What went wrong with the save.
    pub notice: Option<String>,
    /// The patch notes of `version`.
    pub notes: String,
    pub report: String,
    /// The one-time analytics consent prompt, shown when the player has not answered yet.
    pub analytics: Option<AnalyticsPrompt>,
}

/// The one-time analytics consent prompt's text.
pub struct AnalyticsPrompt {
    pub title: String,
    pub body: String,
    pub accept: String,
    pub decline: String,
}

impl MenuView {
    pub fn of(s: &Session, version: &str) -> MenuView {
        let say = |m: Menu| s.say(m);
        let resume = s.saved_run().map(|run| {
            let class = s.content.archetype(run.archetype());
            let class =
                class.map_or_else(|| run.archetype().to_owned(), |a| s.voice().archetype(a));
            let (cleared, all) = run.floors();
            say(Menu::Continue {
                class,
                cleared,
                all,
            })
        });
        let named = releases().iter().find(|r| r.version == version);
        let version = version.to_owned();
        let notes = match named.and_then(|r| s.voice().release_name(r)) {
            Some(name) => Notes::OpenNamed { version, name },
            None => Notes::Open { version },
        };
        let analytics = s.analytics_unasked().then(|| AnalyticsPrompt {
            title: say(Menu::AnalyticsTitle),
            body: say(Menu::AnalyticsBody),
            accept: say(Menu::AnalyticsAccept),
            decline: say(Menu::AnalyticsDecline),
        });
        MenuView {
            intro: say(Menu::Intro),
            resume,
            new_run: say(Menu::NewRun),
            daily: s.say(Challenge::Daily),
            records: s.say(Challenge::Records),
            options: say(Menu::Options),
            collection: say(Menu::Collection),
            help: say(Menu::Help),
            tutorial: say(Menu::Tutorial),
            credits: say(Menu::Credits),
            reset: say(Menu::ResetProgression),
            quit: say(Menu::Quit),
            notice: s.keeper.notice.clone().map(|n| s.say(n)),
            notes: s.say(notes),
            report: s.say(Report::Open),
            analytics,
        }
    }
}

pub struct ErrorView {
    pub title: String,
    pub message: String,
    pub to_menu: String,
    pub report: String,
}

impl ErrorView {
    /// `error`: what went wrong, if it was said.
    pub fn of(s: &Session, error: Option<&String>) -> ErrorView {
        ErrorView {
            title: s.say(Route::CantStart),
            message: error.cloned().unwrap_or_else(|| s.say(Route::NoFight)),
            to_menu: s.say(Route::ToMenu),
            report: s.say(Report::Open),
        }
    }
}
