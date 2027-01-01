//! The books of the shelf, and how each looks: one table for its spine in the start menu and its cover and rim
//! when it is open. Drawn in code only (`docs/DECISIONS.md`).

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

/// A book of the shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Volume {
    Gear,
    Collection,
    Powers,
    Help,
}

/// How a book looks.
pub struct BookLook {
    pub leather: Color,
    /// The leather where it turns away from the light: the edges of the spine, the cover's groove.
    pub shade: Color,
    /// The size of its spine on the shelf.
    pub spine: Vec2,
    /// The raised bands across the spine, by how far down they are (0 to 1).
    pub bands: &'static [f32],
}

/// The gilt of the bands, the frames and the titles.
pub const GILT: Color = Color::srgb(0.80, 0.64, 0.36);
/// A title on leather.
pub const TITLE: Color = Color::srgb(0.96, 0.90, 0.76);

impl Volume {
    /// From left to right on the shelf.
    pub const ALL: [Volume; 4] = [
        Volume::Gear,
        Volume::Collection,
        Volume::Powers,
        Volume::Help,
    ];

    pub fn look(self) -> BookLook {
        let (leather, shade, spine, bands): (_, _, _, &[f32]) = match self {
            Volume::Gear => (
                Color::srgb(0.40, 0.235, 0.13),
                Color::srgb(0.20, 0.115, 0.065),
                Vec2::new(132.0, 388.0),
                &[0.08, 0.12, 0.88, 0.92],
            ),
            Volume::Collection => (
                Color::srgb(0.38, 0.12, 0.125),
                Color::srgb(0.19, 0.055, 0.065),
                Vec2::new(164.0, 426.0),
                &[0.07, 0.14, 0.86, 0.93],
            ),
            Volume::Powers => (
                Color::srgb(0.15, 0.20, 0.34),
                Color::srgb(0.07, 0.095, 0.17),
                Vec2::new(120.0, 406.0),
                &[0.10, 0.90],
            ),
            Volume::Help => (
                Color::srgb(0.145, 0.27, 0.20),
                Color::srgb(0.065, 0.135, 0.10),
                Vec2::new(102.0, 344.0),
                &[0.08, 0.11, 0.14, 0.90],
            ),
        };
        BookLook {
            leather,
            shade,
            spine,
            bands,
        }
    }
}

/// A band's thickness.
const BAND: f32 = 4.0;

/// A gilt band across a spine, `at` of the way down and this wide from its left.
pub fn band(c: &mut ChildSpawnerCommands, at: f32, width: Val) {
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            width,
            top: percent(at * 100.0),
            height: px(BAND),
            ..default()
        },
        BackgroundColor(GILT.with_alpha(0.75)),
        Pickable::IGNORE,
    ));
}
