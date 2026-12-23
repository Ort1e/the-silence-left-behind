//! The piles of the board the player opens.

use crate::text::PileName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pile {
    Graveyard,
    Banished,
    Extra,
    Deck,
    EnemyGraveyard,
    EnemyBanished,
}

impl Pile {
    pub const ALL: [Pile; 6] = [
        Pile::Graveyard,
        Pile::Banished,
        Pile::Extra,
        Pile::Deck,
        Pile::EnemyGraveyard,
        Pile::EnemyBanished,
    ];

    /// The pile's name in the text layer.
    pub fn name(self) -> PileName {
        match self {
            Pile::Graveyard => PileName::Graveyard,
            Pile::Banished => PileName::Banished,
            Pile::Extra => PileName::Extra,
            Pile::Deck => PileName::Deck,
            Pile::EnemyGraveyard => PileName::EnemyGraveyard,
            Pile::EnemyBanished => PileName::EnemyBanished,
        }
    }
}
