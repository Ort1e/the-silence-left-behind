//! Clicks and keys.

use super::Fight;
use super::play::Step;
use crate::target::{Go, NavGo, OverGo};
use crate::target::{Key, Target};
use presenter::nav::{Overlay, Sheet};
use presenter::{Item, Verb};

impl Fight {
    /// A click on a collection card or entry toggles its pin; don't clear it first.
    fn toggles_pin(t: Target) -> bool {
        matches!(
            t,
            Target::Screen(Go::Over(OverGo::Look(_)) | Go::Nav(NavGo::Entry(_)))
        )
    }

    pub fn click(&mut self, t: Target) {
        if !Self::toggles_pin(t) {
            self.picking.pin(None);
        }
        // The release of a drag also arrives as a click.
        if self.picking.drag_live() || self.end_roll() {
            return;
        }
        // The question of Abandon is over everything: only its answers.
        if self.session.nav.has(Sheet::Abandon)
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
        if self.session.nav.has(Sheet::Report) && !report.contains(&t) {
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
                if self.session.nav.drawer() == Some(p) {
                    self.session.nav.close(Sheet::Drawer);
                } else {
                    self.session.nav.open(Overlay::Drawer(p));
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
        if !self.session.nav.has(Sheet::Drawer)
            || self.session.nav.has(Sheet::Abandon)
            || self.session.nav.has(Sheet::Report)
            || self.picking.drag_live()
            || self.picking.held().is_some()
        {
            return;
        }
        self.session.nav.close(Sheet::Drawer);
        self.touched();
    }

    /// Is there something `cancel` closes?
    pub fn can_cancel(&self) -> bool {
        self.picking.drag().is_some()
            || self.picking.held().is_some()
            || self.session.nav.has(Sheet::Drawer)
    }

    /// Esc or right click: closes the topmost thing only.
    pub fn cancel(&mut self) {
        self.picking.forget();
        self.touched();
        if self.picking.take_drag().is_some_and(|d| d.live) || self.picking.held().is_some() {
            self.cancel_selection();
        } else {
            self.session.nav.close(Sheet::Drawer);
        }
    }

    /// The keys that an open overlay takes before the screen: pinned panel, roll, question, menu role,
    /// the options, help or guide on top, the run menu, the choice list, the reading panels. True: handled.
    fn key_overlays(&mut self, k: Key) -> bool {
        // A pinned panel goes first: Esc only lets it go.
        if k != Key::Read && self.picking.pinned().is_some() {
            self.picking.pin(None);
            return k == Key::Cancel;
        }
        if self.end_roll() {
            return true;
        }
        if let Some(d) = self.confirm_dialog() {
            self.confirm_key(d, k);
            return true;
        }
        if k == Key::Menu {
            self.menu_role();
            return true;
        }
        // The options, the help or the guide on top: Esc closes it.
        if k == Key::Cancel
            && self
                .session
                .nav
                .top_down()
                .next()
                .is_some_and(|o| matches!(o.sheet(), Sheet::Options | Sheet::Help | Sheet::Guide))
        {
            self.go(Go::Nav(NavGo::Back));
            return true;
        }
        // Esc only closes the run menu; any other key closes them and does what it does.
        if self.run_menu_over() {
            self.close_run_menu();
            return k == Key::Cancel;
        }
        false
    }

    /// The keys of the reading panels and of the screens above them.
    fn key_screens(&mut self, k: Key) -> bool {
        // The options' choice list: any key closes it; Esc only closes it.
        if self.options_pick().is_some() {
            self.session.nav.close(Sheet::OptionsPick);
            self.touched();
            return k == Key::Cancel;
        }
        if self.session.nav.has(Sheet::Report) {
            self.report_key(k);
            return true;
        }
        if self.log_over() {
            self.log_key(k);
            return true;
        }
        if self.relics_over() {
            self.relics_key(k);
            return true;
        }
        if self.traveler_over() {
            self.traveler_key(k);
            return true;
        }
        if self.deck_over() {
            self.deck_key(k);
            return true;
        }
        if self.screen().is_some() {
            self.screen_key(k);
            return true;
        }
        false
    }

    pub fn key(&mut self, k: Key) {
        if k == Key::Cancel {
            self.picking.forget();
        }
        if self.key_overlays(k) || self.key_screens(k) {
            return;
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
