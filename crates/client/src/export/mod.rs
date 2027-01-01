//! Does what the report's screen asks (`features/report/state.rs`): the report to the maintainer's server
//! (`packaging/web/report.php`), to the clipboard, or into a file (the browser downloads it). Only the real
//! program has it, not the tests nor the pictures. Nothing is sent unless the player presses Send.

#[cfg(not(target_arch = "wasm32"))]
#[path = "native.rs"]
mod system;
#[cfg(target_arch = "wasm32")]
#[path = "web.rs"]
mod system;

use crate::features::report::{Export, Exported};
use crate::{Playing, Step};
use bevy::clipboard::Clipboard;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use presenter::session::{ReportMeta, report_name};
use std::sync::{Arc, Mutex, PoisonError};
use web_time::{SystemTime, UNIX_EPOCH};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use system::agent;

/// Where Send posts the report: the web version's own server, for every build.
const REPORT_URL: &str = "https://lahoche.com/the_silence_left_behind/report.php";

/// What the screen says of a refused report: the status, then the server's short reason if it gave one.
fn refused(status: u16, reason: &str) -> String {
    let reason: String = reason.trim().chars().take(60).collect();
    if reason.is_empty() {
        format!("HTTP {status}")
    } else {
        format!("HTTP {status}: {reason}")
    }
}

/// Where the sending leaves its answer, once it has one.
type Answer = Arc<Mutex<Option<Result<(), String>>>>;

/// The report being sent: one at a time.
#[derive(Resource, Default)]
struct Outbox(Option<Answer>);

impl Outbox {
    /// The answer, once; the next report can then go.
    fn take(&mut self) -> Option<Exported> {
        let answer = self.0.as_ref()?;
        let answer = answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()?;
        self.0 = None;
        Some(answer.map_or_else(Exported::SendFailed, |()| Exported::Sent))
    }
}

pub fn plugin(app: &mut App) {
    app.add_observer(copy_seed)
        .init_resource::<Outbox>()
        .add_systems(
            Update,
            (export, answer, copy_line)
                .after(Step::Input)
                .before(Step::Draw),
        );
}

/// A text asked to copy (the daily run's line): onto the clipboard.
fn copy_line(mut fight: ResMut<Playing>, mut clipboard: ResMut<Clipboard>) {
    // Waiting must not mark the fight as changed.
    if !fight.session.pages.wants_copy() {
        return;
    }
    if let Some(text) = fight.session.pages.take_copy() {
        let _ = system::copy(&mut clipboard, text);
    }
}

fn answer(mut fight: ResMut<Playing>, mut outbox: ResMut<Outbox>) {
    // Waiting must not mark the fight as changed.
    if let Some(done) = outbox.take() {
        fight.exported(done);
    }
}

/// The seed in a fight's HUD: a click copies the number to the clipboard.
#[derive(Component)]
pub struct SeedLine;

fn copy_seed(
    e: On<PointerClick>,
    seed: Query<(), With<SeedLine>>,
    fight: Res<Playing>,
    mut clipboard: ResMut<Clipboard>,
) {
    if e.button == PointerButton::Primary && seed.contains(e.event_target()) {
        let _ = system::copy(&mut clipboard, fight.session.seed.to_string());
    }
}

fn export(
    mut fight: ResMut<Playing>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut clipboard: ResMut<Clipboard>,
    mut outbox: ResMut<Outbox>,
) {
    // Only reading it must not mark the fight as changed.
    let panel = fight.session.nav.report();
    if panel.is_none_or(|p| p.asked.is_none()) {
        return;
    }
    let message = panel.map(|p| p.message.clone()).unwrap_or_default();
    let Some(asked) = fight.take_export() else {
        return;
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let time = now.map_or(0, |d| d.as_secs());
    let report = fight.session.report(&ReportMeta {
        version: crate::VERSION.to_owned(),
        platform: system::platform(),
        window: windows.single().map_or_else(
            |_| "unknown".to_owned(),
            |w| {
                let (width, height) = (w.physical_width(), w.physical_height());
                format!("{width}x{height} px, scale {}", w.scale_factor())
            },
        ),
        time,
        message,
    });
    let done = match asked {
        Export::Copy => system::copy(&mut clipboard, report),
        Export::Send => {
            // A second press while one is on its way sends nothing more.
            if outbox.0.is_none() {
                let answer = Answer::default();
                system::send(REPORT_URL, report, answer.clone());
                outbox.0 = Some(answer);
            }
            Exported::Sending
        }
        Export::Save => {
            let name = report_name(time);
            system::save(&fight.session, &name, &report).unwrap_or_else(Exported::SaveFailed)
        }
    };
    fight.exported(done);
}

/// Puts `report` on the clipboard.
fn set_text(clipboard: &mut Clipboard, report: String, then: Exported) -> Exported {
    match clipboard.set_text(report) {
        Ok(()) => then,
        Err(e) => Exported::CopyFailed(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_carries_the_servers_reason() {
        assert_eq!(refused(500, ""), "HTTP 500");
        assert_eq!(refused(500, " not written\n"), "HTTP 500: not written");
        assert_eq!(
            refused(500, &"x".repeat(200)),
            format!("HTTP 500: {}", "x".repeat(60))
        );
    }

    #[test]
    fn an_answer_is_told_once_then_another_report_can_go() {
        let answer = Answer::default();
        let mut outbox = Outbox(Some(answer.clone()));
        assert_eq!(outbox.take(), None);
        assert!(outbox.0.is_some(), "still on its way");
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(Err("offline".into()));
        assert_eq!(outbox.take(), Some(Exported::SendFailed("offline".into())));
        assert!(outbox.0.is_none());
    }
}
