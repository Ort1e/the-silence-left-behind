//! What the session writes in the journal: the run is compared after each step with how it was, and
//! each fight's log goes in when it ends. Nothing here writes the save: `keep_run` does, on the map.

use super::{End, Journal, Row, RowKind};
use crate::session::changes::{Was, more};
use crate::session::{Screen, Session};
use duel_core::run::{EventStep, NodeKind, NodeRef, Run};
use duel_core::{Content, Lang, Outcome, Who};

/// The journal of the run in progress, and what it was compared with.
#[derive(Debug, Default)]
pub struct Record {
    pub journal: Journal,
    /// The run when last written down; `None`: nothing is written (no run, or the run is over).
    was: Option<Was>,
    /// Where the journal ended when the fight on screen began.
    fight_at: (usize, usize),
}

/// The English names, for the journal.
fn card(c: &Content, id: &str) -> String {
    c.cards.languages.card_name(Lang::En, id).to_owned()
}

fn enemy(c: &Content, id: &str) -> String {
    c.cards.languages.enemy_name(Lang::En, id).to_owned()
}

/// The title of a node's section.
fn title(c: &Content, run: &Run, at: NodeRef) -> String {
    let floor = at.0 + 1;
    let Some(n) = run.map.node(at) else {
        return format!("Floor {floor}");
    };
    match n.kind {
        NodeKind::Fight => format!("Floor {floor}: fight against {}", enemy(c, &n.enemy)),
        NodeKind::Elite => format!("Floor {floor}: elite, {}", enemy(c, &n.enemy)),
        NodeKind::Boss => format!("Floor {floor}: the boss, {}", enemy(c, &n.enemy)),
        NodeKind::Event => {
            let name = c
                .event(&n.event)
                .map_or(n.event.as_str(), |e| c.event_name(Lang::En, e));
            format!("Floor {floor}: event, {name}")
        }
        NodeKind::Chest => format!("Floor {floor}: a chest"),
        NodeKind::Rest => format!("Floor {floor}: a meditation spot"),
        NodeKind::Reminder => format!("Floor {floor}: the Reminder"),
    }
}

/// The lines of what changed from `was` to `now`.
fn changes(c: &Content, run: &Run, was: &Was, now: &Was, j: &mut Journal) {
    for &at in run.path.iter().skip(was.path) {
        j.section(title(c, run, at));
    }
    let names = c.cards.languages.as_ref();
    for id in more(&was.deck, &now.deck) {
        j.line(format!("Removed {} from the deck.", card(c, &id)));
    }
    for id in more(&now.deck, &was.deck) {
        j.line(format!("Took {}.", card(c, &id)));
    }
    for id in more(&now.relics, &was.relics) {
        j.line(format!(
            "Found the relic {}.",
            names.relic_name(Lang::En, &id)
        ));
    }
    for id in more(&now.powers, &was.powers) {
        j.line(format!(
            "Gained the power {}.",
            names.power_name(Lang::En, &id)
        ));
    }
    if now.life != was.life {
        j.line(format!("Life points: {} (were {}).", now.life, was.life));
    }
}

impl Session {
    /// A new run, a new journal. A saved run it replaces is kept as the last journal.
    pub(in crate::session) fn begin_journal(&mut self) {
        if self.keeper.save.run.is_some() && !self.mirror.detached() {
            self.keeper.archive(&End::Replaced);
        }
        let Some(run) = self.flow.run() else { return };
        let c = &self.content;
        let class = c.cards.languages.archetype_name(Lang::En, &run.archetype);
        let mut j = Journal::default();
        j.section(format!("New run: {class}, seed {}", run.seed));
        let now = Was::of(c, run);
        j.line(format!(
            "{} cards, {} life points.",
            now.deck.len(),
            now.life
        ));
        let powers: Vec<&str> = now
            .powers
            .iter()
            .map(|p| c.cards.languages.power_name(Lang::En, p))
            .collect();
        j.line(format!("Powers: {}.", powers.join(", ")));
        self.record = Record {
            journal: j,
            was: Some(now),
            fight_at: (0, 0),
        };
    }

