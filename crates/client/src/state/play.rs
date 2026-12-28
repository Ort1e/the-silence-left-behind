//! The fight moving on: the clock, the player's action or the enemy's step, and the clicks that meet events still
//! being shown.

use super::Fight;
use crate::layout::Effect;
use crate::stage;
use crate::target::{Go, RunGo, Target};
use presenter::Cue;
use presenter::Who;
use presenter::Window;
use presenter::text::Ask;

/// What moves the fight on.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Step {
    /// The player plays the action at this index of `legal_actions()`: the only way to act.
    Act(usize),
    /// One step of the enemy turn.
    Enemy,
}

impl Fight {
    /// Shows the events that are due, then runs the enemy turn once nothing is left to show.
    pub fn tick(&mut self, now: f64) {
        if self.frozen() {
            return;
        }
        let speed = self.session.speed;
        self.playback
            .run(self.session.bout.table(), speed, now, &mut self.rev);
        let done = !self.playback.playing() && self.over();
        if done && self.session.ends_by_itself() {
            if self.playback.banner_over(now) {
                self.go(Go::Run(RunGo::Continue));
            }
            return;
        }
        if self.playback.playing() || !self.session.bout.busy() || self.session.mirror.watching() {
            return;
        }
        if self.playback.pause_over(speed, now) {
            self.play(Step::Enemy);
        }
    }

    /// Takes the step, then shows what it did.
    pub(crate) fn play(&mut self, step: Step) {
        match step {
            Step::Act(index) => self.session.apply(index),
            Step::Enemy => {
                self.flush();
                self.session.next();
            }
        }
        self.follow(matches!(step, Step::Act(_)));
    }

    /// The session moved on in the same fight: what it did waits to be shown. `own`: it answers the player.
    pub(super) fn follow(&mut self, own: bool) {
        self.refresh();
        self.playback.set_own(own);
        self.intake();
    }

    /// The rest of the enemy turn at once, up to the next response window.
    pub(super) fn skip_enemy(&mut self) {
        self.flush();
        while self.session.bout.busy() {
            self.play(Step::Enemy);
            self.flush();
        }
    }

    /// No animation from now on; the enemy turn waits for "Next".
    pub fn make_instant(&mut self) {
        self.playback.set_instant(true);
        self.session.speed = presenter::Speed::Manual;
        self.flush();
    }

    /// The next events are animated again.
    pub fn animate(&mut self) {
        self.playback.set_instant(false);
        self.session.speed = self.session.settings().speed;
    }

    pub fn instant(mut self) -> Fight {
        self.make_instant();
        self
    }

    /// The session was driven from outside (the `shot` example): back in step with it.
    pub fn resync(&mut self) {
        self.refresh();
        self.intake();
    }

    pub(super) fn open_stage(&mut self) {
        let events = self.session.bout.take_events();
        let table = self.session.bout.table();
        self.playback.open(table, events, self.layout);
        let Some(g) = self.session.bout.table() else {
            return;
        };
        if let Some((id, name, acts)) = g.entrance(self.session.voice()) {
            let pace = stage::pace(self.session.speed, self.playback.stage().turn);
            self.playback
                .start_effect(Effect::Entrance { id, name, acts }, Cue::Act, pace);
        }
        if self.playback.is_instant() {
            self.flush();
        }
    }

    /// A fight whose board was placed with no event (a demonstration): shown as it is.
    pub(super) fn open_placed(&mut self) {
        let table = self.session.bout.table();
        self.playback.open(table, Vec::new(), self.layout);
        if let Some(g) = self.session.bout.table() {
            self.playback.place(g);
        }
    }

    fn intake(&mut self) {
        let events = self.session.bout.take_events();
        self.playback.queue(events);
        if self.playback.is_instant() {
            self.flush();
        }
    }

    /// Shows everything that waits, at once.
    pub fn flush(&mut self) {
        self.playback
            .flush(self.session.bout.table(), &mut self.rev);
    }

    /// Before a click on `t`: finishes what is being shown. False if the click must do no more:
    /// it was aimed at something else than what is there now.
    pub(super) fn ready(&mut self, t: Target) -> bool {
        let anytime = matches!(
            t,
            Target::Speed
                | Target::Answers
                | Target::Mute
                | Target::Pile(_)
                | Target::NewFight
                | Target::Replay
                | Target::Skip
        );
        if anytime || !self.playback.playing() {
            return true;
        }
        let own = self.playback.own();
        let before = self.playback.stage().card(t).map(|c| c.id);
        self.flush();
        let asked = self.session.bout.table().is_none_or(|g| g.asks());
        own && !asked
            && match t {
                Target::Hand(_) | Target::Field(..) => {
                    before.is_some() && self.playback.stage().card(t).map(|c| c.id) == before
                }
                Target::EndTurn | Target::Power => true,
                _ => false,
            }
    }

    /// The attack waiting for an answer, once it is shown.
    pub fn attack_window(&self) -> Option<(usize, Option<usize>)> {
        match self.session.bout.table()?.window() {
            Some(Window::Attack { attacker, target }) if !self.playback.playing() => {
                Some((*attacker, *target))
            }
            _ => None,
        }
    }

    /// Is an attack declared and not resolved?
    pub fn attack_pending(&self) -> bool {
        self.playback.playing()
            || self
                .session
                .bout
                .table()
                .is_some_and(|g| g.window().is_some() || g.prompting())
    }

    /// What is being shown.
    pub(super) fn telling(&self) -> String {
        match (&self.playback.stage().telling, self.playback.stage().turn) {
            (Some(t), _) => self.session.say(t.clone()),
            (None, Some(Who::Enemy)) => self.session.say(Ask::EnemyTurn),
            (None, Some(Who::Player)) => self.session.say(Ask::YourTurn),
            (None, None) => String::new(),
        }
    }
}
