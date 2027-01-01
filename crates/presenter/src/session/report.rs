//! The bug or feedback report: one plain text in sections, that the player sends by any medium. In English,
//! like the log. No file path goes in it (it can hold the user's name): no save notice, no folder.
//! `devtools replay --report` plays its last fight again (`duel_core::record`).

use super::{Journal, Session};
use duel_core::record::{LOG_SECTION, REPLAY_SECTION, heading};
use duel_core::run::daily::Day;
use duel_core::run::{EventStep, RestStep, Run, RunState};
use std::fmt::Write as _;

/// What only the front end knows.
#[derive(Debug, Clone)]
pub struct ReportMeta {
    /// The game's version.
    pub version: String,
    /// The system it runs on.
    pub platform: String,
    /// The game window: its size in pixels and its scale.
    pub window: String,
    /// Seconds since 1970, UTC.
    pub time: u64,
    /// What the player wrote (cut at `MESSAGE_MAX` characters).
    pub message: String,
}

/// Year, month, day, hour, minute and second (UTC) of `time`.
fn utc(time: u64) -> [u64; 6] {
    let Day {
        year, month, day, ..
    } = Day::of(time);
    let secs = time % 86_400;
    [year, month, day, secs / 3600, secs / 60 % 60, secs % 60]
}

/// The name of the file of a report made at `time`.
pub fn report_name(time: u64) -> String {
    let [y, mo, d, h, mi, s] = utc(time);
    format!("report-{y:04}-{mo:02}-{d:02}-{h:02}{mi:02}{s:02}.txt")
}

/// A report being written: sections of lines.
#[derive(Default)]
struct Page(String);

impl Page {
    fn section(&mut self, title: &str) {
        let _ = write!(self.0, "\n{}\n", heading(title));
    }

    fn line(&mut self, line: impl AsRef<str>) {
        self.0.push_str(line.as_ref());
        self.0.push('\n');
    }

    fn journal(&mut self, title: &str, journal: &Journal) {
        self.section(title);
        for s in &journal.sections {
            self.line(format!("## {}", s.title));
            for line in &s.lines {
                self.line(line);
            }
        }
    }
}

/// A swap offer: the card given up, then what is offered in its place.
fn swap(out: &str, cards: &str) -> String {
    format!("{cards} (in place of {out})")
}

/// A value on one line of RON, or why it can't be written.
fn ron_line(value: &impl serde::Serialize) -> String {
    ron::to_string(value).unwrap_or_else(|e| format!("(not written: {e})"))
}

impl Session {
    /// The report of the game as it is now.
    pub fn report(&self, meta: &ReportMeta) -> String {
        let mut p = Page::default();
        p.line("The Silence Left Behind: report");
        p.section("Message");
        let message: String = meta.message.chars().take(crate::nav::MESSAGE_MAX).collect();
        if message.trim().is_empty() {
            p.line("(Write what happened here: what you did, what you expected, what you saw.)");
        }
        for line in message.lines() {
            // A line that looks like a heading would cut the section short.
            let line = line.trim_end();
            p.line(if line.starts_with("===") {
                format!(" {line}")
            } else {
                line.to_owned()
            });
        }
        self.report_game(&mut p, meta);
        self.report_run(&mut p);
        self.report_fight(&mut p);
        p.section("End");
        p.0
    }

    fn report_game(&self, p: &mut Page, meta: &ReportMeta) {
        let save = &self.keeper.save;
        let [y, mo, d, h, mi, _] = utc(meta.time);
        p.section("Game");
        p.line(format!("Version: {}", meta.version));
        p.line(format!("Data hash: {:#x}", self.content.data_hash));
        p.line(format!("Platform: {}", meta.platform));
        p.line(format!("Window: {}", meta.window));
        p.line(format!("Date: {y:04}-{mo:02}-{d:02} {h:02}:{mi:02} UTC"));
        p.line(format!("Language: {}", self.lang().code()));
        p.line(format!("Settings: {}", ron_line(&save.settings)));
        // What is open over the screen, the top one first.
        let over: Vec<String> = self.nav.top_down().map(|o| format!("{o:?}")).collect();
        let screen = match over.as_slice() {
            [] => format!("{:?}", self.screen),
            [..] => format!("{:?}, over it: {}", self.screen, over.join(", ")),
        };
        p.line(format!("Screen: {screen}"));
        let errors = self.error.iter().chain(&self.setup.error);
        for e in errors {
            p.line(format!("Error: {e}"));
        }
        p.line(format!(
            "Progress: {} cards seen, {} flavor texts, unlocked {}",
            save.progress.seen.len(),
            save.progress.revealed.len(),
            ron_line(&save.progress.unlocked)
        ));
    }

