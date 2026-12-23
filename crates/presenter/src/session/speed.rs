//! How fast the enemy turn plays on screen.

use serde::{Deserialize, Serialize};

/// The front end sets the pace of each (`Manual`: until the player clicks "Next").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speed {
    Manual,
    Slow,
    Normal,
    Fast,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::Manual, Speed::Slow, Speed::Normal, Speed::Fast];

    /// The one after it, back to the first after the last.
    pub fn next(self) -> Speed {
        let i = Speed::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Speed::ALL[(i + 1) % Speed::ALL.len()]
    }
}
