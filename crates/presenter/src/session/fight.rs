//! The fight in progress: reading the engine's events, playing an action or an enemy step, and what the last update
//! told.

use super::story::Update;
use super::{Header, Session, journal, seen};
use crate::text::Told;
use duel_core::RunResult;
use duel_core::mirror::TrailStep;
use duel_core::{CardId, GameEvent, Outcome, Who};

impl Session {
    /// Reads what the engine did since the last call.
    pub(super) fn read_events(&mut self) -> Update {
        let mut update = Update::default();
        let detached = self.mirror.detached();
        // A demonstration is no part of the run: it keeps nothing.
        let demo = self.demoing();
        let mut ended = None;
        let mut mine: Vec<CardId> = Vec::new();
        let mut line = 0;
        for e in self.bout.engine_events() {
            if let Some(run) = self.flow.run_in_progress().filter(|_| !demo) {
                run.meet(&self.content, &e);
            }
            if self.flow.run().is_some() && !detached && !demo {
                let cards = &self.content.cards;
                let shown = seen::shown(&e).into_iter().map(|c| cards.get(c).id.clone());
                self.keeper.save.progress.seen.extend(shown);
            }
            match &e {
                GameEvent::Logged(i) => line = *i,
                // Always right after the line that announces it.
                GameEvent::TurnStarted { who, turn } => self.bout.add_header(Header {
                    line,
                    who: *who,
                    turn: *turn,
                }),
                GameEvent::Activated { who, card, .. } => match who {
                    Who::Enemy => update.answered = true,
                    Who::Player => mine.extend(card),
                },
                GameEvent::Negated { card, .. } => update.answered |= mine.contains(card),
                GameEvent::Ended(outcome) => ended = Some(*outcome),
                _ => {}
            }
            self.bout.keep_event(e, &mut update);
        }
        if let Some(outcome) = ended.filter(|_| self.flow.run().is_some() && !demo) {
            self.note_fight(outcome);
            if outcome == Outcome::Lost && !self.mirror.detached() {
                // At once: closing the game now doesn't undo it.
                self.close_journal(&journal::End::Lost);
                let life = self.bout.game().map_or(0, |g| g.player().life_points);
                self.record_analytics_fight(outcome, life);
                self.trace(TrailStep::fought(outcome, life, None));
                if let Some(run) = self.flow.run() {
                    let lost = RunResult::lost(run);
                    self.record_race(lost);
                }
                self.emit_analytics("lost");
                self.forget_run();
            }
        }
        update
    }

    /// Plays the action at `index` of `legal_actions()`.
    pub fn apply(&mut self, index: usize) {
        if self.demoing() && !self.demo_accepts(index) {
            let why = if self.demo_locked() {
                crate::text::Guide::ShowMeEnough
            } else {
                crate::text::Guide::ShowMeWrong
            };
            self.error = Some(self.say(why));
            return;
        }
        let Some((acting, played)) = self.bout.act(index) else {
            return;
        };
        self.error = played.err();
        let mut update = self.read_events();
        self.skip_windows(&mut update);
        if acting && update.answered {
            self.bout.tell_answer(update);
        }
    }

    /// What the last enemy step did.
    pub fn step_lines(&self) -> Vec<String> {
        self.sentences(&self.bout.story().step)
    }

    /// What an enemy card did in answer to your last action; empty if none did.
    pub fn response_lines(&self) -> Vec<String> {
        self.sentences(&self.bout.story().answer)
    }

    /// Once the enemy turn is over: the start of your turn (your draw), until you act.
    pub fn turn_start_lines(&self) -> Vec<String> {
        self.sentences(self.bout.story().turn_start.as_deref().unwrap_or_default())
    }

    pub(super) fn sentences(&self, told: &[Told]) -> Vec<String> {
        told.iter().map(|t| self.say(t.clone())).collect()
    }

    /// Runs one enemy step.
    pub fn next(&mut self) {
        if !self.bout.step() {
            return;
        }
        let mut update = self.read_events();
        self.skip_windows(&mut update);
        self.bout.tell_step(update);
    }
}
