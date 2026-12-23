//! The icons as textures: white, tinted where they are drawn. Rasterized once, at startup. Also holds
//! the card frames, loaded with them, as every card is drawn with both.

use crate::look::baked::Baked;
use crate::look::frames::Frames;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use presenter::Icon;
use presenter::view::CardKind;

const SIZE: u32 = 128;

#[derive(Resource)]
pub struct Icons(Vec<(Icon, Handle<Image>)>, Frames, Baked);

impl Icons {
    pub fn get(&self, icon: Icon) -> Handle<Image> {
        self.0
            .iter()
            .find(|(i, _)| *i == icon)
            .map(|(_, h)| h.clone())
            .unwrap_or_default()
    }

    /// The frame node of a card's kind, to spawn first in its face.
    pub fn frame(&self, kind: CardKind, art: bool, stats: bool) -> impl Bundle + use<> {
        self.1.node(kind, art, stats)
    }

    /// The picture of a card, to spawn before its frame; `None` for a card without one.
    pub fn picture(&self, id: &str) -> Option<impl Bundle + use<>> {
        self.1.picture(id)
    }

    /// The cards built by `cardgen`.
    pub fn baked(&self) -> &Baked {
        &self.2
    }

    /// An icon node. The parent decides where it is.
    pub fn node(&self, icon: Icon, size: f32, color: Color) -> impl Bundle + use<> {
        (
            ImageNode::new(self.get(icon)).with_color(color),
            Node {
                width: px(size),
                height: px(size),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        )
    }
}

impl FromWorld for Icons {
    fn from_world(world: &mut World) -> Icons {
        let mut images = world.resource_mut::<Assets<Image>>();
        let frames = Frames::load(&mut images);
        let baked = Baked::new(&images);
        Icons(
            Icon::ALL
                .iter()
                .filter_map(|&i| Some((i, images.add(image(rgba(i.svg())?)))))
                .collect(),
            frames,
            baked,
        )
    }
}

fn image(data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// `SIZE` x `SIZE` pixels, alpha not premultiplied (as Bevy wants it). Every icon is one white shape.
fn rgba(svg: &[u8]) -> Option<Vec<u8>> {
    cardgen::image::Rgba::from_svg(svg, SIZE, [255; 3]).map(|r| r.data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_pixels() {
        for i in Icon::ALL {
            let p = rgba(i.svg()).unwrap_or_default();
            assert!(p.chunks(4).any(|c| c[3] > 200), "{} is blank", i.name());
        }
    }
}
