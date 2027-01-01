//! A click on a screen: what it does, and whether it can be made (`can`). Both come from
//! the same match, so they can't disagree.

use super::super::Fight;
use crate::target::{Go, OverGo, Route, RunGo, SetupGo};
use presenter::Screen;
use presenter::nav::Sheet;

/// What a click does.
pub(crate) type Act = Box<dyn FnOnce(&mut Fight)>;

/// The click's effect, if it can be made.
pub(crate) fn when(ok: bool, act: impl FnOnce(&mut Fight) + 'static) -> Option<Act> {
    ok.then(|| Box::new(act) as Act)
}

impl Fight {
    /// What clicking this does now. `None`: it can't be clicked.
    fn action(&self, go: Go) -> Option<Act> {
        if self.session.mirror.watching() && !self.replay_allows(go) {
            return None;
        }
        let answer = matches!(
            go,
            Go::Over(OverGo::AbandonYes) | Go::Over(OverGo::AbandonNo)
        );
        if self.session.nav.has(Sheet::Abandon) && !answer {
            return None;
        }
        match go {
            Go::Run(g) => self.run_action(g),
            Go::Over(g) => self.over_action(g),
            Go::Nav(g) => self.nav_action(g),
            Go::Set(g) => self.option_action(g),
            Go::Setup(g) => self.setup_action(g),
            Go::Challenge(g) => self.challenge_action(g),
            Go::Watch(w) => self.replay_action(w),
            Go::Route(r) => self.route_action(r),
        }
    }

    /// Can this be clicked now?
    pub fn can(&self, go: Go) -> bool {
        self.action(go).is_some()
    }

    pub(crate) fn go(&mut self, go: Go) {
        let Some(act) = self.action(go) else { return };
        self.touched();
        let menu_was_open = self.session.nav.has(Sheet::RunMenu);
        if go != Go::Over(OverGo::RunMenu) {
            self.session.nav.close(Sheet::RunMenu);
        }
        let before = self.session.screen;
        let practicing = self.session.mirror.practicing();
        act(self);
        self.menu_return(go, menu_was_open);
        // The run's deck and the journal stay with the screen they were opened on.
        if self.session.screen != before {
            self.session.nav.close_reading();
            self.session.nav.close(Sheet::OptionsPick);
        }
        if practicing && !self.session.mirror.practicing() {
            self.end_replay();
        }
        let starts = matches!(
            go,
            Go::Run(RunGo::Node(_))
                | Go::Setup(SetupGo::StartFight)
                | Go::Run(RunGo::ChangePowers)
                | Go::Route(Route::Replay)
        );
        if starts && self.session.screen == Screen::Fight {
            self.opened();
            self.playback.cut();
        }
    }
}
