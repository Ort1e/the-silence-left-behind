//! Sends the anonymous balance analytics after a finished run (`presenter::analytics`).
//! Mirrors `export/`: the same non-blocking pattern, but posts gzipped JSON bytes instead of
//! a text report. Nothing is sent unless the player accepted analytics in Options or the
//! one-time consent prompt. A failed send stays in the save's queue and is retried on the next
//! change of the queue or the next launch. Only the real program has it, not the tests nor the pictures.

#[cfg(not(target_arch = "wasm32"))]
#[path = "native.rs"]
mod system;
#[cfg(target_arch = "wasm32")]
#[path = "web.rs"]
mod system;

use crate::{Playing, Step};
use bevy::prelude::*;
use presenter::analytics::encode_gzip_jsonl;
use std::sync::{Arc, Mutex, PoisonError};

/// Where analytics are posted: the web version's own server, for every build.
const ANALYTICS_URL: &str = "https://lahoche.com/the_silence_left_behind/analytics.php";

/// Where the sending leaves its answer, once it has one.
type Answer = Arc<Mutex<Option<Result<(), String>>>>;

/// The analytics being sent: one at a time.
#[derive(Resource, Default)]
struct Outbox {
    /// The sending in the air.
    in_flight: Option<Answer>,
    /// The queue revision last attempted: a failed send waits for the next change of the queue,
    /// not every frame; a new launch attempts the kept runs once again.
    tried: u64,
}

impl Outbox {
    /// The answer, once it is there: whether the send succeeded. A failure is told once too;
    /// the run stays queued on the presenter's side.
    fn take_answer(&mut self) -> Option<bool> {
        let answer = self.in_flight.as_ref()?;
        let result = answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()?;
        self.in_flight = None;
        Some(result.is_ok())
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Outbox>()
        .add_systems(Update, (send, answer).after(Step::Input).before(Step::Draw));
}

fn answer(mut fight: ResMut<Playing>, mut outbox: ResMut<Outbox>) {
    // The answer is consumed silently: analytics have no UI of their own.
    if outbox.take_answer() == Some(true) {
        fight.session.queued_analytics_sent();
    }
    // A failed send stays queued: the next change of the queue or the next launch retries it.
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
        fight.session.queued_analytics_sent();
        outbox.tried = fight.session.analytics_revision();
        return;
    };
    let answer = Answer::default();
    system::send(ANALYTICS_URL, bytes, answer.clone());
    outbox.in_flight = Some(answer);
    outbox.tried = revision;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_told_once_then_another_run_can_go() {
        let answer = Answer::default();
        let mut outbox = Outbox {
            in_flight: Some(answer.clone()),
            tried: 0,
        };
        assert_eq!(outbox.take_answer(), None, "still on its way");
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(Ok(()));
        assert_eq!(outbox.take_answer(), Some(true));
        assert_eq!(outbox.take_answer(), None, "told once");
        assert!(outbox.in_flight.is_none(), "the next run can go");
    }

    #[test]
    fn a_failure_is_told_once_too() {
        let answer = Answer::default();
        let mut outbox = Outbox {
            in_flight: Some(answer.clone()),
            tried: 0,
        };
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(Err("offline".to_owned()));
        assert_eq!(outbox.take_answer(), Some(false));
        assert!(outbox.in_flight.is_none(), "the next run can go");
    }
}
