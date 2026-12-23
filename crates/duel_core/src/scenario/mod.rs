//! The rule scenario file format (`crates/duel_core/scenarios/**/*.ron`): a board, then moves and checks, in card ids.
//! Played by the tests (`src/tests/scenarios/`) and the workshop, told in plain words by `devtools describe` (the rulebook page).
//! Everything is named by card id, never by index, so a scenario reads as the rule it checks.
//! The format is in `types.rs` (a run scenario's in `run/`); the player of a scenario in `board.rs` (its starting
//! fight), `name.rs` (legal actions named by card id) and `fight.rs` (each step through `legal_actions()` and
//! `apply()`), so the workshop can play one too.

mod board;
mod fight;
mod name;
pub mod run;
mod types;
pub mod write;

pub use board::{Zone, card, content, start, start_with};
pub use fight::{index, legal, play, play_step};
pub use name::{ids, name, normal};
pub use types::*;

/// The scenario folder of the source tree (`crates/duel_core/scenarios/`): for tests and dev tools, not a release.
pub fn dir() -> std::path::PathBuf {
    std::path::Path::new(crate::util::SOURCE).join("scenarios")
}

/// Path (without `.ron`) and text of every fight scenario, built into the program.
static EMBEDDED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/scenarios.rs"));

/// The fight scenario with this key (`battle/equal_atk`), for the help's "Show me": the one built into the program.
/// `None`: no such scenario, or it is a run's.
pub fn find(key: &str) -> Option<Scenario> {
    let (_, text) = EMBEDDED.iter().find(|(k, _)| *k == key)?;
    match Any::read(text) {
        Ok(Any::Fight(s)) => Some(*s),
        _ => None,
    }
}

/// A scenario file: a fight (`(...)`) or a run (`Run(...)`).
#[derive(Debug)]
pub enum Any {
    Fight(Box<Scenario>),
    Run(Box<run::RunScenario>),
}

impl Any {
    /// Reads a scenario file: `Run(` first (after comments and attributes) makes it a run scenario.
    pub fn read(text: &str) -> Result<Any, String> {
        let code = text
            .lines()
            .map(str::trim_start)
            .find(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with("#!"))
            .unwrap_or_default();
        if code.starts_with("Run(") || code.starts_with("Run (") {
            ron::from_str(text).map(Any::Run).map_err(|e| e.to_string())
        } else {
            ron::from_str(text)
                .map(Any::Fight)
                .map_err(|e| e.to_string())
        }
    }

    pub fn rule(&self) -> &str {
        match self {
            Any::Fight(s) => &s.rule,
            Any::Run(s) => &s.rule,
        }
    }

    pub fn doc(&self) -> &str {
        match self {
            Any::Fight(s) => &s.doc,
            Any::Run(s) => &s.doc,
        }
    }

    /// Plays it; the error says where it failed.
    pub fn check(&self, c: &crate::Content) -> Result<(), String> {
        match self {
            Any::Fight(s) => play(c, s).map(|_| ()),
            Any::Run(s) => run::play_run(c, s),
        }
    }
}
