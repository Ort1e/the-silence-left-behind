//! What is kept between two sessions (docs/design/game-design.md, "Saved progress"). Reading and writing never
//! stop the game: what goes wrong is a `notice` to show.

mod challenge;
mod news;
mod progress;
mod settings;
mod store;
#[cfg(test)]
pub(crate) mod tests;

pub use challenge::{Badge, ChallengeSave, STREAK};
pub use settings::{AnalyticsConsent, Settings, TextSize};
pub use store::Store;

use crate::analytics::{AnalyticsRun, RunTrace, Secret};
use crate::session::Journal;
use crate::session::journal::End;
use crate::text::Notice;
use duel_core::Lang;
use duel_core::run::challenge::RunResult;
use duel_core::run::{Binder, RunSave, TrailStep, Unlock};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Goes up when an older game could not read the save any more. 2: the unlocks (a version 1 save has none).
/// 3: the Doctrines a first run opens (an older save keeps them).
pub const VERSION: u32 = 3;

/// New fields need a default: an older save doesn't have them.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Save {
    pub version: u32,
    pub progress: Progress,
    /// The language of the text; a reset keeps it.
    pub language: Lang,
    /// Sound, enemy speed, window; a reset keeps them, but asks for analytics consent again.
    pub settings: Settings,
    /// The run in progress.
    pub run: Option<RunSave>,
    /// What the run did since it was last on the map (`Session::act` keeps it, `resume` applies it). Empty
    /// when the run is on the map: the map save stands alone.
    pub since: Since,
    /// The game version whose patch notes were last shown (`news.rs`); `None` in a 1.0.0 save. A reset keeps it.
    pub seen_version: Option<String>,
    /// The journal of the run in progress, as it was on the map (`session/journal`).
    pub journal: Journal,
    /// The journal of the last run that ended, or that could not go on.
    pub last_journal: Option<Journal>,
    /// The saved run's race against Mirror Bot and the records (`challenge.rs`): the records are reset apart.
    pub challenge: ChallengeSave,
    /// Offers and fights accumulated during the saved run (`analytics`).
    pub analytics_trace: RunTrace,
    /// Finished runs' summaries waiting to be sent (`analytics`): kept until the send succeeds,
    /// so a failed send is retried on the next change of the queue or the next launch.
    pub analytics_queue: Vec<AnalyticsRun>,
    /// What the ID of the runs sent is made from (`analytics/id.rs`): there once the player accepted analytics.
    pub analytics_secret: Option<Secret>,
}

/// What lasts from run to run. New fields need a default too.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    /// Ids of the cards whose flavor text was revealed.
    pub revealed: BTreeSet<String>,
    /// What wins unlocked, in order (`duel_core::run::next_unlock`).
    pub unlocked: Vec<Unlock>,
    /// Ids of the cards and relics seen face up, for the collection (`session/seen.rs`); the starters aren't in it.
    pub seen: BTreeSet<String>,
    /// What of it was not looked at yet (`session/fresh.rs`).
    pub fresh: Fresh,
    /// The best run of each class, by archetype id.
    pub best: BTreeMap<String, RunResult>,
    /// The first-fight tutorial was finished or skipped: "New run" no longer offers it (`session/tutorial.rs`).
    pub tutorial_done: bool,
    /// Each character's gear binder and open levels, by archetype id (`duel_core::run::Binder`).
    pub binders: BTreeMap<String, Binder>,
}

/// The steps done since `Save::run` was last on the map, and what they wrote. New fields need a default too.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Since {
    /// The data hash the steps were made on; another one and they are not applied (they hold card numbers).
    pub data_hash: u64,
    /// The steps, except the going to a fight node (the map save holds the node, its end is a step).
    pub steps: Vec<TrailStep>,
    /// The journal as of the last step (`Save::journal` is the one of the map).
    pub journal: Journal,
}

