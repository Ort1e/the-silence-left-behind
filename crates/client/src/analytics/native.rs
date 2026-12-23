//! A computer: the analytics posted from another thread.

use super::Answer;
use std::sync::{Arc, PoisonError};
use std::time::Duration;
use ureq::tls::TlsConfig;

/// Posts `bytes` without holding the game up.
pub fn send(url: &'static str, bytes: Vec<u8>, answer: Answer) {
    std::thread::spawn(move || {
        let sent = post(url, &bytes).map_err(|e| e.to_string());
        *answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(sent);
    });
}

fn post(url: &str, bytes: &[u8]) -> Result<(), ureq::Error> {
    #[expect(
        deprecated,
        reason = "deprecated for lacking post-quantum: not a concern for anonymous analytics"
    )]
    let ring = Arc::new(rustls::crypto::ring::default_provider());
    let tls = TlsConfig::builder().unversioned_rustls_crypto_provider(ring);
    let config = ureq::Agent::config_builder()
        .tls_config(tls.build())
        .timeout_global(Some(Duration::from_secs(30)));
    let agent: ureq::Agent = config.build().into();
    let request = agent
        .post(url)
        .content_type("application/gzip")
        .header("Content-Encoding", "gzip");
    // Any answer but a success is an error.
    request.send(bytes).map(drop)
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
        assert!(
            matches!(answer, Err(ureq::Error::StatusCode(_))),
            "{answer:?}"
        );
    }
}
