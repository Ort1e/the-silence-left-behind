//! How things look: colors and font, icons, card frames and faces, buttons, the backdrop, and the parts
//! every screen is built of (`docs/design/ui/system.md`; what they share is in `part.rs`).

pub mod backdrop;
pub mod baked;
pub mod books;
pub mod button;
pub mod card;
pub mod card_big;
pub mod card_face;
pub mod card_name;
pub mod confirm_dialog;
pub mod detail_box;
pub mod emblem;
pub mod flags;
pub mod frames;
pub mod hit_box;
pub mod icons;
pub mod message;
pub mod new_mark;
pub mod panel;
pub mod part;
pub mod run_bar;
pub mod scene;
pub mod shrink;
pub mod terms;
pub mod theme;
pub mod z;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use cardgen::image::Rgba;

/// A picture as a texture (alpha not premultiplied, as Bevy wants it).
pub(crate) fn texture(art: Rgba) -> Image {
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
