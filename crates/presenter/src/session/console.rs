//! The console under the journal: a line of text, run as a command. Every command that changes a run marks
//! it `cheated` (`duel_core::run::Run::cheated`): that run unlocks, reveals and records nothing.
//! Adding a command: one arm of `Session::console_run`, one function, its words in `text/console.rs`.

use super::{Screen, Session};
use crate::text::Console;
use duel_core::run::RunState;

/// The longest line the console takes.
const LINE: usize = 60;
/// The answers kept above the input line.
const KEPT: usize = 8;

/// The line being typed, and what the last commands answered.
#[derive(Debug, Default)]
pub struct ConsoleState {
    pub input: String,
    pub said: Vec<String>,
}

/// What a command did to the screens, for the front end to follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Nothing,
    /// The fight was won and the run moved on: the screen of the run's state.
    Won,
    /// The run was left for the single fight's setup: the journal closes.
    Left,
}

impl Session {
    /// A typed character: kept unless it's a control one or the line is full.
    pub fn console_type(&mut self, c: char) {
        if !c.is_control() && self.console.input.chars().count() < LINE {
            self.console.input.push(c);
        }
    }

    pub fn console_erase(&mut self) {
        self.console.input.pop();
    }

    /// Runs the line typed. `fight_over`: the fight on screen has an outcome already (its own "Continue" is next).
    pub fn console_submit(&mut self, fight_over: bool) -> Effect {
        let line = std::mem::take(&mut self.console.input);
        let mut words = line.split_whitespace();
        let Some(name) = words.next() else {
            return Effect::Nothing;
        };
        let args: Vec<&str> = words.collect();
        self.console.said.push(format!("> {}", line.trim()));
        let effect = match name.to_lowercase().as_str() {
            "help" => self.tell(Console::Commands),
            "win" => self.console_win(&args, fight_over),
            "give" => self.console_give(&args),
            "unlock" => {
                self.unlock_everything();
                self.tell(Console::Unlocked)
            }
            "fight" => {
                self.open_menu();
                self.open_setup();
                self.tell_then(Console::Fight, Effect::Left)
            }
            other => self.tell(Console::Unknown {
                name: other.to_owned(),
            }),
        };
        let extra = self.console.said.len().saturating_sub(KEPT);
        self.console.said.drain(..extra);
        effect
    }

    fn tell(&mut self, what: Console) -> Effect {
        self.tell_then(what, Effect::Nothing)
    }

    fn tell_then(&mut self, what: Console, effect: Effect) -> Effect {
        let words = self.say(what);
        self.console.said.push(words);
        effect
    }

    /// `win [life]`: the fight of the run is won now, with that much life left (all of it by default).
    fn console_win(&mut self, args: &[&str], fight_over: bool) -> Effect {
        let Some(run) = self.flow.run() else {
            return self.tell(Console::NoRun);
        };
        if run.state != RunState::Fight || self.screen != Screen::Fight || fight_over {
            return self.tell(Console::NoFight);
        }
        let life = args
            .first()
            .and_then(|a| a.parse().ok())
            .unwrap_or(run.start_life);
        self.cheat();
        self.win_fight(life);
        self.tell_then(Console::Won, Effect::Won)
    }

    /// `give <card>`: a card of `data/` joins the run's deck.
    fn console_give(&mut self, args: &[&str]) -> Effect {
        if self.flow.run().is_none() {
            return self.tell(Console::NoRun);
        }
        let Some(id) = args.first() else {
            return self.tell(Console::GiveWhich);
        };
        let Some(card) = self.content.cards.find(id) else {
            return self.tell(Console::NoCard {
                id: (*id).to_owned(),
            });
        };
        let id = self.content.cards.get(card).id.clone();
        self.cheat();
        if let Some(run) = self.flow.run_in_progress() {
            run.cards.push(id.clone());
        }
        // The run before the fight comes back when the powers are changed: it has the card too.
        if let Some(run) = self.bout.start_run_mut() {
            run.cards.push(id.clone());
        }
        let card = self.content.cards.name(card).to_owned();
        self.tell(Console::Given { card })
    }

    /// Marks the run (and the copy a power change brings back); says so the first time.
    fn cheat(&mut self) {
        let first = self.flow.run().is_some_and(|r| !r.cheated);
        if let Some(run) = self.flow.run_in_progress() {
            run.cheated = true;
        }
        if let Some(run) = self.bout.start_run_mut() {
            run.cheated = true;
        }
        if first {
            let words = self.say(Console::Cheated);
            self.console.said.push(words);
        }
    }
}
