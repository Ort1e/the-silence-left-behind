//! What is being shown: the events waiting on the clock, the board as far as they got, and the effects and sounds
//! they started. The session is ahead of it; `Fight` hands it the table to read.

use super::revision::Revision;
use crate::layout::{Effect, Layout, Stage};
use crate::stage;
use presenter::view::{EventView, OddsView, Table};
use presenter::{Cue, Speed};
use std::collections::VecDeque;

/// How long "Victory!" or "Defeat." stays over the board before the result screen.
const BANNER_SECONDS: f64 = 2.0;

/// The least a card stays on a played spot, at normal speed: time to read its name.
const SHOWN_SECONDS: f64 = 1.2;

/// An event's roll: its two sides, and the one that came up.
#[derive(Debug, Clone, PartialEq)]
pub struct Roll {
    pub odds: OddsView,
    pub good: bool,
}

#[derive(Default)]
pub struct Playback {
    /// The board as shown, behind the game while events are waiting.
    stage: Stage,
    queue: VecDeque<EventView>,
    /// Clock time of the next event.
    next_at: f64,
    /// What waits is the answer to the player's own action.
    own: bool,
    /// The last event isn't over: the stage isn't settled.
    unsettled: bool,
    /// No animation: events are shown at once (tests, pictures).
    instant: bool,
    effects: Vec<Effect>,
    cues: Vec<Cue>,
    /// An event's roll on screen.
    roll: Option<Roll>,
    /// What moves on screen must stop: the events were all shown at once.
    cut: bool,
    /// When the banner of a finished run fight gives way to its result screen.
    leaves_at: Option<f64>,
    /// No card leaves a played spot before this: the last one put there has been seen long enough.
    shown_until: f64,
}

impl Playback {
    pub fn stage(&self) -> &Stage {
        &self.stage
    }

    #[cfg(test)]
    pub(crate) fn stage_mut(&mut self) -> &mut Stage {
        &mut self.stage
    }

    #[cfg(test)]
    pub(crate) fn next_at(&self) -> f64 {
        self.next_at
    }

    pub(super) fn set_layout(&mut self, layout: Layout) {
        self.stage.layout = layout;
    }

    /// Something is still being shown: no question is asked yet.
    pub fn playing(&self) -> bool {
        self.unsettled
    }

    pub fn is_instant(&self) -> bool {
        self.instant
    }

    pub(super) fn set_instant(&mut self, instant: bool) {
        self.instant = instant;
    }

    /// Is what waits the answer to the player's own action?
    pub(super) fn own(&self) -> bool {
        self.own
    }

    pub(super) fn set_own(&mut self, own: bool) {
        self.own = own;
    }

    /// What moves on screen must stop.
    pub(crate) fn cut(&mut self) {
        self.cut = true;
    }

    pub fn roll(&self) -> Option<&Roll> {
        self.roll.as_ref()
    }

    pub(super) fn start_roll(&mut self, roll: Roll) {
        if !self.instant {
            self.roll = Some(roll);
        }
    }

    /// The roll is shown: its sound. False if none was on.
    pub(super) fn end_roll(&mut self) -> bool {
        let Some(roll) = self.roll.take() else {
            return false;
        };
        self.cues
            .push(if roll.good { Cue::Win } else { Cue::Damage });
        true
    }

    /// The sounds and the effects to start, and whether the running ones must stop first.
    pub fn take_effects(&mut self) -> (bool, Vec<Effect>, Vec<Cue>) {
        (
            std::mem::take(&mut self.cut),
            std::mem::take(&mut self.effects),
            std::mem::take(&mut self.cues),
        )
    }

    /// Nothing of what was being shown goes on.
    pub(super) fn halt(&mut self) {
        self.queue.clear();
        self.effects.clear();
        self.roll = None;
        self.unsettled = false;
        self.cut = true;
    }

    /// Another fight (or none): forgets what waited, and builds its board from the first events.
    pub(super) fn open(&mut self, table: Option<Table>, events: Vec<EventView>, layout: Layout) {
        self.effects.clear();
        self.cues.clear();
        self.queue.clear();
        self.unsettled = false;
        self.leaves_at = None;
        self.shown_until = 0.0;
        let Some(g) = table else {
            return;
        };
        self.stage = Stage::opening(g, &events);
        self.stage.layout = layout;
        self.queue = events.into();
        self.unsettled = true;
        self.own = false;
        self.next_at = 0.0;
    }

