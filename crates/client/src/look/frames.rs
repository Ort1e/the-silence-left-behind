//! The card frames drawn by hand: one PNG per kind of card, embedded in the program, decoded once at
//! startup (with the icons) and stretched as a 9-slice, so a corner stays sharp at any card size.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::widget::NodeImageMode;
use presenter::view::CardKind;

/// Width in pixels of the border of a frame image: what is not stretched. Set it to the art's border.
pub const SLICE: f32 = 12.0;

pub use cardgen::layout::{ART_WINDOW, GAP, LEFT_PANEL, NAME_PANEL, PANEL_HEIGHT, RIGHT_PANEL};
/// Ink for text on a white panel.
pub const INK: Color = Color::srgb(0.1, 0.1, 0.12);
/// Height in pixels the name panel needs for a name to be read: a smaller card keeps the flat frame.
const PANEL_MIN: f32 = 14.0;
/// Whether a card of this size is drawn in the artwork (else in its flat frame of its kind).
pub fn has_art(size: Vec2) -> bool {
    size.y * PANEL_HEIGHT >= PANEL_MIN
}

/// The artwork, one for every kind of card for now: with the two stat panels, and without for a card with no stats.
const ART: &[u8] = include_bytes!("../../assets/cards/frame_art.png");
const ART_PLAIN: &[u8] = include_bytes!("../../assets/cards/frame_art_plain.png");

/// The pictures of the cards, named after the card's data id. A card without one shows the bare window.
const PICTURES: [(&str, &[u8]); 1] = [(
    "hollow_plate",
    include_bytes!("../../assets/cards/art/hollow_plate.png"),
)];

/// The bytes of a card's picture, by data id.
pub fn picture_bytes(id: &str) -> Option<&'static [u8]> {
    PICTURES.iter().find(|(n, _)| *n == id).map(|&(_, b)| b)
}

/// The frame of each kind of card.
const FRAMES: [(CardKind, &[u8]); 5] = [
    (
        CardKind::Monster,
        include_bytes!("../../assets/cards/frame_monster.png"),
    ),
    (
        CardKind::Spell,
        include_bytes!("../../assets/cards/frame_spell.png"),
    ),
    (
        CardKind::Trap,
        include_bytes!("../../assets/cards/frame_trap.png"),
    ),
    (
        CardKind::Extra,
        include_bytes!("../../assets/cards/frame_extra.png"),
    ),
    (
        CardKind::Hidden,
        include_bytes!("../../assets/cards/frame_other.png"),
    ),
];

