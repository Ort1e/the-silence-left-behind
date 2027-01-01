//! Watching Mirror Bot: the clock that makes it play, its controls, and what the player may still do meanwhile.
//! The session plays the moves (`presenter/src/session/watch.rs`).

use super::Fight;
use super::screens::{Act, when};
use crate::slice::Slice;
use crate::stage;
use crate::target::{Go, NavGo, OptionGo, OverGo, RunGo, Watch};
use presenter::nav::Sheet;
use presenter::{Screen, Speed};
use std::time::Duration;

/// What skipping a fight takes of a frame (one decision of the bot may take longer).
const SHARE: Duration = Duration::from_millis(12);

/// Seconds on a screen between two fights, before the bot goes on; longer while its pick is marked.
const STOP: f64 = 0.9;
const PICK: f64 = 2.5;

/// The replay's controls.
pub struct Replay {
    paused: bool,
    /// Its own pace, not the enemy turn's setting (which may wait for a click).
    speed: Speed,
    /// The fight on screen is played to its end as fast as it can.
    skipping: bool,
    /// Clock time of the bot's next move.
    at: Option<f64>,
}

impl Default for Replay {
    fn default() -> Replay {
        Replay {
            paused: false,
            speed: Speed::Normal,
            skipping: false,
            at: None,
        }
    }
}

impl Replay {
    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn speed(&self) -> Speed {
        self.speed
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// Slow, normal, fast, and slow again.
    fn next_speed(&mut self) -> Speed {
        self.speed = match self.speed {
            Speed::Slow => Speed::Normal,
            Speed::Normal => Speed::Fast,
            Speed::Fast | Speed::Manual => Speed::Slow,
        };
        self.speed
    }

    /// The controls of a replay just started: the speed of the last one.
    fn restart(&mut self) {
        *self = Replay {
            speed: self.speed,
            ..Replay::default()
        };
    }

    /// Nothing is skipped, and no move is waited for.
    fn stop(&mut self) {
        self.skipping = false;
        self.at = None;
    }

    /// Is the bot's next move due at `now`? In a fight it follows what is shown (`playing`); elsewhere
    /// the screen is looked at, longer while its pick is marked.
    fn due(&mut self, now: f64, fighting: bool, playing: bool, marked: bool) -> bool {
        if self.paused || (fighting && playing) {
            self.at = None;
            return false;
        }
        let wait = if fighting {
            stage::pause(self.speed).unwrap_or_default()
        } else {
            let pace = match self.speed {
                Speed::Slow => 1.5,
                Speed::Fast => 0.5,
                Speed::Normal | Speed::Manual => 1.0,
            };
            pace * if marked { PICK } else { STOP }
        };
        match self.at {
            None => self.at = Some(now + wait),
            Some(at) if now >= at => {
                self.at = None;
                return true;
            }
            Some(_) => {}
        }
        false
    }
}

impl Fight {
    /// While watching, only what reads the game or sets the sound and the window.
    pub(super) fn replay_allows(&self, go: Go) -> bool {
        match go {
            Go::Nav(NavGo::Back) => [Sheet::Options, Sheet::Help, Sheet::Guide]
                .iter()
                .any(|&sheet| self.session.nav.has(sheet)),
            _ => matches!(
                go,
                Go::Watch(_)
                    | Go::Over(OverGo::Deck)
                    | Go::Over(OverGo::Log)
                    | Go::Over(OverGo::Relics)
                    | Go::Over(OverGo::Traveler)
                    | Go::Run(RunGo::Tree)
                    | Go::Run(RunGo::TreePower(_))
                    | Go::Over(OverGo::LogPage(_))
                    | Go::Over(OverGo::Look(_))
                    | Go::Over(OverGo::RunMenu)
                    | Go::Over(OverGo::OptionsPick(_))
                    | Go::Nav(NavGo::Options)
                    | Go::Nav(NavGo::Controls)
                    | Go::Nav(NavGo::Guide)
                    | Go::Nav(NavGo::GuideAt(_))
                    | Go::Nav(NavGo::GuideSection(_) | NavGo::GuideContents | NavGo::GuideCover)
                    | Go::Set(OptionGo::Language)
                    | Go::Set(OptionGo::Volume(_))
                    | Go::Set(OptionGo::MusicVolume(_))
                    | Go::Set(OptionGo::Mute)
                    | Go::Set(OptionGo::Fullscreen(_))
                    | Go::Set(OptionGo::Analytics(_))
            ),
        }
    }

