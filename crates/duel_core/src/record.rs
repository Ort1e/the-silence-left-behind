//! What it takes to play a fight again: how it started, then each thing done to it. The front end records
//! it for the player's report; `devtools replay --report` reads it back. A fight is deterministic: the same
//! start and the same moves give the same fight, as long as the engine and the data are the same.

use crate::{Content, Game, PlayerAction, Setup, fight_with};
use serde::{Deserialize, Serialize};

/// The title of the report's section that holds the record, on one line of RON.
pub const REPLAY_SECTION: &str = "Fight replay";
/// The title of the report's section that holds the fight's log.
pub const LOG_SECTION: &str = "Fight log";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightRecord {
    pub archetype: String,
    pub enemy: String,
    pub seed: u64,
    pub setup: Setup,
    pub moves: Vec<Move>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    /// The action at this index of `legal_actions()`.
    Act(usize),
    /// One `Game::step()` of a stepped enemy turn.
    Step,
}

impl FightRecord {
    /// A fight about to start: nothing done to it yet.
    pub fn new(archetype: &str, enemy: &str, seed: u64, setup: &Setup) -> FightRecord {
        FightRecord {
            archetype: archetype.to_owned(),
            enemy: enemy.to_owned(),
            seed,
            setup: setup.clone(),
            moves: Vec::new(),
        }
    }

    /// The fight after every move. An error says which move this engine or data can't play.
    pub fn replay(&self, c: &Content) -> Result<Game, String> {
        self.replay_with(c, |_, _| {})
    }

    /// `replay`, telling `before` of each move: the game then, and the action if it is one.
    pub fn replay_with(
        &self,
        c: &Content,
        mut before: impl FnMut(&Game, Option<&PlayerAction>),
    ) -> Result<Game, String> {
        let mut g = fight_with(c, &self.archetype, &self.enemy, self.seed, &self.setup)?;
        for (i, m) in self.moves.iter().enumerate() {
            let off = |why: &str| format!("move {} of {}: {why}", i + 1, self.moves.len());
            match *m {
                Move::Act(a) => {
                    let action = g.legal_actions().get(a).cloned();
                    let action = action.ok_or_else(|| off(&format!("no action {a}")))?;
                    before(&g, Some(&action));
                    g.apply(action).map_err(|e| off(&e))?;
                }
                Move::Step if g.busy() => {
                    before(&g, None);
                    g.step();
                }
                Move::Step => return Err(off("the game has no step to run")),
            }
        }
        Ok(g)
    }

    /// The record as one line of RON.
    pub fn to_line(&self) -> Result<String, String> {
        ron::to_string(self).map_err(|e| e.to_string())
    }

    /// The record in a report's text.
    pub fn from_report(report: &str) -> Result<FightRecord, String> {
        let lines = section(report, REPLAY_SECTION)
            .ok_or_else(|| format!("no \"{REPLAY_SECTION}\" section: the report has no fight"))?;
        let line = lines.first().copied().unwrap_or_default();
        ron::from_str(line).map_err(|e| format!("the fight can't be read (cut off?): {e}"))
    }
}

/// The line that starts the report's section `title`.
pub fn heading(title: &str) -> String {
    format!("=== {title} ===")
}

/// The lines of the report's section `title`, up to the next one. A text pasted through a chat or a mail
/// may have `\r\n` ends.
pub fn section<'a>(report: &'a str, title: &str) -> Option<Vec<&'a str>> {
    let wanted = heading(title);
    let mut lines = report.lines().map(str::trim_end);
    lines.find(|l| *l == wanted)?;
    Some(lines.take_while(|l| !l.starts_with("=== ")).collect())
}
