//! The first-fight tutorial: the scenario of `data/help.ron`'s `tutorial`, played move by
//! move on the fight screen like a "Show me" (`demo.rs`), but every move is the player's. It is offered at the first
//! "New run", can be skipped at any step, and is replayed from the menu or the help.

use super::{Screen, Session};

/// The tutorial on screen.
pub struct Tutorial {
    /// The help line said at each move, in the player's language; the first one is led by the intro line.
    lines: Vec<String>,
    /// The screen it goes on to when it ends.
    then: Screen,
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

    /// Has every move been made (the fight is won)?
    pub fn tutorial_finished(&self) -> bool {
        self.tutorialing() && self.demo_done()
    }

    /// Plays the tutorial, whatever the flag says. When it ends the game goes to "New run" from the offer, and back
    /// to where it was from anywhere else.
    pub fn start_tutorial(&mut self) {
        let then = match self.screen {
            Screen::TutorialOffer => Screen::NewRun,
            other => other,
        };
        let def = self.content.help.tutorial.clone();
        let said = |rule: &str| self.help_sentence(rule).unwrap_or_default();
        let mut lines: Vec<String> = def.moves.iter().map(|m| said(m)).collect();
        if let Some(first) = lines.first_mut() {
            let intro = said(&def.intro);
            *first = intro + " " + first;
        }
        self.begin_demo(
            &def.scenario,
            String::new(),
            String::new(),
            Some(Tutorial { lines, then }),
        );
    }

    /// The sentence of the help line proven by the scenario `rule`.
    fn help_sentence(&self, rule: &str) -> Option<String> {
        (self.content.help_sections(self.lang()).into_iter())
            .flat_map(|s| s.lines)
            .find(|l| l.rule == rule)
            .map(|l| l.text)
    }

    /// What the step to make says.
    pub(super) fn tutorial_line(&self) -> String {
        let Some(t) = self.tutorial_under_way() else {
            return String::new();
        };
        let at = t.lines.len().saturating_sub(self.demo_moves_left());
        t.lines
            .get(at)
            .or(t.lines.last())
            .cloned()
            .unwrap_or_default()
    }

    /// Ends the tutorial, finished or skipped: the flag is kept, and the game goes on.
    pub fn end_tutorial(&mut self) {
        let then = self.tutorial_under_way().map(|t| t.then);
        if let Some(then) = then {
            let _ = self.restore_aside();
            self.screen = then;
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
