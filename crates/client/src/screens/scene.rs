//! The scene behind a screen: its biome's frame and its own subject, closer and darker a page deeper, dimmed
//! under the words. A screen of cards veils it; over the board it is opaque (`cover`).

use crate::layout::event as layout;
use crate::layout::{Layout, sizes};
use crate::look::backdrop::whole;
use crate::look::scene::{Layer, drawing};
use crate::look::shrink::Shrink;
use crate::look::theme;
use crate::place;
use crate::state::Fight;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy::ui::{ColorStop, LinearGradient};
use presenter::scene as canvas;
use presenter::view::SceneView;

/// How much darker each page deeper is.
const DEPTH_DARK: f32 = 0.14;
/// How much of the scene a veil hides, behind a screen of cards.
const VEIL: f32 = 0.78;

pub(crate) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, scene: &SceneView) {
    let l = f.layout;
    parts(c, l, scene);
    veil(c, DEPTH_DARK * scene.depth as f32);
    let screen = l.screen();
    let clear = theme::BACKGROUND.with_alpha(0.0);
    let shade = |alpha| theme::BACKGROUND.with_alpha(alpha);
    let top = layout::head(l).max.y;
    fade(
        c,
        Rect::new(0.0, 0.0, screen.x, top),
        vec![(shade(0.85), 0.0), (shade(0.55), 60.0), (clear, 100.0)],
    );
    let from = screen.y * l.pick(0.45, 0.35);
    fade(
        c,
        Rect::new(0.0, from, screen.x, screen.y),
        vec![(clear, 0.0), (shade(0.82), 45.0), (shade(0.97), 100.0)],
    );
}

/// The scene behind a screen of cards: the whole of it, veiled.
pub(crate) fn behind(c: &mut ChildSpawnerCommands, f: &Fight, scene: &SceneView) {
    parts(c, f.layout, scene);
    veil(c, VEIL);
}

/// Hides this much of what is drawn so far, for the words over it to be read.
pub(crate) fn veil(c: &mut ChildSpawnerCommands, alpha: f32) {
    let dark = theme::BACKGROUND.with_alpha(alpha);
    c.spawn((whole(), BackgroundColor(dark), Pickable::IGNORE));
}

/// The column of the title, on the dark top of the scene.
pub(crate) fn head<'a>(c: &'a mut ChildSpawnerCommands, f: &Fight) -> EntityCommands<'a> {
    // Centered over the subject: the phone's head keeps as far from the right as from its RunBar chip.
    let at = layout::head(f.layout);
    let right = f.layout.screen().x - at.min.x;
    column(c, Rect::new(at.min.x, at.min.y, right, at.max.y))
}

/// The column of what a screen says and offers, under the subject.
pub(crate) fn foot<'a>(c: &'a mut ChildSpawnerCommands, f: &Fight) -> EntityCommands<'a> {
    column(c, layout::foot(f.layout))
}

fn column<'a>(c: &'a mut ChildSpawnerCommands, at: Rect) -> EntityCommands<'a> {
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(sizes::SPACE_XS),
        overflow: Overflow::clip(),
        ..place(at)
    };
    c.spawn((node, Shrink, Pickable::IGNORE))
}

/// The scene's picture alone, or the painted one in its place.
pub(crate) fn parts(c: &mut ChildSpawnerCommands, l: Layout, scene: &SceneView) {
    let at = layout::scene(l, scene.depth);
    if drawing(&scene.id).is_some() {
        let layer = Layer::Drawing(scene.id.clone());
        picture(c, layer, at, ImageNode::default());
    } else {
        let subject = canvas::subject(&scene.id).unwrap_or_default();
        let unit = at.width() / canvas::CANVAS.0;
        let (scale, ground) = layout::subject(l);
        // The frame fills the canvas; the subject shrinks toward the middle of its ground line.
        let frame = canvas::frame(&scene.biome)
            .iter()
            .map(|p| (p, 1.0, canvas::GROUND));
        let middle = Vec2::new(canvas::CANVAS.0 / 2.0, canvas::GROUND);
        for (p, scale, ground) in frame.chain(subject.iter().map(|p| (p, scale, ground))) {
            let from = (Vec2::new(p.x, p.y) - middle) * scale;
            let min = at.min + (Vec2::new(middle.x, ground) + from) * unit;
            let on = Rect::from_corners(min, min + Vec2::new(p.width, p.height) * scale * unit);
            let [r, g, b] = p.color;
            let image = ImageNode {
                color: Color::srgb_u8(r, g, b),
                image_mode: NodeImageMode::Stretch,
                ..default()
            };
            picture(c, Layer::Shape(p.icon.name()), on, image);
        }
    }
}

fn picture(c: &mut ChildSpawnerCommands, layer: Layer, at: Rect, image: ImageNode) {
    c.spawn((layer, image, place(at), Pickable::IGNORE));
}

fn fade(c: &mut ChildSpawnerCommands, at: Rect, stops: Vec<(Color, f32)>) {
    let stops = stops.into_iter();
    let stops = stops
        .map(|(color, at)| ColorStop::percent(color, at))
        .collect();
    c.spawn((
        place(at),
        BackgroundGradient::from(LinearGradient::to_bottom(stops)),
        Pickable::IGNORE,
    ));
}
