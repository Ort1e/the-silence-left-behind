//! The card values Mirror Bot picks by, written by devtools (`devtools describe` and `balance`).

use crate::card::Registry;
use crate::files::{Files, parse};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Doctrine -> card id -> value, in `data/`.
pub const MIRROR_FILE: &str = "balance/mirror.ron";

/// By Doctrine, the scores by `CardId`; 0 for a card the file doesn't name. Empty without the file.
pub(super) fn scores(
    files: &Files,
    cards: &Registry,
) -> Result<BTreeMap<String, Vec<f32>>, String> {
    let mut out = BTreeMap::new();
    if files.exists(MIRROR_FILE) {
        let by_doctrine: BTreeMap<String, BTreeMap<String, f32>> = parse(files, MIRROR_FILE)?;
        for (doctrine, by_id) in by_doctrine {
            let mut scores = vec![0.0; cards.cards.len()];
            for (id, score) in by_id {
                if let Some(card) = cards.find(&id) {
                    scores[card] = score;
                }
            }
            out.insert(doctrine, scores);
        }
    }
    Ok(out)
}

/// The bot whose fights the tables were measured on: Mirror Bot's own (`devtools matchups --bot planner`).
const MATCHUP_BOT: &str = "planner";

/// The part of `devtools matchups`' file Mirror Bot reads.
#[derive(Deserialize)]
struct Table {
    win: BTreeMap<String, Vec<f64>>,
}

/// By Doctrine, then by enemy id, the win rate at each stage (`run::matchup::at`). A Doctrine with no file has no entry.
pub(super) fn matchups(
    files: &Files,
    doctrines: &[String],
) -> Result<BTreeMap<String, BTreeMap<String, Vec<f64>>>, String> {
    let mut out = BTreeMap::new();
    for id in doctrines {
        let file = format!("balance/matchups-{id}-{MATCHUP_BOT}.ron");
        if files.exists(&file) {
            let table: Table = parse(files, &file)?;
            out.insert(id.clone(), table.win);
        }
    }
    Ok(out)
}
