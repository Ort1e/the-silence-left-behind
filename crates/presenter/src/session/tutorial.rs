//! The first-fight tutorial: the scenario of `data/help.ron`'s `tutorial`, played move by
//! move on the fight screen like a "Show me" (`demo.rs`), but every move is the player's. It is offered at the first
//! "New run", can be skipped at any step, and is replayed from the menu or the help.

use super::{Screen, Session};
use crate::intent::{Intent, Item};
use duel_core::content::Focus;

/// The tutorial on screen.
pub struct Tutorial {
    /// Its steps, their words in the player's language.
    steps: Vec<Step>,
    /// The step the player is at.
    at: usize,
    /// The screen it goes on to when it ends.
    then: Screen,
    /// It was started from the help overlay, which comes back when it ends.
    from_guide: bool,
}

struct Step {
    line: String,
    moves: bool,
    focus: Option<Focus>,
}

impl Tutorial {
    fn step(&self) -> Option<&Step> {
        self.steps.get(self.at)
    }

    /// It was started from the guide overlay, which comes back when it ends.
    pub(super) fn returns_to_guide(&self) -> bool {
        self.from_guide
    }
}

impl Session {
    /// Has the player finished or skipped the tutorial once?
    pub fn tutorial_done(&self) -> bool {
        self.keeper.save.progress.tutorial_done
    }

    /// Is the tutorial on screen?
    pub fn tutorialing(&self) -> bool {
        self.tutorial_under_way().is_some()
    }

    /// Is the offer ("play the tutorial?") on screen?
    pub fn tutorial_offered(&self) -> bool {
        self.screen == Screen::TutorialOffer
    }

    /// Has every move been made (the fight is won) and the last step read?
    pub fn tutorial_finished(&self) -> bool {
        self.tutorialing() && self.demo_done() && !self.tutorial_reading()
    }

    /// Is the step on screen one to read, then "Got it"?
    pub fn tutorial_reading(&self) -> bool {
        let step = self.tutorial_under_way().and_then(Tutorial::step);
        step.is_some_and(|s| !s.moves)
    }

    /// The part of the board the step is about.
    pub fn tutorial_focus(&self) -> Option<Focus> {
        self.tutorial_under_way()?.step()?.focus
    }

    /// Of the cards that could be clicked, the tutorial leaves those of its move (none while a step is read).
    pub(crate) fn tutorial_narrows(&self, mut picks: Vec<Item>) -> Vec<Item> {
        if !self.tutorialing() || self.demo_done() {
            return picks;
        }
        let game = self.bout.game();
        let wanted = game.zip(self.demo_move()).and_then(|(g, i)| {
            let action = g.legal_actions().into_iter().nth(i)?;
            Some(Intent::of(g, &action))
        });
        picks.retain(|p| {
            wanted
                .as_ref()
                .is_some_and(|w| w.source == *p || w.picks.contains(p))
        });
        picks
    }

    /// "Got it": on to the next step.
    pub fn tutorial_read(&mut self) {
        if self.tutorial_reading() {
            self.tutorial_advance();
        }
    }

    /// The step on screen is done.
    pub(super) fn tutorial_advance(&mut self) {
        let demo = self.pages.demo.as_mut();
        if let Some(t) = demo.and_then(|d| d.tutorial.as_mut()) {
            t.at += 1;
            self.error = None;
        }
    }

    /// Plays the tutorial, whatever the flag says. When it ends the game goes to "New run" from the offer, and back
    /// to where it was from anywhere else.
    pub fn start_tutorial(&mut self) {
        let then = match self.screen {
            Screen::TutorialOffer => Screen::NewRun,
            other => other,
        };
        let from_guide = self.nav.has(crate::nav::Sheet::Guide);
        let def = &self.content.help.tutorial;
        let steps = def.steps.iter().map(|step| Step {
            line: self.content.tutorial_sentence(self.lang(), &step.id),
            moves: step.moves,
            focus: step.focus,
        });
        let tutorial = Tutorial {
            steps: steps.collect(),
            at: 0,
            then,
            from_guide,
        };
        let scenario = def.scenario.clone();
        self.begin_demo(&scenario, String::new(), String::new(), Some(tutorial));
    }

    /// What the step on screen says.
    pub(super) fn tutorial_line(&self) -> String {
        let step = self.tutorial_under_way().and_then(Tutorial::step);
        step.map(|s| s.line.clone()).unwrap_or_default()
    }

    /// Ends the tutorial, finished or skipped: the flag is kept, and the game goes on.
    pub fn end_tutorial(&mut self) {
        let back = self.tutorial_under_way().map(|t| (t.then, t.from_guide));
        if let Some((then, from_guide)) = back {
            let _ = self.restore_aside();
            if from_guide {
                self.open_guide();
            } else {
                self.screen = then;
            }
        }
        self.keep_tutorial_done();
    }

    /// "No thanks" on the offer: never offered again, on to "New run".
    pub fn decline_tutorial(&mut self) {
        if self.tutorial_offered() {
            self.screen = Screen::NewRun;
            self.keep_tutorial_done();
        }
    }

    fn keep_tutorial_done(&mut self) {
        if !self.keeper.save.progress.tutorial_done {
            self.keeper.save.progress.tutorial_done = true;
            self.keeper.write();
        }
    }
}
