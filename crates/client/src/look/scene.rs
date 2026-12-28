//! An event's scene as textures (`presenter::scene`): rasterized the first time it is shown, then kept.

use crate::Draw;
use crate::look::texture;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use cardgen::image::Rgba;
use presenter::Icon;

/// Pixels across an icon of a scene: far larger than on a button, to stay sharp.
const SIDE: u32 = 768;

/// An image node that takes a picture of a scene.
#[derive(Component, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Layer {
    /// An icon, white: the node tints it.
    Shape(&'static str),
    /// A painted picture in place of the whole scene, by the event's id.
    Drawing(String),
}

/// The painted picture of an event, named by its id, which replaces its vignette (PNG). None is painted yet: add
/// its arm here, as the cards' pictures have theirs (`frames.rs`).
pub fn drawing(_event: &str) -> Option<&'static [u8]> {
    None
}

#[derive(Resource, Default)]
struct Textures(HashMap<Layer, Handle<Image>>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Textures>()
        .add_systems(Update, fill.in_set(Draw::Buttons));
}

fn fill(
    mut added: Query<(&Layer, &mut ImageNode), Added<Layer>>,
    mut textures: ResMut<Textures>,
    mut images: ResMut<Assets<Image>>,
) {
    for (layer, mut node) in &mut added {
        let handle = textures.0.entry(layer.clone()).or_insert_with(|| {
            let art = picture(layer).unwrap_or_else(|| Rgba {
                width: 1,
                height: 1,
                data: vec![0; 4],
            });
            images.add(texture(art))
        });
        node.image = handle.clone();
    }
}

fn picture(layer: &Layer) -> Option<Rgba> {
    match layer {
        Layer::Shape(name) => Rgba::from_svg(Icon::from_name(name)?.svg(), SIDE, [255; 3]),
        Layer::Drawing(event) => Rgba::from_png(drawing(event)?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_of_a_scene_has_pixels() {
        let parts = presenter::scene::frame("old_theater").iter();
        let parts = parts.chain(presenter::scene::subject("hollow_well").expect("it has one"));
        for part in parts {
            let art = picture(&Layer::Shape(part.icon.name())).expect("it draws");
            assert_eq!((art.width, art.height), (SIDE, SIDE));
            assert!(art.data.chunks(4).any(|p| p[3] > 200), "{:?}", part.icon);
        }
    }
}
