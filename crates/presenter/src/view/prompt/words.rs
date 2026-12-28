//! The question bar's words and answers.

use super::Asking;
use crate::Screen;
use crate::intent::Button;
use crate::text::Hud;
use crate::text::{Ask, Challenge, Choice, Guide, Route, Stop};
use crate::{Item, Verb};
use duel_core::game::Window;
use duel_core::{CardId, Outcome, Prompt as Asked};

/// Buttons for the cards that can answer; the others are marked on the board only.
const ANSWERS: usize = 2;

/// What the bar is about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Quiet,
    /// The enemy does something: answer it or not.
    Answer,
    /// A card, a target or a material is to be chosen.
    Choose,
}

/// The bar between the two sides. `T`: what a button clicks, a `Press` or the front end's own.
#[derive(Debug, Clone, PartialEq)]
pub struct PromptView<T = Press> {
    pub text: String,
    /// What to do about it, smaller.
    pub detail: String,
    pub error: bool,
    pub tone: Tone,
    pub buttons: Vec<(String, T)>,
}

impl<T> Default for PromptView<T> {
    fn default() -> Self {
        PromptView {
            text: String::new(),
            detail: String::new(),
            error: false,
            tone: Tone::Quiet,
            buttons: Vec::new(),
        }
    }
}

impl<T> PromptView<T> {
    pub fn map<U>(self, f: impl Fn(T) -> U) -> PromptView<U> {
        PromptView {
            text: self.text,
            detail: self.detail,
            error: self.error,
            tone: self.tone,
            buttons: self.buttons.into_iter().map(|(l, t)| (l, f(t))).collect(),
        }
    }
}

/// What a button of the bar does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// Answer the window with this item.
    Respond(Item),
    Answer(Button),
    /// The monster in this zone of yours, to use its effect.
    Monster(usize),
    /// The banished card, to use its effect.
    Banished(CardId),
    Confirm,
    Continue,
    Menu,
    NewFight,
    Replay,
    /// "Got it" on a step of the tutorial that is only read.
    Read,
    /// Back from the board to the result screen.
    Result,
    /// The `?`: the help, on the section with this id.
    Help(&'static str),
}

