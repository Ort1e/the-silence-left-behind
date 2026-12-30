//! Clicks and keys.

use super::Fight;
use super::play::Step;
use crate::target::{Go, NavGo, OverGo};
use crate::target::{Key, Target};
use presenter::nav::{Overlay, Sheet};
use presenter::{Item, Verb};

impl Fight {
    pub fn click(&mut self, t: Target) {
        self.picking.pin(None);
        // The release of a drag also arrives as a click.
        if self.picking.drag_live() || self.end_roll() {
            return;
        }
        // The question of Abandon is over everything: only its answers.
        if self.nav.has(Sheet::Abandon)
            && !matches!(
                t,
                Target::Screen(Go::Over(OverGo::AbandonYes) | Go::Over(OverGo::AbandonNo))
            )
        {
            return;
        }
        // The report is over everything: only its buttons answer.
        let report = [
            Go::Over(OverGo::Report),
            Go::Over(OverGo::CopyReport),
            Go::Over(OverGo::SaveReport),
            Go::Over(OverGo::SendReport),
        ]
        .map(Target::Screen);
        if self.nav.has(Sheet::Report) && !report.contains(&t) {
            return;
        }
        if t == Target::Mute {
            self.close_run_menu();
        }
        if let Target::Screen(go) = t {
            return self.go(go);
        }
        // A screen (or the run's deck) hides the fight; the sound can be cut anywhere.
        let read = matches!(t, Target::Mute | Target::Pile(_));
        if self.session.mirror.watching() && !read {
            return;
        }
        if (self.frozen() && t != Target::Mute) || !self.ready(t) {
            return;
        }
        self.touched();
        match t {
            Target::Pile(p) => {
                if self.nav.drawer() == Some(p) {
                    self.nav.close(Sheet::Drawer);
                } else {
                    self.nav.open(Overlay::Drawer(p));
                }
            }
            Target::Next => {
                self.play(Step::Enemy);
            }
            Target::Skip => self.skip_enemy(),
            Target::Speed => self.session.next_speed(),
            Target::Answers => self.session.next_answers(),
            Target::Verb(v) => self.choose(v),
            Target::Respond(i) => self.answer_with(i),
            Target::Confirm => self.confirm(),
            Target::Cancel => self.cancel(),
            Target::Mute => self.toggle_mute(),
            Target::NewFight => {
                let seed = self.session.draw_seed();
                self.session.again(seed);
                self.opened();
                self.playback.cut();
            }
            Target::Replay => {
                self.session.replay();
                self.opened();
                self.playback.cut();
            }
            Target::LookAtBoard => self.end_dismissed = true,
            Target::TutorialRead => {
                self.session.tutorial_read();
                self.follow(true);
            }
            Target::Row(..) | Target::Life(_) => {
                if self.picking.held().is_some() && !self.drop_held(t) {
                    self.cancel_selection();
                }
            }
            _ => self.click_item(t),
        }
    }

    fn click_item(&mut self, t: Target) {
        let Some(item) = t.item(self.session.bout.table()) else {
            return;
        };
        let picks = self
            .picking
            .selection()
            .map_or(vec![], |s| s.picks().to_vec());
        let picked = self.among(item, &picks);
        if self.picking.selection().is_none() {
            return;
        }
        if picked {
            self.picking.unpick(item);
            return;
        }
        if let Some(card) = self.asked(|a| a.card_of(item))
            && self.session.demo_refuses(card)
        {
            self.cancel_selection();
            return;
        }
        self.picking.start_over_at(t);
        let held = self.picking.held();
        if held == Some(t) {
            self.cancel_selection();
        } else if !self.pick(t, item) {
            // Not a target of the held card: maybe the next card to hold.
            self.cancel_selection();
            let _ = self.pick(t, item);
        }
        // Only the click that takes the card asks: a target after it is the answer.
        let asks = held != Some(t) && self.picking.held() == Some(t) && self.must_ask();
        self.picking.set_asking(asks);
        self.finish();
    }

    /// Playing the held card is a decision, not the answer to a question.
    fn must_ask(&self) -> bool {
        self.session.bout.table().is_some_and(|g| !g.prompting()) && self.picking.plays_a_card()
    }

    pub(super) fn pick(&mut self, t: Target, item: Item) -> bool {
        self.among(item, &self.next_picks()) && self.picking.take(t, item)
    }

