//! Card effects: options, costs, materials, resolution, summons, triggers, relics.

mod activation;
mod banished;
mod burrow;
mod choice;
mod cost_pick;
mod costs;
mod hold;
mod life_cost;
mod life_triggers;
mod materials;
mod milled;
mod recycle;
mod relics;
mod removal;
mod resolve;
mod summon;
mod targets;
mod triggers;

pub(in crate::game) use materials::combinations;
