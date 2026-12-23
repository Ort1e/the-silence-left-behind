//! The run's journal: what happened at each node, and each fight's log, as finished English lines
//! (DECISIONS.md, 2026-11-25: the log is an English record). Sections of a title and lines, so a change of
//! the data can't break an old journal. Kept in the save with the map save only (`record.rs`).

mod record;

pub use record::Record;

use serde::{Deserialize, Serialize};

/// About the most a journal holds, in bytes: the oldest fight logs go first.
pub const BYTES: usize = 200_000;
/// The most lines kept of one fight: its start and its end.
pub const FIGHT_LINES: usize = 600;

/// The run's journal, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub sections: Vec<Section>,
}

/// A node of the run (what it gave), or the log of a fight.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Section {
    pub title: String,
    /// A fight's log: dropped first when the journal grows too long.
    pub fight: bool,
    pub lines: Vec<String>,
}

/// A line of the journal as shown, and how it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub text: String,
    pub kind: RowKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Title,
    Line,
    /// The start of the player's turn, or of the enemy's, in a fight log.
    PlayerTurn,
    EnemyTurn,
}

/// How a run's journal ends: its last line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    Won,
    Lost,
    GivenUp,
    /// A new run was started over the saved one.
    Replaced,
    /// The saved run can't be read, or can't go on (why).
    Unreadable,
    CantGoOn(String),
}

impl End {
    pub fn line(&self) -> String {
        match self {
            End::Won => "The run is won.".to_owned(),
            End::Lost => "The run is lost.".to_owned(),
            End::GivenUp => "The run was given up.".to_owned(),
            End::Replaced => "A new run was started in its place.".to_owned(),
            End::Unreadable => "The saved run could not be read.".to_owned(),
            End::CantGoOn(why) => format!("The saved run could not go on: {why}."),
        }
    }
}

/// What replaces a fight log dropped from a long journal.
const DROPPED: &str = "(This fight's log was dropped: the journal was too long.)";

impl Journal {
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// A new section: the lines that follow go in it.
    pub fn section(&mut self, title: String) {
        self.sections.push(Section {
            title,
            fight: false,
            lines: Vec::new(),
        });
    }

    /// A line of the run, in the last section; after a fight log, in a new one: the newest stays at the bottom.
    pub fn line(&mut self, line: String) {
        match self.sections.last_mut().filter(|s| !s.fight) {
            Some(s) => s.lines.push(line),
            None => {
                let title = if self.is_empty() {
                    "Run"
                } else {
                    "After the fight"
                };
                self.section(title.to_owned());
                self.line(line);
            }
        }
    }

    /// A fight's log, its middle left out if it is too long; then the oldest logs go if the journal is.
    pub fn fight(&mut self, title: String, log: &[String]) {
        let lines = if log.len() > FIGHT_LINES {
            let half = FIGHT_LINES / 2;
            let left_out = log.len() - 2 * half;
            let mut lines = log[..half].to_vec();
            lines.push(format!("(... {left_out} lines left out ...)"));
            lines.extend_from_slice(&log[log.len() - half..]);
            lines
        } else {
            log.to_vec()
        };
        self.sections.push(Section {
            title,
            fight: true,
            lines,
        });
        self.trim();
    }

    /// Bytes of text in it.
    pub fn size(&self) -> usize {
        let section = |s: &Section| s.title.len() + s.lines.iter().map(String::len).sum::<usize>();
        self.sections.iter().map(section).sum()
    }

    /// Drops the oldest fight logs until it is short enough; the sections of the nodes stay.
    fn trim(&mut self) {
        while self.size() > BYTES {
            let oldest = self
                .sections
                .iter_mut()
                .find(|s| s.fight && s.lines != [DROPPED]);
            let Some(s) = oldest else { return };
            s.lines = vec![DROPPED.to_owned()];
        }
    }

    /// Every line, with the titles.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for s in &self.sections {
            rows.push(Row::new(s.title.clone(), RowKind::Title));
            for line in &s.lines {
                let kind = match line.strip_prefix("--- ") {
                    Some(l) if s.fight && l.starts_with("Your turn") => RowKind::PlayerTurn,
                    Some(_) if s.fight => RowKind::EnemyTurn,
                    _ => RowKind::Line,
                };
                rows.push(Row::new(line.clone(), kind));
            }
        }
        rows
    }

    /// The journal as it was at `mark`: what a fight in progress may show.
    fn upto(&self, (sections, lines): (usize, usize)) -> Journal {
        let mut j = Journal {
            sections: self.sections[..sections.min(self.sections.len())].to_vec(),
        };
        if let Some(last) = j.sections.last_mut() {
            last.lines.truncate(lines);
        }
        j
    }

    /// Where it ends now: its sections, and the lines of the last one.
    fn mark(&self) -> (usize, usize) {
        let last = self.sections.last().map_or(0, |s| s.lines.len());
        (self.sections.len(), last)
    }
}

impl Row {
    pub fn new(text: String, kind: RowKind) -> Row {
        Row { text, kind }
    }
}

/// How many pages of `per_page` rows (at least 1).
pub fn pages(rows: usize, per_page: usize) -> usize {
    rows.div_ceil(per_page.max(1)).max(1)
}

/// The rows of page `page` (0 = the oldest); past the last page, the last one.
pub fn page(rows: &[Row], per_page: usize, page: usize) -> &[Row] {
    let per_page = per_page.max(1);
    let page = page.min(pages(rows.len(), per_page) - 1);
    let start = page * per_page;
    &rows[start.min(rows.len())..(start + per_page).min(rows.len())]
}