impl Asking<'_> {
    /// A card's name without the prefix of its archetype.
    fn short_name(&self, item: Item) -> String {
        let s = self.session;
        if item == Item::Power {
            let power = self.game().and_then(|g| g.current_power());
            return power.map_or_else(|| s.say(Ask::Power), |p| s.voice().power(p));
        }
        match self.card_of(item) {
            Some(c) => s.voice().short_card(c),
            None => s.say(Ask::Card),
        }
    }

    pub(super) fn answer_label(&self, item: Item) -> String {
        let name = self.short_name(item);
        match item {
            Item::Graveyard(_) => self.session.say(Ask::InGraveyard { name }),
            Item::Banished(_) => self.session.say(Ask::InBanished { name }),
            _ => name,
        }
    }

    /// `telling`: what is being shown, while it is. `ended`: the end panel is closed.
    pub fn prompt(&self, telling: impl Fn() -> String, ended: bool) -> PromptView {
        let session = self.session;
        let mut p = PromptView::default();
        let Some(g) = self.game() else {
            return PromptView {
                text: (session.error.clone()).unwrap_or_else(|| session.say(Route::NoFight)),
                error: session.error.is_some(),
                ..p
            };
        };
        if self.playing {
            p.text = telling();
            return p;
        }
        if session.mirror.watching() {
            p.text = session.say(Challenge::Watching);
            return p;
        }
        if let Some(o) = g.outcome() {
            p.text = session.say(match o {
                Outcome::Won => Ask::Victory,
                Outcome::Lost => Ask::Defeat,
            });
            // The tutorial has a last word over the won board.
            if let Some(hint) = session.demo_hint().filter(|_| session.tutorialing()) {
                p.detail = hint;
                p.buttons = self.read_button();
            } else if ended {
                p.buttons = self.end_buttons();
            }
            return p;
        }
        let answers = self.answers_now();
        let options = matches!(g.prompt(), Some(Asked::Choice { .. }));
        p.tone = if self.choosing() || options {
            Tone::Choose
        } else if self.window_asks() {
            Tone::Answer
        } else {
            Tone::Quiet
        };
        self.ask(&mut p, answers.len());
        if let Some(hint) = session.demo_hint() {
            p.detail = hint;
        }
        p.buttons = match session.tutorial_reading() {
            true => self.read_button(),
            false => self.question_buttons(&answers),
        };
        p
    }

    fn read_button(&self) -> Vec<(String, Press)> {
        let reading = self.session.tutorial_reading();
        let label = reading.then(|| (self.session.say(Guide::TutorialRead), Press::Read));
        label.into_iter().collect()
    }

    /// The question and its detail, with `answers` answers to the open window.
    fn ask(&self, p: &mut PromptView, answers: usize) {
        let session = self.session;
        let Some(g) = self.game() else { return };
        if let Some(e) = &session.error {
            (p.text, p.error) = (e.clone(), true);
        } else if self.aiming() {
            // Before the question that made the player take the card.
            p.text = self.held_text();
        } else if let Some(t) = g
            .window_text(&session.content, session.lang())
            .filter(|_| self.window_asks())
        {
            p.text = session.say(Ask::Question { text: t });
            p.detail = match answers {
                _ if self.holding => session.say(Ask::ActivateOrCancel),
                0..=ANSWERS => session.say(Ask::ActivateOrLet),
                n => session.say(Ask::ActivateOrLetMore { more: n - ANSWERS }),
            };
        } else if let Some(t) = g.prompt_text(&session.content, session.lang()) {
            p.text = t;
        } else if g.choosing_power() {
            p.text = session.say(Ask::PickNextPower);
        } else if self.holding {
            p.text = self.held_text();
        } else if session.bout.busy() {
            p.text = session.step_lines().join("  ");
            if p.text.is_empty() {
                p.text = session.say(Ask::EnemyTurn);
            }
        } else if self.discarding() {
            p.text = session.say(Ask::HandLimit);
        } else if !session.response_lines().is_empty() {
            p.text = session.response_lines().join("  ");
        } else if let Some(c) = g.must_summon() {
            let name = session.content.card_name(session.lang(), c);
            p.text = session.say(Ask::MustSummon {
                name: name.to_owned(),
            });
        } else {
            let lines = session.turn_start_lines();
            p.text = if lines.is_empty() {
                session.say(Ask::YourTurn)
            } else {
                let lines = lines.join("  ");
                session.say(Ask::YourTurnWith { lines })
            };
        }
    }

    fn question_buttons(&self, answers: &[Item]) -> Vec<(String, Press)> {
        let session = self.session;
        let mut out: Vec<(String, Press)> = Vec::new();
        let Some(g) = self.game() else { return out };
        for &i in answers.iter().take(ANSWERS) {
            let label = self.answer_label(i);
            // Two long ones leave no room for the text.
            let label = match answers.len() {
                1 => session.say(Ask::Activate { label }),
                _ => label,
            };
            out.push((label, Press::Respond(i)));
        }
        // An enemy effect you choose: one button per option, in its order.
        let labels = g.choice_labels(&session.content, session.lang());
        for (i, label) in labels.into_iter().enumerate() {
            out.push((label, Press::Answer(Button::Choice(i))));
        }
        // The card glows, but the question is here.
        // With several waiting, the card itself says which one.
        if let (Some(Asked::Trigger { waiting }), false) = (&g.prompt(), self.holding)
            && let [only] = waiting.as_slice()
        {
            // A banished card's (`OnBanished`) is in the banished pile.
            let source = match only.zone {
                Some(z) => Press::Monster(z),
                None => Press::Banished(only.card),
            };
            out.push((session.say(Ask::UseIt), source));
        }
        let pass = session.say(match g.window() {
            Some(Window::Attack { .. }) => Ask::LetAttack,
            _ => Ask::LetResolve,
        });
        let skip = session.say(Ask::SkipEffect);
        let done = session.say(Ask::VerbDone);
        let next = self.next_picks();
        let buttons = [
            (Button::Pass, pass),
            (Button::Decline, skip),
            (Button::Done, done),
        ];
        for (button, label) in buttons {
            if next.contains(&Item::Button(button)) {
                out.push((label, Press::Answer(button)));
            }
        }
        // The `?` of the window's question or of the hand limit.
        if self.window_asks() {
            out.push((session.say(Ask::Help), Press::Help("answering")));
        } else if self.discarding() {
            out.push((session.say(Ask::Help), Press::Help("turn")));
        }
        if let Some(s) = self.selection
            && s.confirmable().is_some()
            && !self.asking
        {
            out.push((session.say(Ask::Confirm), Press::Confirm));
        }
        out
    }

    /// What comes after the fight.
    pub fn end_buttons(&self) -> Vec<(String, Press)> {
        let session = self.session;
        // The board is looked at from a result screen.
        if session.screen != Screen::Fight {
            return vec![(session.say(Hud::BackToResult), Press::Result)];
        }
        if session.ends_by_itself() {
            return Vec::new();
        }
        if session.flow.run().is_some() {
            return vec![(session.say(Stop::Continue), Press::Continue)];
        }
        vec![
            (session.say(Route::ToMenu), Press::Menu),
            (session.say(Ask::NewFight), Press::NewFight),
            (session.say(Ask::ReplaySeed), Press::Replay),
        ]
    }

    fn held_text(&self) -> String {
        let session = self.session;
        let Some((s, source)) = self.selection.and_then(|s| Some((s, s.source()?))) else {
            return String::new();
        };
        let name = self.short_name(source);
        let what = match s.verbs().as_slice() {
            _ if self.asking && s.next_picks().is_empty() => {
                return session.say(Ask::ChooseWhat);
            }
            [Verb::Attack] => Choice::Attack,
            [Verb::Summon] => Choice::Materials,
            [_] => Choice::Target,
            _ => return session.say(Ask::ChooseWhat),
        };
        // A single target says it all.
        let picked_of = s
            .needed()
            .filter(|&n| n > 1 || what == Choice::Materials)
            .map(|n| (s.picks().len(), n));
        session.say(Ask::held(name, what, picked_of))
    }
}
