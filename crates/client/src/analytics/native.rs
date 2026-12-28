//! A computer: the analytics posted from another thread.

use super::{Answer, Reply};
use std::sync::PoisonError;

/// Posts `bytes` without holding the game up.
pub fn send(url: &'static str, bytes: Vec<u8>, answer: Answer) {
    std::thread::spawn(move || {
        let sent = post(url, &bytes).map_or(Reply::Later, Reply::of);
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(sent);
    });
}

/// The status the server answered.
fn post(url: &str, bytes: &[u8]) -> Result<u16, ureq::Error> {
    let agent = crate::export::agent();
    let request = agent
        .post(url)
        .content_type("application/gzip")
        .header("Content-Encoding", "gzip");
    request.send(bytes).map(|answer| answer.status().as_u16())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real request up to the server's answer (TLS included). By hand, it needs the network;
    /// the bytes are not analytics, so nothing is kept.
    #[test]
    #[ignore = "needs the network"]
    fn the_server_refuses_what_is_not_gzip() {
        let answer = post(super::super::ANALYTICS_URL, b"not gzip");
        assert!(matches!(answer, Ok(400)), "{answer:?}");
    }
}
