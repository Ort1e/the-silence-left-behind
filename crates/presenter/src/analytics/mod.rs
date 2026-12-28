//! Anonymous balance analytics: compact run summary, gzip JSONL encoding/decoding, and local trace.

mod id;

pub use id::{Secret, new_secret, player_id};

use flate2::Compression;
use flate2::read::MultiGzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

/// One finished run's anonymous balance summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyticsRun {
    /// Game version (e.g. "1.7.1").
    pub v: String,
    /// `Content::data_hash`, to separate patches with changed cards or enemies.
    pub data_hash: u64,
    pub archetype: String,
    /// `"won"`, `"lost"`, or `"abandoned"`.
    pub outcome: String,
    pub floors: usize,
    /// Player's local honest run history (including this run), for skill-tier grouping.
    pub player_runs: u32,
    pub player_wins: u32,
    /// `player_id`: the same for one save's runs on the same `data_hash` only. Empty for a player who was not
    /// asked about it (accepted up to 1.9.0).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub player: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<OfferLog>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relics: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deck: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fights: Vec<FightLog>,
}

/// One card reward offer during a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferLog {
    pub floor: usize,
    pub offered: Vec<String>,
    pub picked: Vec<String>,
}

/// One fight outcome during a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FightLog {
    pub floor: usize,
    pub enemy: String,
    pub won: bool,
    pub turns: u32,
    pub life_delta: i32,
}

/// What the run in progress accumulated so far for analytics, persisted beside `Save::run`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunTrace {
    pub offers: Vec<OfferLog>,
    pub fights: Vec<FightLog>,
}

/// Encodes one run as a single gzip-compressed JSONL line (concatenable `.jsonl.gz` member).
pub fn encode_gzip_jsonl(run: &AnalyticsRun) -> Result<Vec<u8>, String> {
    let mut json = serde_json::to_vec(run).map_err(|e| e.to_string())?;
    json.push(b'\n');
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&json).map_err(|e| e.to_string())?;
    encoder.finish().map_err(|e| e.to_string())
}

/// The most a file may hold once unpacked: a few KB of gzip can hold a thousand times as much.
const OPEN_MAX: u64 = 64 * 1024 * 1024;

/// What a file of analytics holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Decoded {
    pub runs: Vec<AnalyticsRun>,
    /// Lines, or ends of a file, that can't be read: a stranger may post anything.
    pub unreadable: usize,
}

/// Decodes one or more concatenated gzip-compressed JSONL streams. What can't be read hides nothing before it, and
/// a bad line hides none after it.
pub fn decode_gzip_jsonl(bytes: &[u8]) -> Decoded {
    let mut out = Decoded::default();
    let mut text = Vec::new();
    let mut open = MultiGzDecoder::new(bytes).take(OPEN_MAX);
    // On an error, what was unpacked before it is there.
    if !bytes.is_empty() && open.read_to_end(&mut text).is_err() {
        out.unreadable += 1;
    }
    for line in text.split(|&b| b == b'\n') {
        if line.trim_ascii().is_empty() {
            continue;
        }
        match serde_json::from_slice(line) {
            Ok(run) => out.runs.push(run),
            Err(_) => out.unreadable += 1,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_run(outcome: &str) -> AnalyticsRun {
        AnalyticsRun {
            v: "1.8.0".to_owned(),
            data_hash: 42,
            archetype: "knight".to_owned(),
            outcome: outcome.to_owned(),
            floors: 12,
            player_runs: 10,
            player_wins: 4,
            player: "0123456789abcdef0123456789abcdef".to_owned(),
            offers: vec![OfferLog {
                floor: 1,
                offered: vec!["strike".into(), "guard".into(), "bash".into()],
                picked: vec!["bash".into()],
            }],
            relics: vec!["iron_ring".into()],
            deck: vec!["strike".into(), "bash".into()],
            fights: vec![FightLog {
                floor: 1,
                enemy: "rat".into(),
                won: true,
                turns: 3,
                life_delta: -2,
            }],
        }
    }

    #[test]
    fn gzip_jsonl_roundtrips_and_concatenates() {
        let r1 = sample_run("won");
        let r2 = sample_run("lost");
        let mut combined = encode_gzip_jsonl(&r1).expect("encode r1");
        assert!(combined.starts_with(&[0x1f, 0x8b]), "valid gzip header");
        combined.extend_from_slice(&encode_gzip_jsonl(&r2).expect("encode r2"));

        let decoded = decode_gzip_jsonl(&combined);
        assert_eq!((decoded.runs, decoded.unreadable), (vec![r1, r2], 0));
    }

    #[test]
    fn what_cannot_be_read_hides_nothing_else() {
        let good = encode_gzip_jsonl(&sample_run("won")).expect("encoded");
        let mut bad = GzEncoder::new(Vec::new(), Compression::default());
        bad.write_all(b"{\"v\":1}\n").expect("written");
        let bad = bad.finish().expect("packed");
        let file = [&good[..], &bad, &good, b"garbage"].concat();
        let decoded = decode_gzip_jsonl(&file);
        assert_eq!((decoded.runs.len(), decoded.unreadable), (2, 2));
        assert_eq!(decode_gzip_jsonl(b""), Decoded::default());
    }
}
