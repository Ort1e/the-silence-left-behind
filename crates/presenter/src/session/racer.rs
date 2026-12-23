//! Mirror Bot plays beside the game: on a thread, or (the web build has none) a step at each `mirror_tick`.
//! What it still owes is read from the save, so a game closed too soon only has it played again.

use super::Session;
use duel_core::Content;
use duel_core::Limits;
use duel_core::mirror::TrailStep;
use duel_core::run::challenge::{Challenge, RunResult, Stamp};

/// Does Mirror Bot play on its own thread? If not, it only moves on `mirror_tick`.
pub const THREADED: bool = cfg!(not(target_arch = "wasm32"));

/// How `play` looks for the bot's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Wait {
    /// Takes what is ready, at once.
    Poll,
    /// Until the bot is done: no timer, so the end does not depend on the machine's speed.
    Result,
}

/// Its result, and what it did.
type Played = Result<(RunResult, Vec<TrailStep>), String>;

#[derive(Default)]
pub(super) struct Racer {
    pub(super) task: Option<Task>,
    /// Runs the bot could not play: not tried again.
    pub(super) failed: Vec<Challenge>,
    /// Plays a step at each call instead of on a thread: tests, where a thread's timing would change the frames.
    pub(super) inline: bool,
}

impl Racer {
    /// A step, or a wait, of the run `of`, started if it wasn't the one played; its end only once.
    pub(super) fn play(
        &mut self,
        c: &Content,
        of: &Challenge,
        limits: Limits,
        wait: Wait,
    ) -> Option<Played> {
        if self.task.as_ref().is_none_or(|t| t.of != *of) {
            let player = Player::start(c, of, limits, self.inline);
            self.task = Some(Task {
                of: of.clone(),
                player,
            });
        }
        let played = self.task.as_mut().and_then(|t| t.player.poll(c, wait))?;
        self.task = None;
        Some(played)
    }
}

pub(super) struct Task {
    of: Challenge,
    player: Player,
}

/// The thread playing one run, or (the web build has none; tests don't want one) the run played by the caller.
enum Player {
    #[cfg(not(target_arch = "wasm32"))]
    Thread(threaded::Player),
    Inline(inline::Player),
}

impl Player {
    fn start(c: &Content, of: &Challenge, limits: Limits, inline: bool) -> Player {
        #[cfg(not(target_arch = "wasm32"))]
        if !inline {
            return Player::Thread(threaded::Player::start(c, of, limits));
        }
        let _ = inline;
        Player::Inline(inline::Player::start(c, of, limits))
    }

    fn poll(&mut self, c: &Content, wait: Wait) -> Option<Played> {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Player::Thread(p) => p.poll(c, wait),
            Player::Inline(p) => p.poll(c, wait),
        }
    }
}

impl Session {
    /// The runs Mirror Bot has yet to play: the one in progress or saved, then the records, newest first.
    fn wanted(&self) -> Option<Challenge> {
        let now = Stamp::now(&self.content);
        let save = &self.keeper.save.challenge;
        let runs = self.flow.challenge().into_iter().chain(&save.racing);
        let runs = runs.filter(|c| c.mirror.is_none()).cloned();
        let records = save.records.iter().rev();
        let records = records
            .filter(|r| r.mirror.is_none())
            .map(|r| r.challenge());
        runs.chain(records)
            .find(|c| c.stamp == now && self.mirror.can_play(c))
    }

    /// Is there a run Mirror Bot has yet to play?
    pub fn mirror_busy(&self) -> bool {
        self.wanted().is_some()
    }

    /// Lets Mirror Bot go on: true when a result came, to draw again.
    pub fn mirror_tick(&mut self) -> bool {
        self.mirror_step(Wait::Poll)
    }

    /// Like `mirror_tick`, but waits for the result (a thread only: the web build plays a step).
    pub fn mirror_wait(&mut self) -> bool {
        self.mirror_step(Wait::Result)
    }