/// What was found and not looked at yet. A save from before the marks has none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fresh {
    /// Ids of cards and relics.
    pub found: BTreeSet<String>,
    /// Ids of pieces of gear, by archetype id.
    pub gear: BTreeMap<String, BTreeSet<String>>,
}

impl Default for Save {
    fn default() -> Save {
        Save {
            version: VERSION,
            progress: Progress::default(),
            language: Lang::default(),
            settings: Settings::default(),
            run: None,
            since: Since::default(),
            seen_version: None,
            journal: Journal::default(),
            last_journal: None,
            challenge: ChallengeSave::default(),
            analytics_trace: RunTrace::default(),
            analytics_queue: Vec::new(),
            analytics_secret: None,
        }
    }
}

/// Read first: tells a newer save from a damaged one, whatever else is in it.
#[derive(Deserialize)]
struct Version {
    version: u32,
}

/// A save whose run can't be read.
#[derive(Deserialize)]
struct WithoutRun {
    progress: Progress,
    #[serde(default)]
    language: Lang,
    #[serde(default)]
    settings: Settings,
    #[serde(default)]
    seen_version: Option<String>,
    #[serde(default)]
    journal: Journal,
    #[serde(default)]
    last_journal: Option<Journal>,
    /// Without the race of its run: only the records.
    #[serde(default)]
    challenge: Records,
    #[serde(default)]
    analytics_queue: Vec<AnalyticsRun>,
    #[serde(default)]
    analytics_secret: Option<Secret>,
}

/// The records of a save whose runs can't be read.
#[derive(Default, Deserialize)]
struct Records {
    #[serde(default)]
    records: Vec<duel_core::run::challenge::Record>,
}

enum Read {
    Nothing,
    Good(Box<Save>),
    /// All but the run.
    NoRun(Box<WithoutRun>),
    Newer,
    Damaged,
}

fn read(text: Option<&str>) -> Read {
    let Some(text) = text else {
        return Read::Nothing;
    };
    match ron::from_str::<Version>(text) {
        Ok(v) if v.version > VERSION => Read::Newer,
        Ok(_) => match ron::from_str(text) {
            Ok(save) => Read::Good(Box::new(save)),
            Err(_) => ron::from_str::<WithoutRun>(text)
                .map_or(Read::Damaged, |s| Read::NoRun(Box::new(s))),
        },
        Err(_) => Read::Damaged,
    }
}

/// The save of this session, and where it is kept. Always usable: at worst it isn't written.
#[derive(Debug)]
pub struct Keeper {
    pub save: Save,
    /// What went wrong, for the player.
    pub notice: Option<Notice>,
    store: Store,
    /// The save there must not be overwritten.
    locked: bool,
    /// Nothing was read: no save yet, or a damaged one set aside.
    fresh: bool,
}

impl Keeper {
    pub fn open(store: Store) -> Keeper {
        let mut k = Keeper {
            save: Save::default(),
            notice: None,
            store,
            locked: false,
            fresh: false,
        };
        match k.store.read() {
            Err(e) => {
                k.locked = true;
                k.notice = Some(Notice::Unreadable { e: e.to_string() });
            }
            Ok(text) => match read(text.as_deref()) {
                Read::Nothing => k.fresh = true,
                Read::Good(save) => k.save = *save,
                Read::NoRun(kept) => {
                    k.save.progress = kept.progress;
                    k.save.language = kept.language;
                    k.save.settings = kept.settings;
                    k.save.seen_version = kept.seen_version;
                    k.save.run = None;
                    k.save.journal = kept.journal;
                    k.save.last_journal = kept.last_journal;
                    k.save.challenge.records = kept.challenge.records;
                    k.save.analytics_queue = kept.analytics_queue;
                    k.save.analytics_secret = kept.analytics_secret;
                    k.archive(&End::Unreadable);
                    k.notice = Some(Notice::RunUnreadable);
                }
                Read::Newer => {
                    k.locked = true;
                    k.notice = Some(Notice::Newer);
                }
                Read::Damaged => {
                    k.fresh = true;
                    k.set_aside(text.unwrap_or_default().as_str());
                }
            },
        }
        k.ask_analytics_again();
        k
    }

