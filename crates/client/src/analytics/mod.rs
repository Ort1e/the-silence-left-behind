//! Sends the anonymous balance analytics after a finished run (`presenter::analytics`).
//! Mirrors `export/`: the same non-blocking pattern, but posts gzipped JSON bytes instead of
//! a text report. Nothing is sent unless the player accepted analytics in Options or the
//! one-time consent prompt. A failed send stays in the save's queue and is retried on the next
//! change of the queue or the next launch; a run the server refuses for good is dropped. Only the real program has it, not the tests nor the pictures.

#[cfg(not(target_arch = "wasm32"))]
#[path = "native.rs"]
mod system;
#[cfg(target_arch = "wasm32")]
#[path = "web.rs"]
mod system;

use crate::{Playing, Step};
use bevy::prelude::*;
use presenter::analytics::{AnalyticsRun, encode_gzip_jsonl};
use std::sync::{Arc, Mutex, PoisonError};

/// Where analytics are posted: the web version's own server, for every build.
const ANALYTICS_URL: &str = "https://lahoche.com/the_silence_left_behind/analytics.php";

/// How a sending went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reply {
    Sent,
    /// The server will never take this run: it is dropped, or it would hold back the next ones.
    Refused,
    /// No network, a busy or full server: kept for later.
    Later,
}

impl Reply {
    fn of(status: u16) -> Reply {
        match status {
            200..=299 => Reply::Sent,
            400 | 413 => Reply::Refused,
            _ => Reply::Later,
        }
    }
}

/// Where the sending leaves its answer, once it has one.
type Answer = Arc<Mutex<Option<Reply>>>;

/// The analytics being sent: one at a time.
#[derive(Resource, Default)]
struct Outbox {
    /// The run in the air.
    in_flight: Option<(AnalyticsRun, Answer)>,
    /// The queue revision last attempted: a failed send waits for the next change of the queue,
    /// not every frame; a new launch attempts the kept runs once again.
    tried: u64,
}

impl Outbox {
    /// The run and its answer, once it is there.
    fn take_answer(&mut self) -> Option<(AnalyticsRun, Reply)> {
        let (_, answer) = self.in_flight.as_ref()?;
        let reply = answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()?;
        self.in_flight.take().map(|(run, _)| (run, reply))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Outbox>()
        .add_systems(Update, (send, answer).after(Step::Input).before(Step::Draw));
}

fn answer(mut fight: ResMut<Playing>, mut outbox: ResMut<Outbox>) {
    // The answer is consumed silently: analytics have no UI of their own.
    if let Some((run, Reply::Sent | Reply::Refused)) = outbox.take_answer() {
        fight.session.analytics_done(&run);
    }
    // Any other stays queued: the next change of the queue or the next launch retries it.
}

fn send(mut fight: ResMut<Playing>, mut outbox: ResMut<Outbox>) {
    // One at a time: a second run finishing while one is on its way waits.
    if outbox.in_flight.is_some() {
        return;
    }
    let revision = fight.session.analytics_revision();
    if revision == outbox.tried {
        return; // this state was already attempted: a failure waits for the next change
    }
    let Some(run) = fight.session.queued_analytics() else {
        return;
    };
    let Ok(bytes) = encode_gzip_jsonl(&run) else {
        // A run that cannot be encoded is dropped: analytics must never block play.
        fight.session.analytics_done(&run);
        outbox.tried = fight.session.analytics_revision();
        return;
    };
    let answer = Answer::default();
    system::send(ANALYTICS_URL, bytes, answer.clone());
    outbox.in_flight = Some((run, answer));
    outbox.tried = revision;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run() -> AnalyticsRun {
        AnalyticsRun {
            v: "1.0.0".to_owned(),
            data_hash: 1,
            archetype: "dirgewrought".to_owned(),
            outcome: "won".to_owned(),
            floors: 1,
            player_runs: 1,
            player_wins: 1,
            player: String::new(),
            offers: vec![],
            relics: vec![],
            deck: vec![],
            fights: vec![],
        }
    }

    #[test]
    fn an_answer_is_told_once_then_another_run_can_go() {
        let answer = Answer::default();
        let mut outbox = Outbox {
            in_flight: Some((run(), answer.clone())),
            tried: 0,
        };
        assert_eq!(outbox.take_answer(), None, "still on its way");
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(Reply::Later);
        assert_eq!(outbox.take_answer(), Some((run(), Reply::Later)));
        assert_eq!(outbox.take_answer(), None, "told once");
        assert!(outbox.in_flight.is_none(), "the next run can go");
    }

    #[test]
    fn only_a_refusal_for_good_drops_a_run() {
        assert_eq!(Reply::of(201), Reply::Sent);
        for status in [400, 413] {
            assert_eq!(Reply::of(status), Reply::Refused, "{status}");
        }
        for status in [404, 405, 429, 500, 507] {
            assert_eq!(Reply::of(status), Reply::Later, "{status}");
        }
    }
}