    /// The saved run goes on, and its journal; a save without one starts it here. `since`: the journal the
    /// steps done since the map wrote, when they were applied on the run.
    pub(in crate::session) fn resume_journal(&mut self, since: Option<&Journal>) {
        let Some(run) = self.flow.run() else { return };
        let mut journal = since.map_or_else(|| self.keeper.save.journal.clone(), |j| j.clone());
        if journal.is_empty() {
            journal.section("Resumed run".to_owned());
            journal.line("The journal starts here: it was not in the save.".to_owned());
        } else if since.is_some() {
            journal.line("The game was opened again: the run goes on where it was.".to_owned());
        } else {
            journal.line("The game was opened again: the run goes on from the map.".to_owned());
        }
        self.record = Record {
            journal,
            was: Some(Was::of(&self.content, run)),
            fight_at: (0, 0),
        };
    }

    /// After a step of the run: what it changed.
    pub(in crate::session) fn note_run(&mut self) {
        let (Some(run), Some(was)) = (self.flow.run(), &self.record.was) else {
            return;
        };
        let now = Was::of(&self.content, run);
        if now != *was {
            changes(&self.content, run, was, &now, &mut self.record.journal);
            self.record.was = Some(now);
        }
    }

    /// Event screen: the choice `i` is about to be taken.
    pub(in crate::session) fn note_choice(&mut self, i: usize) {
        let Some(run) = self.flow.run().filter(|_| self.record.was.is_some()) else {
            return;
        };
        let Some(event) = run
            .event(&self.content)
            .filter(|_| self.flow.event_step() == Some(&EventStep::Choose))
        else {
            return;
        };
        let page = match &run.state {
            duel_core::RunState::Event(e) => e.page.as_deref(),
            _ => None,
        };
        let label = self
            .content
            .choice_label(Lang::En, event, page, i)
            .to_owned();
        self.record.journal.line(format!("Chose: {label}"));
    }

    /// A fight is shown: a run fight's node goes in first, and the fight shows the journal up to there.
    pub(in crate::session) fn mark_fight(&mut self) {
        self.note_run();
        self.record.fight_at = self.record.journal.mark();
    }

    /// A run fight is over: its outcome, and its log.
    pub(in crate::session) fn note_fight(&mut self, outcome: Outcome) {
        let Some(g) = self.bout.game().filter(|_| self.record.was.is_some()) else {
            return;
        };
        self.record.journal.line(match outcome {
            Outcome::Won => format!(
                "Won the fight with {} life points left.",
                g.player().life_points
            ),
            Outcome::Lost => "Lost the fight.".to_owned(),
        });
        let title = format!("Fight log: {}", enemy(&self.content, self.bout.enemy()));
        self.record.journal.fight(title, &g.log());
    }

    /// The run is over, `end` says how: its journal is the last one. False if it was over already.
    pub(in crate::session) fn close_journal(&mut self, end: &End) -> bool {
        if self.record.was.is_none() {
            return false;
        }
        self.note_run();
        self.record.journal.line(end.line());
        self.record.was = None;
        // The bot's run, watched: the saved journals are left as they are.
        if !self.mirror.detached() {
            self.keeper.save.journal = Journal::default();
            self.keeper.save.last_journal = Some(self.record.journal.clone());
        }
        true
    }

    /// The map save: the journal goes in it.
    pub(in crate::session) fn journal_to_save(&mut self) {
        if self.record.was.is_some() {
            self.note_run();
            let journal = self.record.journal.clone();
            self.keeper.save.journal = journal;
        }
    }

    /// The journal of the run in progress (or just over).
    pub fn journal(&self) -> &Journal {
        &self.record.journal
    }

    /// The journal of the last run that ended.
    pub fn last_journal(&self) -> Option<&Journal> {
        self.keeper.save.last_journal.as_ref()
    }

    /// What the journal shows now. In a fight: the journal until it began, then its first `shown` log
    /// lines (what the board has shown), never what is still to come.
    pub fn journal_rows(&self, shown: usize) -> Vec<Row> {
        let fight = self.bout.game().filter(|_| self.screen == Screen::Fight);
        let mut rows = match (self.flow.run(), fight) {
            (None, _) => Vec::new(),
            (Some(_), Some(_)) => self.record.journal.upto(self.record.fight_at).rows(),
            (Some(_), None) => self.record.journal.rows(),
        };
        if let Some(g) = fight {
            let title = format!(
                "This fight so far: {}",
                enemy(&self.content, self.bout.enemy())
            );
            rows.push(Row::new(title, RowKind::Title));
            for (i, line) in g.log_lines().enumerate().take(shown) {
                let kind = match self.bout.header(i) {
                    Some(h) if h.who == Who::Enemy => RowKind::EnemyTurn,
                    Some(_) => RowKind::PlayerTurn,
                    None => RowKind::Line,
                };
                rows.push(Row::new(line.to_owned(), kind));
            }
        }
        rows
    }
}
