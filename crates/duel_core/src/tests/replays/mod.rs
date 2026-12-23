//! Determinism guard, readable: bot-driven fights must give the logs written in this folder, line for line. A change
//! of the rules or of the bot shows up as the lines it changed, in `git diff`, instead of a hash to pin again.
//!
//! Changed on purpose: `cargo test -p duel_core --lib write_replays -- --ignored`, then read the diff of
//! `src/tests/replays/*.log` before committing it.

use super::*;
use crate::bot;
use std::path::{Path, PathBuf};

/// The enemies replayed, each over seeds 1..=`SEEDS`.
const ENEMIES: [&str; 2] = ["ringborn", "gleaners"];
const SEEDS: u64 = 40;

fn file(enemy: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("src/tests/replays/{enemy}.log"))
}

/// Every fight's log against `enemy`, bot-driven, under a header per seed.
fn logs(c: &Content, enemy: &str) -> String {
    let mut out = String::new();
    for seed in 1..=SEEDS {
        let mut g = fight(c, "dirgewrought", enemy, seed, None).unwrap();
        bot::play_out(&mut g, &mut bot::Greedy, bot::MAX_STEPS, |_, _| {});
        out.push_str(&format!("=== seed {seed}\n"));
        for line in g.log() {
            out.push_str(&line);
            out.push('\n');
        }
    }
    out
}

#[test]
fn logs_are_unchanged() {
    let c = test_content();
    for enemy in ENEMIES {
        let was = std::fs::read_to_string(file(enemy)).unwrap_or_default();
        let now = logs(c, enemy);
        if was == now {
            continue;
        }
        let mut seed = "";
        for (i, (a, b)) in was.lines().zip(now.lines()).enumerate() {
            if a.starts_with("=== ") {
                seed = a;
            }
            if a != b {
                panic!(
                    "{enemy}.log differs at line {} ({seed}):\n  was: {a}\n  now: {b}\n\
                     On purpose? cargo test -p duel_core --lib write_replays -- --ignored, then read the diff",
                    i + 1
                );
            }
        }
        panic!(
            "{enemy}.log differs in length ({} lines, now {}): cargo test -p duel_core --lib write_replays -- --ignored",
            was.lines().count(),
            now.lines().count()
        );
    }
}

#[test]
#[ignore = "writes src/tests/replays/*.log"]
fn write_replays() {
    let c = test_content();
    for enemy in ENEMIES {
        std::fs::write(file(enemy), logs(c, enemy)).expect("written");
    }
}
