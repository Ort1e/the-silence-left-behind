//! Mirror Bot: its strength, its own runs played beside the game, and the one being watched.

use super::bout::SetAside;
use super::{Leg, RouteStop, RouteView, journal, racer};
use duel_core::mirror::{Brain, Choice, FightBrain, TrailStep};
use duel_core::run::challenge::{Challenge, RunResult};
use duel_core::run::{NodeRef, Run};
use duel_core::{Content, Limits};

#[derive(Default)]
pub struct MirrorBot {
    /// The route of the record opened.
    route: Option<RouteView>,
    /// Mirror Bot's strength: full, but in tests.
    limits: Limits,
    /// Mirror Bot's run being watched, from a record.
    watch: Option<Box<Watch>>,
    /// Mirror Bot playing, beside the game.
    racer: racer::Racer,
}

impl MirrorBot {
    pub fn route(&self) -> Option<&RouteView> {
        self.route.as_ref()
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Weakens Mirror Bot, for tests.
    pub fn set_limits(&mut self, limits: Limits) {
        self.limits = limits;
    }

    /// Is Mirror Bot playing on screen?
    pub fn watching(&self) -> bool {
        self.watch
            .as_ref()
            .is_some_and(|w| w.kind != Kind::Practice)
    }

    /// Is the player playing a fight of a record again?
    pub fn practicing(&self) -> bool {
        self.watch
            .as_ref()
            .is_some_and(|w| w.kind == Kind::Practice)
    }

    /// Is a pick of the bot marked on its screen, not made yet?
    pub fn watch_pick_shown(&self) -> bool {
        let bot = self.watch.as_ref().and_then(|w| w.bot.as_ref());
        bot.is_some_and(|b| b.shown.is_some())
    }

    pub fn route_leg(&mut self, leg: usize) {
        if let Some(r) = self.route.as_mut().filter(|r| leg < r.legs.len()) {
            r.leg = leg;
            r.stop = None;
        }
    }

    /// Picks the stop at `node` of the biome shown, if the route went there.
    pub fn route_pick(&mut self, node: NodeRef) {
        let Some(r) = &mut self.route else { return };
        let stops = r.legs.get(r.leg).map(|l| &l.stops);
        r.stop = stops.and_then(|s| s.iter().position(|s| s.node == node));
    }

    /// The stop picked on the route shown, and its map.
    pub fn picked_stop(&self) -> Option<(&Leg, &RouteStop)> {
        let r = self.route.as_ref()?;
        let leg = r.legs.get(r.leg)?;
        Some((leg, leg.stops.get(r.stop?)?))
    }

    pub(super) fn show_route(&mut self, route: Option<RouteView>) {
        self.route = route;
    }

    /// Is the run on screen a record's, nothing of it to be kept?
    pub(super) fn detached(&self) -> bool {
        self.watch.is_some()
    }

    /// The watch in progress: of the bot's run, one of its fights, or a practice.
    pub(super) fn watch_kind(&self) -> Option<Kind> {
        self.watch.as_ref().map(|w| w.kind)
    }

    pub(super) fn start_watch(&mut self, watch: Watch) {
        self.watch = Some(Box::new(watch));
    }

    /// The watch is over: what the session held of the player's run.
    pub(super) fn end_watch(&mut self) -> Option<Stash> {
        self.watch.take().map(|w| w.mine)
    }

    /// The bot out of its watch, while it acts.
    pub(super) fn take_bot(&mut self) -> Option<Box<Bot>> {
        self.watch.as_mut()?.bot.take()
    }

    /// Back into the watch; dropped if the watch ended meanwhile.
    pub(super) fn put_bot(&mut self, bot: Box<Bot>) {
        if let Some(watch) = &mut self.watch {
            watch.bot = Some(bot);
        }
    }

    /// Can this run still be played beside the game?
    pub(super) fn can_play(&self, of: &Challenge) -> bool {
        !self.racer.failed.contains(of)
    }

    /// Nothing to play beside the game.
    pub(super) fn rest(&mut self) {
        self.racer.task = None;
    }

    /// Goes on playing `of` beside the game: its result and what it did, once it is over.
    pub(super) fn race(
        &mut self,
        c: &Content,
        of: &Challenge,
        wait: racer::Wait,
    ) -> Option<Result<(RunResult, Vec<TrailStep>), String>> {
        self.racer.play(c, of, self.limits, wait)
    }

    /// Does Mirror Bot play on its own thread, beside the frames?
    pub fn threaded(&self) -> bool {
        super::racer::THREADED && !self.racer.inline
    }

    /// Does Mirror Bot move only when asked (`mirror_wait`)? Tests: no thread, no step per frame.
    pub fn on_call(&self) -> bool {
        self.racer.inline
    }

    /// Tests: the bot moves only when asked.
    pub(super) fn set_inline(&mut self) {
        self.racer.inline = true;
    }

    pub(super) fn give_up(&mut self, of: Challenge) {
        self.racer.failed.push(of);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// Mirror Bot's whole run.
    Run,
    /// One of its fights.
    Fight,
    /// One of the player's fights, played again.
    Practice,
}

/// A record's run on screen, in the place of the player's.
pub(super) struct Watch {
    pub(super) kind: Kind,
    /// Taken out while it acts; the watch itself stays, for the guards. None in practice.
    pub(super) bot: Option<Box<Bot>>,
    pub(super) mine: Stash,
}

/// Mirror Bot, where it is in the run.
pub(super) struct Bot {
    pub(super) brain: Brain,
    pub(super) fight: Option<FightBrain>,
    /// A choice highlighted on its screen, made at the next step.
    pub(super) shown: Option<Choice>,
}

/// What the session held of the player's run.
pub(super) struct Stash {
    pub(super) run: Option<Run>,
    pub(super) seed: u64,
    pub(super) fight: SetAside,
    pub(super) record: journal::Record,
}
