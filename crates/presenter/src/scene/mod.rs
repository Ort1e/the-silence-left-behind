//! The pictures behind a screen's words (`docs/design/ui/system.md` section 6): a frame for its biome and its own
//! subject over it, both built from the icons, so every shape is a person's work. A front end draws the parts.

mod events;
pub mod moments;

use crate::Icon;

/// The canvas the parts are placed on.
pub const CANVAS: (f32, f32) = (1800.0, 1000.0);

/// One icon of a scene, stretched over its box of the canvas and tinted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub icon: Icon,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: [u8; 3],
}

const fn part(icon: Icon, (x, y): (f32, f32), (width, height): (f32, f32), color: [u8; 3]) -> Part {
    Part {
        icon,
        x,
        y,
        width,
        height,
        color,
    }
}

/// Where the subjects stand: above the choices.
pub const GROUND: f32 = 770.0;

/// A square icon standing on the ground line, around `x`.
const fn standing(icon: Icon, x: f32, size: f32, color: [u8; 3]) -> Part {
    part(icon, (x - size / 2.0, GROUND - size), (size, size), color)
}

const STONE: [u8; 3] = [122, 148, 136];
const MOSS: [u8; 3] = [104, 138, 110];
const FLAME: [u8; 3] = [214, 142, 66];
const WATER: [u8; 3] = [112, 164, 170];
const PAPER: [u8; 3] = [196, 176, 140];
const BRASS: [u8; 3] = [170, 124, 74];

/// A traveler's picture and its color, by their Doctrine's id; any other: the one still to come.
pub fn portrait(archetype: &str) -> (Icon, [u8; 3]) {
    match archetype {
        "dirgewrought" => (Icon::Violin, BRASS),
        "lychgate" => (Icon::OldLantern, WATER),
        _ => (Icon::Person, STONE),
    }
}

/// What a scene shows, by an event's, a boss's or a moment's id; `None`: the frame alone.
pub fn subject(id: &str) -> Option<&'static [Part]> {
    events::subject(id).or_else(|| moments::subject(id))
}

const FAR_PINE: [u8; 3] = [26, 48, 40];
const NEAR_PINE: [u8; 3] = [36, 66, 52];
const CURTAIN: [u8; 3] = [104, 34, 46];

/// The frame of a biome, by its id; a biome with none of its own has the forest's, as for its lights.
pub fn frame(biome: &str) -> &'static [Part] {
    use Icon::PineTree;
    match biome {
        "old_theater" => {
            &const {
                [part(
                    Icon::TheaterCurtains,
                    (0.0, 0.0),
                    (1800.0, 1000.0),
                    CURTAIN,
                )]
            }
        }
        _ => {
            &const {
                [
                    standing(PineTree, 190.0, 560.0, FAR_PINE),
                    standing(PineTree, 1610.0, 600.0, FAR_PINE),
                    standing(PineTree, 420.0, 430.0, NEAR_PINE),
                    standing(PineTree, 1390.0, 470.0, NEAR_PINE),
                    standing(PineTree, 40.0, 700.0, NEAR_PINE),
                    standing(PineTree, 1760.0, 720.0, NEAR_PINE),
                ]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::test_support::test_content;

    #[test]
    fn every_event_has_its_subject() {
        for e in &test_content().events {
            assert!(subject(&e.id).is_some(), "{} has no picture", e.id);
        }
    }

    #[test]
    fn every_part_is_on_the_canvas() {
        let content = test_content();
        let events = content.events.iter().map(|e| e.id.as_str());
        let bosses = content.biomes.iter().flat_map(|b| &b.bosses);
        let ids = events.chain(bosses.map(String::as_str)).chain(moments::ALL);
        let subjects = ids.filter_map(subject);
        let frames = content.biomes.iter().map(|b| frame(&b.id));
        for p in subjects.chain(frames).flatten() {
            let (right, bottom) = (p.x + p.width, p.y + p.height);
            assert!(p.x > -400.0 && right < CANVAS.0 + 400.0, "{p:?}");
            assert!(p.y >= 0.0 && bottom <= CANVAS.1, "{p:?}");
        }
    }

    #[test]
    fn every_biome_has_its_frame() {
        let biomes = &test_content().biomes;
        for (i, a) in biomes.iter().enumerate() {
            for b in &biomes[i + 1..] {
                assert_ne!(frame(&a.id), frame(&b.id));
            }
        }
    }
}