    fn mirror_step(&mut self, wait: Wait) -> bool {
        let Some(of) = self.wanted() else {
            self.mirror.rest();
            return false;
        };
        let Some(played) = self.mirror.race(&self.content, &of, wait) else {
            return false;
        };
        match played {
            Ok((result, trail)) => self.mirror_done(&of, result, trail),
            Err(e) => {
                self.mirror.give_up(of);
                self.error = Some(e);
            }
        }
        true
    }

    /// Writes the bot's result wherever that run is waiting for it.
    fn mirror_done(&mut self, of: &Challenge, result: RunResult, trail: Vec<TrailStep>) {
        let save = &mut self.keeper.save.challenge;
        for c in self
            .flow
            .challenge_mut()
            .into_iter()
            .chain(&mut save.racing)
        {
            if *c == *of {
                c.mirror = Some(result);
                c.mirror_trail = trail.clone();
            }
        }
        for r in &mut save.records {
            if r.mirror.is_none() && r.challenge() == *of {
                r.mirror = Some(result);
                r.mirror_trail = trail.clone();
            }
        }
        self.keeper.write();
        self.refresh_record();
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod threaded {
    use super::{Challenge, Content, Limits, Played, Wait};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{Receiver, TryRecvError, channel};
    use std::sync::{Arc, Mutex, PoisonError};

    /// The thread playing one run; dropped, it stops after its move.
    pub struct Player {
        /// Behind a lock only so the session may be shared between threads.
        result: Mutex<Receiver<Played>>,
        stop: Arc<AtomicBool>,
    }

    impl Player {
        pub fn start(c: &Content, of: &Challenge, limits: Limits) -> Player {
            let (send, result) = channel();
            let stop = Arc::new(AtomicBool::new(false));
            let (c, of, stopped) = (c.clone(), of.clone(), stop.clone());
            std::thread::spawn(move || {
                let mut job = match of.job(&c, limits) {
                    Ok(job) => job,
                    Err(e) => return send.send(Err(e)),
                };
                while !stopped.load(Ordering::Relaxed) {
                    match job.step(&c) {
                        Ok(None) => {}
                        Ok(Some(result)) => return send.send(Ok((result, job.take_trail()))),
                        Err(e) => return send.send(Err(e)),
                    }
                }
                Ok(())
            });
            Player {
                result: Mutex::new(result),
                stop,
            }
        }

        pub fn poll(&mut self, _: &Content, wait: Wait) -> Option<Played> {
            let result = self
                .result
                .get_mut()
                .unwrap_or_else(PoisonError::into_inner);
            let stopped = || Some(Err("Mirror Bot stopped".to_owned()));
            match wait {
                Wait::Poll => match result.try_recv() {
                    Ok(played) => Some(played),
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => stopped(),
                },
                Wait::Result => result.recv().map_or_else(|_| stopped(), Some),
            }
        }
    }

    impl Drop for Player {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Relaxed);
        }
    }
}

mod inline {
    use super::{Challenge, Content, Limits, Played, Wait};
    use duel_core::mirror::Job;

    /// One run, a move at each `poll` (all of them for `Wait::Result`): the same moves at the same calls, on any machine.
    pub struct Player(Result<Box<Job>, String>);

    impl Player {
        pub fn start(c: &Content, of: &Challenge, limits: Limits) -> Player {
            Player(of.job(c, limits).map(Box::new))
        }

        pub fn poll(&mut self, c: &Content, wait: Wait) -> Option<Played> {
            let job = match &mut self.0 {
                Ok(job) => job,
                Err(e) => return Some(Err(e.clone())),
            };
            loop {
                match job.step(c).transpose() {
                    Some(played) => {
                        return Some(played.map(|result| (result, job.take_trail())));
                    }
                    None if wait == Wait::Poll => return None,
                    None => {}
                }
            }
        }
    }
}