    /// Is the bot's run on screen, with nothing over it?
    pub fn replay_shown(&self) -> bool {
        let over = self.deck_over()
            || self.log_over()
            || self.relics_over()
            || self.traveler_over()
            || self.session.nav.has(Sheet::Report);
        self.session.mirror.watching() && self.session.screen.in_run() && !over
    }

    pub(super) fn replay_action(&self, w: Watch) -> Option<Act> {
        let s = &self.session;
        match w {
            Watch::Start => when(s.can_watch(), |f| {
                f.session.start_watch();
                f.new_replay();
            }),
            Watch::Pause => when(s.mirror.watching(), |f| f.replay.toggle_pause()),
            Watch::Speed => when(s.mirror.watching(), |f| {
                f.session.speed = f.replay.next_speed();
            }),
            Watch::Skip => {
                let fighting = s.mirror.watching() && s.screen == Screen::Fight;
                when(fighting && !self.replay.skipping, |f| {
                    f.replay.skipping = true
                })
            }
            Watch::Stop => when(s.mirror.watching() || s.demoing(), |f| {
                let back_to_guide = f.session.demo_returns_to_guide();
                if f.session.tutorialing() {
                    f.session.end_tutorial();
                } else if f.session.demoing() {
                    f.session.leave_demo();
                } else {
                    f.session.stop_watch();
                }
                f.end_replay();
                // Ending the replay cleared the overlays: a demo from the guide reopens it.
                if back_to_guide {
                    f.session.open_guide();
                }
            }),
        }
    }

    /// A replay just started: its controls, and its pace for the fight.
    pub(crate) fn new_replay(&mut self) {
        self.replay.restart();
        self.session.speed = self.replay.speed;
    }

    /// Lets Mirror Bot play: a move once the last one is shown and has been looked at.
    pub fn watch_tick(&mut self, now: f64) {
        if !self.replay_shown() || self.run_menu_over() {
            self.replay.at = None;
            return;
        }
        // The options may have changed it.
        self.session.speed = self.replay.speed;
        if self.replay.skipping {
            return self.skip_fight();
        }
        let fighting = self.session.screen == Screen::Fight;
        let playing = self.playback.playing();
        let marked = self.session.mirror.watch_pick_shown();
        if self.replay.due(now, fighting, playing, marked) {
            self.watch_move();
        }
    }

    /// The rest of the fight, a part of it each frame.
    fn skip_fight(&mut self) {
        let mut slice = Slice::of(SHARE);
        while self.session.mirror.watching() && self.session.screen == Screen::Fight {
            self.flush();
            self.watch_move();
            self.flush();
            if slice.spent() {
                return;
            }
        }
        self.replay.skipping = false;
    }

    fn watch_move(&mut self) {
        let before = self.session.screen;
        let _ = self.session.watch_step();
        self.touched();
        if !self.session.mirror.watching() {
            return self.end_replay();
        }
        let after = self.session.screen;
        if after == Screen::Fight {
            if before == Screen::Fight {
                self.follow(false);
            } else {
                self.opened();
                self.playback.cut();
            }
        } else if after != before {
            self.session.nav.close_reading();
            self.playback.cut();
        }
    }

    /// Back from a replay or a practice fight: nothing of its last fight goes on.
    pub(super) fn end_replay(&mut self) {
        self.replay.stop();
        self.playback.halt();
        self.session.speed = self.session.settings().speed;
        self.opened();
    }
}