    /// Accepted up to 1.9.0, when the runs sent had no ID: the player is asked again.
    fn ask_analytics_again(&mut self) {
        let settings = &mut self.save.settings;
        if settings.analytics == AnalyticsConsent::Accepted && self.save.analytics_secret.is_none()
        {
            settings.analytics = AnalyticsConsent::Unasked;
        }
    }

    /// The saved run can't go on: it is dropped, the rest stays.
    pub fn run_lost(&mut self, why: &str) {
        self.save.run = None;
        self.save.challenge.racing = None;
        self.archive(&End::CantGoOn(why.to_owned()));
        self.notice = Some(Notice::RunLost {
            why: why.to_owned(),
        });
    }

    /// The saved run's journal becomes the last one, `end` its last line.
    pub fn archive(&mut self, end: &End) {
        let mut journal = std::mem::take(&mut self.save.journal);
        if !journal.is_empty() {
            journal.line(end.line());
            self.save.last_journal = Some(journal);
        }
    }

    /// Keeps the damaged save beside the new one.
    fn set_aside(&mut self, text: &str) {
        self.notice = Some(match self.store.set_aside(text) {
            Ok(to) => Notice::Damaged { to: to.to_string() },
            Err(e) => {
                self.locked = true;
                Notice::DamagedLocked { e: e.to_string() }
            }
        });
    }

    /// The folder for the player's reports, if the save is a file.
    pub fn reports_dir(&self) -> Option<std::path::PathBuf> {
        self.store.reports_dir()
    }

    /// False if the save there must stay as it is.
    pub fn can_write(&self) -> bool {
        !self.locked
    }

    /// Is there something `reset` would erase?
    pub fn holds_something(&self) -> bool {
        self.save.run.is_some() || self.save.progress != Progress::default()
    }

    /// Erases everything but the language, the settings except analytics consent, the version seen and the records.
    /// Not where the save must stay as it is.
    pub fn reset(&mut self) {
        if !self.locked {
            let settings = Settings {
                analytics: AnalyticsConsent::Unasked,
                ..self.save.settings
            };
            self.save = Save {
                language: self.save.language,
                settings,
                seen_version: self.save.seen_version.take(),
                challenge: ChallengeSave {
                    records: std::mem::take(&mut self.save.challenge.records),
                    ..ChallengeSave::default()
                },
                ..Save::default()
            };
            self.notice = None;
            self.write();
        }
    }

    /// Is there something `reset_records` would erase?
    pub fn holds_records(&self) -> bool {
        !self.save.challenge.records.is_empty()
    }

    /// Erases the records only. Not where the save must stay as it is.
    pub fn reset_records(&mut self) {
        if !self.locked {
            self.save.challenge.records.clear();
            self.write();
        }
    }

    pub fn write(&mut self) {
        if self.locked {
            return;
        }
        self.save.version = VERSION;
        let written = self.write_save(&self.save);
        // Again without the journals: the progress matters more (a full browser storage).
        let journals = !self.save.journal.is_empty() || self.save.last_journal.is_some();
        let written = match written {
            Err(_) if journals => self.write_save(&Save {
                journal: Journal::default(),
                last_journal: None,
                ..self.save.clone()
            }),
            w => w,
        };
        if let Err(e) = written {
            self.notice = Some(Notice::WriteFailed { e });
        }
    }

    fn write_save(&self, save: &Save) -> Result<(), String> {
        let text = ron::ser::to_string_pretty(save, ron::ser::PrettyConfig::default());
        text.map_err(|e| e.to_string())
            .and_then(|text| self.store.write(&text))
    }
}