    /// The stage takes the board as it is.
    pub(super) fn place(&mut self, g: Table<'_>) {
        self.stage.place(g);
        self.unsettled = false;
    }

    /// An effect that starts now, not from an event, with its sound. The boss
    /// title card holds the opening events back while it is on screen.
    pub(super) fn start_effect(&mut self, effect: Effect, cue: Cue, pace: f64) {
        if matches!(effect, Effect::Entrance { .. }) {
            self.next_at += f64::from(stage::ENTRANCE_SECONDS) * pace;
        }
        self.effects.push(effect);
        self.cues.push(cue);
    }

    /// New events to show after those waiting.
    pub(super) fn queue(&mut self, events: Vec<EventView>) {
        // Nothing happened: nothing to wait for.
        self.unsettled |= !events.is_empty();
        self.queue.extend(events);
    }

    /// Has the banner of the finished fight been up long enough? Its clock starts at the first call.
    pub(super) fn banner_over(&mut self, now: f64) -> bool {
        let wait = if self.instant { 0.0 } else { BANNER_SECONDS };
        now >= *self.leaves_at.get_or_insert(now + wait)
    }

    /// Shows the events that are due at `now`. `rev` is bumped at each change.
    pub(super) fn run(&mut self, table: Option<Table>, speed: Speed, now: f64, rev: &mut Revision) {
        let done = table.is_some_and(|g| !g.resolving());
        let lingers = done && self.stage.has_copy() && now < self.shown_until;
        if self.unsettled && self.queue.is_empty() && now >= self.next_at && !lingers {
            self.settle(table, rev);
        }
        if !self.queue.is_empty() && now - self.next_at > 0.25 {
            // Nothing was waiting, or a slow frame.
            self.next_at = now;
        }
        while now >= self.next_at {
            let Some(e) = self.queue.front() else {
                break;
            };
            if self.next_at < self.shown_until && self.stage.takes_off_show(e) {
                self.next_at = self.shown_until;
                continue;
            }
            let Some(e) = self.queue.pop_front() else {
                break;
            };
            let pace = stage::pace(speed, self.stage.turn);
            let before = self.stage.on_show();
            let secs = self.show(table, &e, true, rev);
            let new = self.stage.on_show().iter().any(|id| !before.contains(id));
            if new {
                self.shown_until = self.next_at + SHOWN_SECONDS * pace;
            }
            self.next_at += secs * pace;
        }
    }

    /// Has the pause before the next enemy step passed? If so, it starts now.
    pub(super) fn pause_over(&mut self, speed: Speed, now: f64) -> bool {
        let over = stage::pause(speed).is_some_and(|pause| now >= self.next_at + pause);
        if over {
            self.next_at = now;
        }
        over
    }

    /// Shows everything that waits, at once.
    pub(super) fn flush(&mut self, table: Option<Table>, rev: &mut Revision) {
        if !self.playing() {
            return;
        }
        self.effects.clear();
        while let Some(e) = self.queue.pop_front() {
            let _ = self.show(table, &e, false, rev);
        }
        // One sound for all of it.
        self.cues = self.cues.iter().copied().max().into_iter().collect();
        self.cut = true;
        self.next_at = 0.0;
        self.shown_until = 0.0;
        self.settle(table, rev);
    }

    /// Shows one event. Returns how long it lasts.
    fn show(
        &mut self,
        table: Option<Table>,
        e: &EventView,
        effects: bool,
        rev: &mut Revision,
    ) -> f64 {
        let Some(g) = table else {
            return 0.0;
        };
        let held = stage::passes_through(e, &self.queue);
        let fx = self.stage.apply(g, e);
        if let Some(card) = held {
            self.stage.hold(card);
        }
        if effects {
            self.effects.extend(fx);
        }
        self.cues.extend(e.cue());
        rev.bump();
        // No stop on the way: the next move is its one flight.
        if held.is_some() {
            0.0
        } else {
            stage::seconds(e)
        }
    }

    fn settle(&mut self, table: Option<Table>, rev: &mut Revision) {
        if let Some(g) = table {
            self.stage.settle(g);
        }
        self.unsettled = false;
        rev.bump();
    }
}
