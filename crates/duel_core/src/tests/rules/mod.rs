//! What the rule scenarios (`crates/duel_core/scenarios/`) can't say: whole fights, bots, many seeds, data files and
//! engine state a board can't set. Each file's header says why its tests stay in Rust; a rule goes in a scenario.

use super::*;

mod attack_toll;
mod battle;
mod bot_choices;
mod burrow;
mod chains;
mod chains_told;
mod forced_summon;
mod global;
mod influences;
mod mulligan;
mod powers;
mod versus;
mod windows;
mod worth;
