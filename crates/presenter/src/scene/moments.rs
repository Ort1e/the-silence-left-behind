//! The pictures of the moments that are not events: each boss by its enemy id, the others by the ids here.

use super::{BRASS, FLAME, GROUND, MOSS, PAPER, Part, STONE, WATER, part, standing};
use crate::Icon;

pub const RUN_WON: &str = "run_won";
pub const RUN_LOST: &str = "run_lost";
pub const FIGHT_WON: &str = "fight_won";
pub const FIGHT_LOST: &str = "fight_lost";
pub const REST: &str = "rest";
pub const CHEST: &str = "chest";
pub const SHOP: &str = "shop";
pub const REWARD: &str = "reward";

/// Every moment but the bosses.
pub const ALL: [&str; 8] = [
    RUN_WON, RUN_LOST, FIGHT_WON, FIGHT_LOST, REST, CHEST, SHOP, REWARD,
];

const BLOOD: [u8; 3] = [178, 70, 70];
const GOLD: [u8; 3] = [224, 182, 92];

pub(super) fn subject(id: &str) -> Option<&'static [Part]> {
    use Icon::*;
    Some(match id {
        "verdant_verdict" => {
            &const {
                [
                    standing(EvilTree, 900.0, 250.0, MOSS),
                    part(Crown, (845.0, GROUND - 320.0), (110.0, 110.0), GOLD),
                ]
            }
        }
        "tragedy" => {
            &const {
                [
                    standing(CandleHolder, 660.0, 220.0, FLAME),
                    standing(CandleHolder, 1140.0, 220.0, FLAME),
                    standing(DualityMask, 900.0, 310.0, PAPER),
                ]
            }
        }
        RUN_WON => {
            &const {
                [
                    part(Sun, (775.0, GROUND - 310.0), (250.0, 250.0), FLAME),
                    standing(Crown, 900.0, 170.0, GOLD),
                ]
            }
        }
        RUN_LOST => &const { [standing(Tombstone, 900.0, 290.0, STONE)] },
        FIGHT_WON => &const { [standing(SwordInStone, 900.0, 310.0, GOLD)] },
        FIGHT_LOST => &const { [standing(BrokenSkull, 900.0, 300.0, BLOOD)] },
        REST => {
            &const {
                [
                    standing(CampingTent, 750.0, 310.0, MOSS),
                    standing(Campfire, 1070.0, 240.0, FLAME),
                ]
            }
        }
        CHEST => {
            &const {
                [
                    standing(Gems, 840.0, 290.0, WATER),
                    standing(Key, 1090.0, 190.0, GOLD),
                ]
            }
        }
        SHOP => {
            &const {
                [
                    standing(OldLantern, 700.0, 340.0, BRASS),
                    standing(RuneStone, 1080.0, 340.0, STONE),
                ]
            }
        }
        REWARD => &const { [standing(CardPick, 900.0, 360.0, PAPER)] },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use crate::scene::subject;
    use duel_core::test_support::test_content;

    #[test]
    fn every_boss_and_moment_has_its_picture() {
        let content = test_content();
        let bosses = content.biomes.iter().flat_map(|b| &b.bosses);
        for id in bosses.map(String::as_str).chain(super::ALL) {
            assert!(subject(id).is_some(), "{id} has no picture");
        }
    }
}
