//! "Show me": a help line's rule scenario played on the fight screen, move by move, by the game itself. The player's
//! fight and content are set aside meanwhile and come back when it is left; nothing of it is kept (no run, no save).

use super::tutorial::Tutorial;
use super::{Bout, Screen, Session};
use crate::intent::{Intent, Item};
use crate::text::{Ask, Guide};
use duel_core::scenario::{self, ScenarioStep};
use duel_core::{Content, Game, Lang, PlayerAction, Who};
use std::collections::VecDeque;

/// The demonstration on screen.
pub struct Demo {
    /// The fight the player was in (or none), as it was.
    aside: Bout,
    /// The content as it was: the scenario may add cards of its own.
    content: Content,
    /// The moves left to play.
    steps: VecDeque<ScenarioStep>,
    /// The help line, shown on top.
    sentence: String,
    /// What it has shown, said once the moves are made.
    result: String,
    /// Does the rule forbid a move (the scenario has a `Cannot`)? Then the moves of their own are to try it.
    forbids: bool,
    /// The ids of the cards the forbidden moves are about.
    forbidden: Vec<String>,
    /// The moves of the player's own still allowed once the scenario's are made.
    free: u8,
    /// Set when this is the first-fight tutorial rather than a help line's demonstration (`tutorial.rs`).
    pub(super) tutorial: Option<super::tutorial::Tutorial>,
}

/// How many moves of their own the player may make after the scenario's.
const FREE_MOVES: u8 = 2;

impl Session {
    /// Does this help line have a fight scenario with a move to make? (One with none only states a board; one with
    /// cards of its own has them named by their ids.)
    pub fn can_show(&self, rule: &str) -> bool {
        scenario::find(rule).is_some_and(|s| s.test_cards.is_empty() && s.steps.iter().any(is_move))
    }

    /// Starts showing the rule's scenario, under the line's `sentence`.
    pub fn show_me(&mut self, rule: &str, sentence: String, result: String) {
        self.begin_demo(rule, sentence, result, None);
    }

    /// Starts a demonstration of the scenario `rule`; a `tutorial` makes it the first-fight tutorial.
    pub(super) fn begin_demo(
        &mut self,
        rule: &str,
        sentence: String,
        result: String,
        tutorial: Option<super::tutorial::Tutorial>,
    ) {
        if self.pages.demo.is_some() {
            return;
        }
        let Some(s) = scenario::find(rule) else {
            return;
        };
        let made = scenario::content(&self.content, &s)
            .and_then(|c| scenario::start_with(&self.content, &s, true).map(|g| (c, g)));
        let (content, game) = match made {
            Ok(made) => made,
            Err(e) => {
                self.error = Some(e);
                return;
            }
        };
        let forbids = s.steps.iter().any(|s| matches!(s, ScenarioStep::Cannot(_)));
        let forbidden = (s.steps.iter())
            .filter_map(|s| match s {
                ScenarioStep::Cannot(m) => card_named(m),
                _ => None,
            })
            .map(str::to_owned)
            .collect();
        let steps = s.steps.into_iter().filter(is_move);
        let aside = std::mem::take(&mut self.bout);
        self.bout.show(game);
        self.pages.demo = Some(Box::new(Demo {
            aside,
            content: std::mem::replace(&mut self.content, content),
            steps: steps.collect(),
            sentence,
            result,
            forbids,
            forbidden,
            free: if tutorial.is_some() { 0 } else { FREE_MOVES },
            tutorial,
        }));
        self.error = None;
        self.screen = Screen::Fight;
    }

    /// Is a demonstration on screen?
    pub fn demoing(&self) -> bool {
        self.pages.demo.is_some()
    }

    /// Ending the demonstration on screen goes back to the guide: a "show me", or the tutorial started from it.
    pub fn demo_returns_to_guide(&self) -> bool {
        self.pages
            .demo
            .as_ref()
            .is_some_and(|d| d.tutorial.as_ref().is_none_or(Tutorial::returns_to_guide))
    }

    /// Has the demonstration been played to its last move?
    pub fn demo_done(&self) -> bool {
        self.pages.demo.as_ref().is_some_and(|d| d.steps.is_empty())
    }

    /// Is the move at `index` of `legal_actions()` the one the demonstration waits for? Then it is taken as done.
    /// Once every move is made, the player may make `FREE_MOVES` of their own, no more; answering a window or a
    /// question the scenario left open is always allowed and not counted.
    pub(super) fn demo_accepts(&mut self, index: usize) -> bool {
        // A step to read comes first.
        if self.tutorial_reading() {
            return false;
        }
        if self.demo_done() {
            let asked = self
                .bout
                .game()
                .is_some_and(|g| g.window().is_some() || g.prompt().is_some());
            return asked || self.take_free_move();
        }
        let wanted = self.demo_move();
        let done = wanted == Some(index);
        if done && let Some(d) = self.pages.demo.as_mut() {
            d.steps.pop_front();
            self.tutorial_advance();
        }
        done
    }

    /// Uses one of the player's free moves; false when none is left.
    fn take_free_move(&mut self) -> bool {
        match self.pages.demo.as_mut() {
            Some(d) if d.free > 0 => {
                d.free -= 1;
                true
            }
            _ => false,
        }
    }