/// The frame of every kind, as textures.
pub struct Frames(
    Vec<(CardKind, Handle<Image>)>,
    Handle<Image>,
    Handle<Image>,
    Vec<(&'static str, Handle<Image>, UVec2)>,
);

impl Frames {
    pub fn load(images: &mut Assets<Image>) -> Frames {
        Frames(
            FRAMES
                .iter()
                .filter_map(|&(kind, bytes)| Some((kind, images.add(decode(bytes)?))))
                .collect(),
            decode_open(ART).map(|i| images.add(i)).unwrap_or_default(),
            decode(ART_PLAIN).map(|i| images.add(i)).unwrap_or_default(),
            PICTURES
                .iter()
                .filter_map(|&(id, bytes)| {
                    let image = decode(bytes)?;
                    let size = image.size();
                    Some((id, images.add(image), size))
                })
                .collect(),
        )
    }

    /// The node of a card's picture, to spawn before its frame (the frame's window lets it show); `None` without one.
    /// The picture runs on down to the bottom of the strip between the stat plates, at its own scale: its sides are
    /// cropped (under the frame's border and plates) instead of the strip being stretched or left black.
    pub fn picture(&self, id: &str) -> Option<impl Bundle + use<>> {
        let (_, handle, size) = self.3.iter().find(|(n, ..)| *n == id)?;
        let [l, t, r, _] = ART_WINDOW;
        let bottom = GAP[3];
        // Width over height of the area, in card widths and heights (a card is 3 wide for 4 high).
        let shown = (r - l) * 0.75 / (bottom - t);
        let (w, h) = (size.x as f32, size.y as f32);
        let keep = (h * shown).min(w);
        let crop = Rect::new((w - keep) / 2.0, 0.0, (w + keep) / 2.0, h);
        Some((
            ImageNode {
                rect: Some(crop),
                ..ImageNode::new(handle.clone())
            },
            Node {
                position_type: PositionType::Absolute,
                left: percent(l * 100.0),
                top: percent(t * 100.0),
                right: percent((1.0 - r) * 100.0),
                bottom: percent((1.0 - bottom) * 100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
    }

    /// The frame of a kind.
    pub fn get(&self, kind: CardKind) -> Handle<Image> {
        (self.0.iter().find(|(n, _)| *n == kind))
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    }

    /// The node showing a frame behind a card's face: it fills the card, the parent decides its place.
    /// With `art` the artwork whole (`stats`: with its stat panels), else the flat frame of the kind, as a 9-slice.
    pub fn node(&self, kind: CardKind, art: bool, stats: bool) -> impl Bundle + use<> {
        let slicer = TextureSlicer {
            border: BorderRect::all(SLICE),
            ..default()
        };
        let image = if art {
            ImageNode::new(if stats {
                self.1.clone()
            } else {
                self.2.clone()
            })
        } else {
            ImageNode::new(self.get(kind)).with_mode(NodeImageMode::Sliced(slicer))
        };
        (
            image,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                ..default()
            },
            Pickable::IGNORE,
        )
    }
}

/// The artwork with its stat plates, its strip between the plates opened for the picture to show.
fn decode_open(bytes: &[u8]) -> Option<Image> {
    let mut art = cardgen::image::Rgba::from_png(bytes)?;
    let [gl, gt, gr, gb] = GAP;
    let (w, h) = (art.width as f32, art.height as f32);
    art.clear_dark(
        (gl * w) as u32,
        (gt * h) as u32,
        (gr * w) as u32,
        (gb * h) as u32,
    );
    Some(texture(art))
}

/// An RGBA PNG (8 bits) as a texture; `None` if it is not one.
fn decode(bytes: &[u8]) -> Option<Image> {
    cardgen::image::Rgba::from_png(bytes).map(texture)
}

fn texture(art: cardgen::image::Rgba) -> Image {
    Image::new(
        Extent3d {
            width: art.width,
            height: art.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        art.data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_decodes_and_is_larger_than_its_border() {
        for (kind, bytes) in FRAMES {
            let image = decode(bytes).unwrap_or_else(|| panic!("{kind:?} is not an RGBA8 PNG"));
            let side = image.width().min(image.height()) as f32;
            assert!(
                side > 2.0 * SLICE,
                "{kind:?} is smaller than its two borders"
            );
            let data = image.data.as_deref().unwrap_or_default();
            assert!(data.chunks(4).any(|p| p[3] > 200), "{kind:?} is blank");
        }
        for (id, bytes) in PICTURES {
            assert!(decode(bytes).is_some(), "{id} is not an RGBA8 PNG");
        }
        assert!(decode(ART).is_some(), "the artwork is not an RGBA8 PNG");
        assert!(
            decode(ART_PLAIN).is_some(),
            "the plain artwork is not an RGBA8 PNG"
        );
        for [l, t, r, b] in [NAME_PANEL, LEFT_PANEL, RIGHT_PANEL] {
            assert!(0.0 <= l && l < r && r <= 1.0 && 0.0 <= t && t < b && b <= 1.0);
        }
        let [l, t, r, b] = ART_WINDOW;
        assert!(0.0 <= l && l < r && r <= 1.0 && NAME_PANEL[3] <= t && t < b && b <= LEFT_PANEL[1]);
        const { assert!(LEFT_PANEL[2] < RIGHT_PANEL[0]) };
    }
}
