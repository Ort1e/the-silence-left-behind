//! A computer: the report posted from another thread, the clipboard, or a file in `reports/` beside the save, whose folder is then opened.

use super::{Answer, set_text};
use crate::features::report::Exported;
use bevy::clipboard::Clipboard;
use presenter::Session;
use std::ffi::OsStr;
use std::process::{Command, Stdio};
use std::sync::{Arc, PoisonError};
use std::time::Duration;
use ureq::tls::TlsConfig;

pub fn platform() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

pub fn copy(clipboard: &mut Clipboard, report: String) -> Exported {
    let then = if cfg!(target_os = "linux") {
        Exported::CopiedKeepOpen
    } else {
        Exported::Copied
    };
    set_text(clipboard, report, then)
}

pub fn save(session: &Session, name: &str, report: &str) -> Result<Exported, String> {
    let dir = session.keeper.reports_dir();
    let dir = dir.ok_or_else(|| "there is no folder for the save".to_owned())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(name);
    std::fs::write(&file, report).map_err(|e| e.to_string())?;
    open(&dir);
    Ok(Exported::Saved(file.display().to_string()))
}

/// Posts `report` without holding the game up.
pub fn send(url: &'static str, report: String, answer: Answer) {
    std::thread::spawn(move || {
        let sent = post(url, &report);
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(sent);
    });
}

/// What posts to the game's server: a status is an answer, not an error.
pub(crate) fn agent() -> ureq::Agent {
    #[expect(
        deprecated,
        reason = "deprecated for lacking post-quantum: not a concern for a bug report or anonymous analytics"
    )]
    let ring = Arc::new(rustls::crypto::ring::default_provider());
    let tls = TlsConfig::builder().unversioned_rustls_crypto_provider(ring);
    let config = ureq::Agent::config_builder()
        .tls_config(tls.build())
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)));
    config.build().into()
}

/// The server's own short reason is kept: `HTTP 500: not written` says more than `HTTP 500`.
fn post(url: &str, report: &str) -> Result<(), String> {
    let agent = agent();
    let request = agent.post(url).content_type("text/plain; charset=utf-8");
    let mut answer = request.send(report).map_err(|e| e.to_string())?;
    let status = answer.status();
    if status.is_success() {
        return Ok(());
    }
    let reason = answer.body_mut().read_to_string().unwrap_or_default();
    Err(super::refused(status.as_u16(), &reason))
}

/// Shows the folder if the system can; if not, the screen has its path.
fn open(target: impl AsRef<OsStr>) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut command = Command::new(program);
    command.arg(target).stdin(Stdio::null());
    command.stdout(Stdio::null()).stderr(Stdio::null());
    if let Ok(mut child) = command.spawn() {
        // Waited for aside: the game goes on, and no dead process is left.
        std::thread::spawn(move || child.wait());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real request up to the server's answer (TLS included). By hand, it needs the network; the text is not a
    /// report, so nothing is kept.
    #[test]
    #[ignore = "needs the network"]
    fn the_server_refuses_what_is_not_a_report() {
        let answer = post(super::super::REPORT_URL, "not a report");
        assert!(
            answer.as_ref().is_err_and(|e| e.starts_with("HTTP 400")),
            "{answer:?}"
        );
    }
}