    /// Has the player used their free moves too (nothing more is taken but answers and Stop)?
    pub fn demo_locked(&self) -> bool {
        self.demo_done() && self.pages.demo.as_ref().is_some_and(|d| d.free == 0)
    }

    /// Where in `legal_actions()` the move the demonstration waits for is.
    pub fn demo_move(&self) -> Option<usize> {
        if self.tutorial_reading() {
            return None;
        }
        let g = self.bout.game()?;
        match self.pages.demo.as_ref()?.steps.front()? {
            ScenarioStep::Do(m) => scenario::index(g, m),
            _ => None,
        }
    }

    /// What the player is told: the line, then the move to make (or that it is done).
    pub fn demo_hint(&self) -> Option<String> {
        let d = self.pages.demo.as_ref()?;
        let g = self.bout.game()?;
        let line = match d.steps.is_empty() {
            _ if d.tutorial.is_some() => self.tutorial_line(),
            true => [d.sentence.as_str(), d.result.as_str()]
                .join(" ")
                .trim_end()
                .to_owned(),
            false => d.sentence.clone(),
        };
        let next = self
            .demo_move()
            .and_then(|i| g.legal_actions().into_iter().nth(i));
        Some(match next {
            None if self.tutorialing() => line,
            Some(a) => self.say(Guide::ShowMeTry {
                line,
                action: self.demo_action(g, &a),
            }),
            None if d.free == 0 && d.steps.is_empty() => self.say(Guide::ShowMeDone { line }),
            None if d.steps.is_empty() && d.forbids => {
                self.say(Guide::ShowMeForbidden { line, n: d.free })
            }
            None if d.steps.is_empty() => self.say(Guide::ShowMeFree { line, n: d.free }),
            None => line,
        })
    }

    /// The action in the player's language. The engine's description is English for replay logs;
    /// the fight controls already have localized verbs and names.
    fn demo_action(&self, g: &Game, a: &PlayerAction) -> String {
        if self.lang() == Lang::En {
            return g.describe(a);
        }
        let intent = Intent::of(g, a);
        let verb = self.say(Ask::verb(intent.verb));
        let voice = self.voice();
        let name = match intent.source {
            Item::Power => g.current_power().map(|p| voice.power(p)),
            Item::PowerSlot(slot) => g.powers().get(slot).map(|p| voice.power(p)),
            Item::Monster(Who::Player, zone) => g
                .player()
                .monsters
                .get(zone)
                .and_then(Option::as_ref)
                .map(|m| voice.short_card(m.card)),
            Item::SpellTrap(Who::Player, zone) => g
                .player()
                .spell_traps
                .get(zone)
                .and_then(Option::as_ref)
                .map(|s| voice.short_card(s.card)),
            item => item.card().map(|c| voice.short_card(c)),
        };
        match name {
            Some(name) => self.say(Ask::VerbWith { verb, name }),
            None => verb,
        }
    }

    /// The player takes `card` while trying what the rule forbids: said aloud, with the rule, and true. The card is
    /// then not taken.
    pub fn demo_refuses(&mut self, card: duel_core::CardId) -> bool {
        let Some(d) = self.pages.demo.as_ref() else {
            return false;
        };
        let id = self.bout.game().map(|g| g.reg().get(card).id.as_str());
        if !(d.steps.is_empty()
            && d.free > 0
            && id.is_some_and(|i| d.forbidden.iter().any(|f| f == i)))
        {
            return false;
        }
        let line = d.sentence.clone();
        self.error = Some(self.say(Guide::ShowMeRefused { line }));
        true
    }

    /// Back to the help overlay, the player's fight and content as they were.
    pub fn leave_demo(&mut self) {
        if self.restore_aside() {
            self.open_guide();
        }
    }

    /// Ends the demonstration: the player's fight and content come back. The caller picks the screen.
    pub(super) fn restore_aside(&mut self) -> bool {
        let Some(d) = self.pages.demo.take() else {
            return false;
        };
        self.content = d.content;
        self.bout = d.aside;
        self.error = None;
        true
    }

    /// The tutorial under way, if the demonstration is one.
    pub(super) fn tutorial_under_way(&self) -> Option<&super::tutorial::Tutorial> {
        self.pages.demo.as_ref()?.tutorial.as_ref()
    }
}

/// A step the player makes in a demonstration.
fn is_move(step: &ScenarioStep) -> bool {
    matches!(step, ScenarioStep::Do(_))
}

/// The card a move is about, by id.
fn card_named(m: &scenario::ScenarioMove) -> Option<&str> {
    use scenario::ScenarioMove as M;
    match m {
        M::Summon { card, .. }
        | M::Spell { card, .. }
        | M::Graveyard { card, .. }
        | M::Cortege { card, .. }
        | M::Effigy { card, .. }
        | M::Effect { card, .. } => Some(card),
        M::Set(card) | M::Position(card) | M::Discard(card) => Some(card),
        M::Attack { attacker, .. } => Some(attacker),
        _ => None,
    }
}
