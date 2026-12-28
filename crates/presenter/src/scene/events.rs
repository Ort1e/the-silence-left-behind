//! The subject of each event, by its id.

use super::{BRASS, FLAME, MOSS, PAPER, Part, STONE, WATER, part, standing};
use crate::Icon;

/// What an event shows, by its id; `None`: the frame alone.
pub(super) fn subject(event: &str) -> Option<&'static [Part]> {
    use Icon::*;
    Some(match event {
        "forgotten_offering" => {
            &const {
                [
                    standing(StonePile, 900.0, 320.0, STONE),
                    part(FireBowl, (785.0, 340.0), (210.0, 210.0), FLAME),
                ]
            }
        }
        "last_campsite" => {
            &const {
                [
                    standing(CampingTent, 735.0, 380.0, MOSS),
                    standing(Campfire, 1085.0, 270.0, FLAME),
                ]
            }
        }
        "hollow_well" => &const { [standing(Well, 900.0, 430.0, STONE)] },
        "forgotten_blade" => &const { [standing(SwordInStone, 900.0, 450.0, STONE)] },
        "old_passage" => &const { [standing(DungeonGate, 900.0, 440.0, STONE)] },
        "root_bargain" => &const { [standing(EvilTree, 900.0, 430.0, MOSS)] },
        "verdant_spring" => &const { [standing(WaterFountain, 900.0, 440.0, WATER)] },
        "the_snare" => {
            &const {
                [
                    standing(WolfTrap, 790.0, 330.0, STONE),
                    standing(Rabbit, 1110.0, 260.0, PAPER),
                ]
            }
        }
        "open_burrow" => &const { [standing(DigHole, 900.0, 430.0, MOSS)] },
        "toll_stone" => &const { [standing(RuneStone, 900.0, 430.0, STONE)] },
        "shed_antlers" => &const { [standing(StagHead, 900.0, 450.0, PAPER)] },
        _ => return theater_subject(event),
    })
}

/// The Old Theater's subjects.
fn theater_subject(event: &str) -> Option<&'static [Part]> {
    use Icon::*;
    Some(match event {
        "ghost_light" => &const { [standing(OldLantern, 900.0, 440.0, PAPER)] },
        "dressing_room" => {
            &const {
                [
                    standing(MirrorMirror, 790.0, 440.0, BRASS),
                    standing(Hanger, 1100.0, 280.0, PAPER),
                ]
            }
        }
        "ticket_booth" => &const { [standing(Ticket, 900.0, 400.0, PAPER)] },
        "prompt_box" => {
            &const {
                [
                    standing(OpenBook, 850.0, 390.0, PAPER),
                    standing(CandleHolder, 1135.0, 250.0, FLAME),
                ]
            }
        }
        "orchestra_stand" => {
            &const {
                [
                    standing(MusicalScore, 790.0, 370.0, PAPER),
                    standing(Violin, 1105.0, 400.0, BRASS),
                ]
            }
        }
        "trapdoor" => &const { [standing(FloorHatch, 900.0, 430.0, BRASS)] },
        "understudy" => &const { [standing(DualityMask, 900.0, 420.0, PAPER)] },
        "lost_property" => {
            &const {
                [
                    standing(Gloves, 790.0, 340.0, BRASS),
                    standing(DominoMask, 1110.0, 300.0, PAPER),
                ]
            }
        }
        "full_house" => {
            &const {
                [
                    standing(Person, 640.0, 190.0, BRASS),
                    standing(Person, 1160.0, 190.0, BRASS),
                    standing(Person, 770.0, 230.0, BRASS),
                    standing(Person, 1030.0, 230.0, BRASS),
                    standing(Person, 900.0, 270.0, BRASS),
                ]
            }
        }
        _ => return None,
    })
}
