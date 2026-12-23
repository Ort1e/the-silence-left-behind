//! What the screens around Mirror Bot do, and the frames Mirror Bot plays in.

use super::Fight;
use super::screens::{Act, when};
use crate::slice::Slice;
use crate::target::ChallengeGo;
use presenter::Screen;
use std::time::Duration;

/// Mirror Bot's share of a frame where it has no thread (one of its decisions may take longer).
const SHARE: Duration = Duration::from_millis(4);

impl Fight {
    /// Is the new run's setup on screen?
    pub(super) fn setting_run(&self) -> bool {
        self.session.screen == Screen::NewRun
    }

    pub(super) fn challenge_action(&self, go: ChallengeGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let records = on(Screen::ChallengeRecords);
        match go {
            ChallengeGo::Daily => when(on(Screen::Menu), |f| f.session.start_daily(now())),
            ChallengeGo::CopyDaily => when(on(Screen::ChallengeOver), |f| {
                let line = f.session.flow.challenge_over().map(|o| o.record.clone());
                let line = line.and_then(|r| f.session.daily_line(&r, crate::VERSION));
                if let Some(line) = line {
                    f.session.pages.ask_copy(line);
                }
            }),
            ChallengeGo::Records => when(on(Screen::Menu), |f| f.session.open_records()),
            ChallengeGo::Record(i) => when(
                records && i < s.keeper.save.challenge.records.len(),
                move |f| f.session.open_record(i),
            ),
            ChallengeGo::RecordsPage(i) => when(
                records && i != s.pages.records_page() && i < self.records_pages(),
                move |f| f.session.pages.show_records_page(i),
            ),
            ChallengeGo::AskResetRecords => when(records && s.can_reset_challenge(), |f| {
                f.session.ask_challenge_reset();
            }),
            ChallengeGo::ResetRecords => {
                when(on(Screen::ResetChallenge) && s.can_reset_challenge(), |f| {
                    f.session.reset_challenge()
                })
            }
        }
    }

    /// How many records a page holds.
    pub fn records_per_page(&self) -> usize {
        self.layout.pick(5, 3)
    }

    pub fn records_pages(&self) -> usize {
        let all = self.session.keeper.save.challenge.records.len();
        all.div_ceil(self.records_per_page()).max(1)
    }

    /// Lets Mirror Bot go on: beside the game on its thread, or for a part of this frame.
    pub fn play_mirror(&mut self) {
        if self.session.mirror.on_call() {
            return;
        }
        let mut slice = Slice::of(SHARE);
        while self.session.mirror_busy() {
            if self.session.mirror_tick() {
                self.touched();
                return;
            }
            if self.session.mirror.threaded() || slice.spent() {
                return;
            }
        }
    }
}

/// Seconds since 1970, UTC: the daily run's day.
fn now() -> u64 {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_secs())
}
