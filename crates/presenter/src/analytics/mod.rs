//! Anonymous balance analytics: compact run summary, gzip JSONL encoding/decoding, and local trace.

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

/// Decodes one or more concatenated gzip-compressed JSONL streams into `AnalyticsRun`s.
pub fn decode_gzip_jsonl(bytes: &[u8]) -> Result<Vec<AnalyticsRun>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    let mut decoder = MultiGzDecoder::new(bytes);
    let mut text = String::new();
    decoder
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    let mut runs = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let run: AnalyticsRun = serde_json::from_str(trimmed).map_err(|e| e.to_string())?;
        runs.push(run);
    }
    Ok(runs)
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

        let decoded = decode_gzip_jsonl(&combined).expect("decode concatenated");
        assert_eq!(decoded, vec![r1, r2]);
    }
}