    /// The run on screen, the saved one, and the journal of the run (or of the last one).
    fn report_run(&self, p: &mut Page) {
        if let Some(run) = self.flow.run() {
            self.report_current(p, run);
        }
        if let Some(saved) = &self.keeper.save.run {
            p.section("Saved run (RON)");
            p.line(ron_line(saved));
        }
        let saved = &self.keeper.save.journal;
        if self.flow.run().is_some() && !self.journal().is_empty() {
            p.journal("Journal", self.journal());
        } else if !saved.is_empty() {
            p.journal("Journal", saved);
        } else if let Some(last) = self.last_journal() {
            p.journal("Journal of the last run", last);
        }
    }

    fn report_current(&self, p: &mut Page, run: &Run) {
        p.section("Run");
        p.line(format!("Class: {}", run.archetype));
        p.line(format!("Run seed: {}", run.seed));
        // The state's name: what it holds are card numbers.
        let state = format!("{:?}", run.state);
        let state = state.split(['(', ' ']).next().unwrap_or_default();
        p.line(format!("State: {state}"));
        p.line(format!("Path (floor, node): {:?}", run.path));
        p.line(format!("Starting life: {}", run.start_life));
        let cards = &self.content.cards;
        let deck = run.deck(&self.content).into_iter();
        let deck: Vec<&str> = deck.map(|c| cards.get(c).id.as_str()).collect();
        p.line(format!("Deck: {}", deck.join(", ")));
        p.line(format!("Powers equipped: {}", run.equipped.join(", ")));
        p.line(format!("Powers owned: {}", run.powers.join(", ")));
        p.line(format!("Relics: {}", run.relics.join(", ")));
        if let Some(offer) = self.offered(run) {
            p.line(format!("Offer: {offer}"));
        }
    }

    /// What the screen offers, by card id (a relic's own id for a chest): the reward, the upgrades, a swap or an event's cards.
    fn offered(&self, run: &Run) -> Option<String> {
        let ids = |cards: &[usize]| {
            let ids: Vec<&str> = cards
                .iter()
                .map(|&c| self.content.cards.get(c).id.as_str())
                .collect();
            ids.join(", ")
        };
        match &run.state {
            RunState::Reward(cards) | RunState::Upgrade(cards) => Some(ids(cards)),
            RunState::Chest(relic) => relic.clone(),
            RunState::Rest(RestStep::Offer { out, cards }) => {
                Some(swap(&ids(&[*out]), &ids(cards)))
            }
            RunState::Event(e) => match &e.step {
                EventStep::Staple(cards) | EventStep::Rare(cards) => Some(ids(cards)),
                EventStep::SwapOffer { out, cards } => Some(swap(&ids(&[*out]), &ids(cards))),
                _ => None,
            },
            _ => None,
        }
    }

    /// The fight on screen, or the last one of this run.
    fn report_fight(&self, p: &mut Page) {
        let Some(record) = self.bout.record() else {
            return;
        };
        p.section("Fight");
        p.line(format!(
            "{} against {}, fight seed {}, {} moves",
            record.archetype,
            record.enemy,
            record.seed,
            record.moves.len()
        ));
        if let Some(g) = self.bout.game() {
            p.line(format!(
                "Turn {}, life {} (enemy {}), outcome {:?}",
                g.turn(),
                g.player().life_points,
                g.enemy().life_points,
                g.outcome()
            ));
            p.section(LOG_SECTION);
            for line in g.log_lines() {
                p.line(line);
            }
        }
        p.section(REPLAY_SECTION);
        p.line(record.to_line().unwrap_or_else(|e| e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_of_a_report_is_utc() {
        assert_eq!(report_name(0), "report-1970-01-01-000000.txt");
        assert_eq!(report_name(951_827_696), "report-2000-02-29-123456.txt");
        assert_eq!(report_name(1_798_761_599), "report-2026-12-31-235959.txt");
    }
}