    /// Plays the action the clicks have singled out, if they have.
    pub(super) fn finish(&mut self) {
        if let Some(i) = self.picking.settled() {
            self.play(Step::Act(i));
        }
    }

    pub fn choose(&mut self, v: Verb) {
        if self.picking.choose(v) {
            self.picking.set_asking(false);
            self.finish();
        }
        self.touched();
    }

    pub fn confirm(&mut self) {
        if let Some(i) = self.picking.confirmable() {
            self.play(Step::Act(i));
        }
    }

    pub(super) fn cancel_selection(&mut self) {
        self.picking.cancel();
        self.touched();
    }

    /// A click beside everything closes the open pile (not under a question, a report or a drag).
    pub fn close_drawer(&mut self) {
        if !self.nav.has(Sheet::Drawer)
            || self.nav.has(Sheet::Abandon)
            || self.nav.has(Sheet::Report)
            || self.picking.drag_live()
            || self.picking.held().is_some()
        {
            return;
        }
        self.nav.close(Sheet::Drawer);
        self.touched();
    }

    /// Is there something `cancel` closes?
    pub fn can_cancel(&self) -> bool {
        self.picking.drag().is_some()
            || self.picking.held().is_some()
            || self.nav.has(Sheet::Drawer)
    }

    /// Esc or right click: closes the topmost thing only.
    pub fn cancel(&mut self) {
        self.picking.forget();
        self.touched();
        if self.picking.take_drag().is_some_and(|d| d.live) || self.picking.held().is_some() {
            self.cancel_selection();
        } else {
            self.nav.close(Sheet::Drawer);
        }
    }

    pub fn key(&mut self, k: Key) {
        if k == Key::Cancel {
            self.picking.forget();
        }
        // A pinned panel goes first: Esc only lets it go.
        if k != Key::Read && self.picking.pinned().is_some() {
            self.picking.pin(None);
            if k == Key::Cancel {
                return;
            }
        }
        if self.end_roll() {
            return;
        }
        if let Some(d) = self.confirm_dialog() {
            return self.confirm_key(d, k);
        }
        if k == Key::Menu {
            return self.menu_role();
        }
        // Esc only closes the run menu; any other key closes them and does what it does.
        if self.run_menu_over() {
            self.close_run_menu();
            if k == Key::Cancel {
                return;
            }
        }
        // The options' choice list: any key closes it; Esc only closes it.
        if self.options_pick().is_some() {
            self.nav.close(Sheet::OptionsPick);
            self.touched();
            if k == Key::Cancel {
                return;
            }
        }
        if self.nav.has(Sheet::Report) {
            return self.report_key(k);
        }
        if self.log_over() {
            return self.log_key(k);
        }
        if self.relics_over() {
            return self.relics_key(k);
        }
        if self.traveler_over() {
            return self.traveler_key(k);
        }
        if self.deck_over() {
            return self.deck_key(k);
        }
        if self.screen().is_some() {
            return self.screen_key(k);
        }
        match k {
            Key::EndTurn => self.click(Target::EndTurn),
            Key::Skip => self.click(Target::Skip),
            Key::Enter => {
                let confirm = self.picking.confirmable();
                let buttons = self.verb_buttons();
                self.click(match buttons.as_slice() {
                    [(_, only)] => *only,
                    [] if confirm.is_some() => Target::Confirm,
                    _ => Target::Next,
                });
            }
            // Nothing to close, in a "Show me" or the tutorial: leaves it.
            Key::Cancel if !self.can_cancel() && self.session.demoing() => {
                self.go(Go::Nav(NavGo::Back))
            }
            // Nothing to close: the run menu.
            Key::Cancel if !self.can_cancel() => {
                self.click(Target::Screen(Go::Over(OverGo::RunMenu)))
            }
            Key::Cancel => self.cancel(),
            Key::Mute => self.click(Target::Mute),
            // The input layer pins: it knows what is pointed at.
            Key::Menu | Key::Read => {}
            Key::Log => self.click(Target::Screen(Go::Over(OverGo::Log))),
            Key::Traveler => self.click(Target::Screen(Go::Over(OverGo::Traveler))),
            Key::Deck => self.click(Target::Screen(Go::Over(OverGo::Deck))),
            Key::Digit(n) if n > 0 => self.click(Target::Hand(usize::from(n) - 1)),
            Key::Digit(_) | Key::Erase | Key::Older | Key::Newer => {}
        }
    }
}
