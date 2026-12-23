//! What every card shares, made once: the frame scaled to a width, and an icon at a size and tint.

use crate::image::{Rect, Rgba};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

const FRAME: &[u8] = include_bytes!("../../client/assets/cards/frame_art_plain.png");
const FRAME_STATS: &[u8] = include_bytes!("../../client/assets/cards/frame_art.png");

type Frames = HashMap<(bool, u32), Arc<Rgba>>;
type Icons = HashMap<(u64, u32, [u8; 3]), Arc<Rgba>>;

static FRAMES: Mutex<Option<Frames>> = Mutex::new(None);
static ICONS: Mutex<Option<Icons>> = Mutex::new(None);

/// The frame (with the numbers' plates if `stats`) drawn at `width`, 3:4. Copy it before changing it.
pub fn frame_layer(stats: bool, width: u32) -> Option<Arc<Rgba>> {
    let mut frames = FRAMES.lock().ok()?;
    let frames = frames.get_or_insert_with(HashMap::new);
    if let Some(f) = frames.get(&(stats, width)) {
        return Some(f.clone());
    }
    let frame = Rgba::from_png(if stats { FRAME_STATS } else { FRAME })?;
    let mut layer = Rgba::blank(width, width * 4 / 3);
    let whole = Rect::of(&layer, 0, 0);
    layer.draw_scaled(&frame, whole);
    let layer = Arc::new(layer);
    frames.insert((stats, width), layer.clone());
    Some(layer)
}

/// An SVG drawn `side` pixels wide, in one color.
pub fn icon(svg: &[u8], side: u32, tint: [u8; 3]) -> Option<Arc<Rgba>> {
    let mut hasher = DefaultHasher::new();
    svg.hash(&mut hasher);
    let key = (hasher.finish(), side, tint);
    let mut icons = ICONS.lock().ok()?;
    let icons = icons.get_or_insert_with(HashMap::new);
    if let Some(i) = icons.get(&key) {
        return Some(i.clone());
    }
    let image = Arc::new(Rgba::from_svg(svg, side, tint)?);
    icons.insert(key, image.clone());
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A minimal valid SVG (a red square)
    const TEST_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect width="10" height="10" fill="red"/></svg>"#;

    #[test]
    fn frame_layer_returns_some_for_valid_request() {
        let result = frame_layer(false, 300);
        assert!(result.is_some(), "frame_layer(false, 300) should succeed");
    }

    #[test]
    fn frame_layer_stats_returns_some() {
        let result = frame_layer(true, 300);
        assert!(result.is_some(), "frame_layer(true, 300) should succeed");
    }

    #[test]
    fn frame_layer_caches_results() {
        let first = frame_layer(false, 300).expect("first call");
        let second = frame_layer(false, 300).expect("second call");
        // Same Arc pointer means cached
        assert!(Arc::ptr_eq(&first, &second), "expected cached Arc");
    }

    #[test]
    fn frame_layer_different_widths_are_different_entries() {
        let a = frame_layer(false, 300).expect("300");
        let b = frame_layer(false, 600).expect("600");
        assert!(
            !Arc::ptr_eq(&a, &b),
            "different widths should be different entries"
        );
    }

    #[test]
    fn frame_layer_stats_and_plain_are_different() {
        let plain = frame_layer(false, 300).expect("plain");
        let stats = frame_layer(true, 300).expect("stats");
        assert!(
            !Arc::ptr_eq(&plain, &stats),
            "stats and plain should differ"
        );
    }

    #[test]
    fn frame_layer_dimensions_are_3_to_4() {
        let frame = frame_layer(false, 300).expect("frame");
        assert_eq!(frame.width, 300);
        assert_eq!(frame.height, 300 * 4 / 3);
    }

    #[test]
    fn icon_returns_some_for_valid_svg() {
        let result = icon(TEST_SVG, 32, [255, 0, 0]);
        assert!(result.is_some(), "icon should decode valid SVG");
    }

    #[test]
    fn icon_caches_results() {
        let first = icon(TEST_SVG, 32, [255, 0, 0]).expect("first");
        let second = icon(TEST_SVG, 32, [255, 0, 0]).expect("second");
        assert!(Arc::ptr_eq(&first, &second), "expected cached Arc");
    }

    #[test]
    fn icon_different_tints_are_different_entries() {
        let red = icon(TEST_SVG, 32, [255, 0, 0]).expect("red");
        let blue = icon(TEST_SVG, 32, [0, 0, 255]).expect("blue");
        assert!(!Arc::ptr_eq(&red, &blue), "different tints should differ");
    }

    #[test]
    fn icon_different_sizes_are_different_entries() {
        let small = icon(TEST_SVG, 16, [255, 0, 0]).expect("small");
        let large = icon(TEST_SVG, 64, [255, 0, 0]).expect("large");
        assert!(
            !Arc::ptr_eq(&small, &large),
            "different sizes should differ"
        );
    }

    #[test]
    fn icon_dimensions_are_square() {
        let img = icon(TEST_SVG, 48, [255, 0, 0]).expect("icon");
        assert_eq!(img.width, 48);
        assert_eq!(img.height, 48);
    }

    #[test]
    fn icon_applies_tint_to_rgb_keeps_alpha() {
        let img = icon(TEST_SVG, 16, [10, 20, 30]).expect("icon");
        // Find a pixel with non-zero alpha and check its RGB
        for i in 0..(img.width * img.height) as usize {
            let alpha = img.data[i * 4 + 3];
            if alpha > 0 {
                assert_eq!(img.data[i * 4], 10, "R channel should be tinted");
                assert_eq!(img.data[i * 4 + 1], 20, "G channel should be tinted");
                assert_eq!(img.data[i * 4 + 2], 30, "B channel should be tinted");
                return;
            }
        }
        panic!("no pixel with alpha > 0 found");
    }

    #[test]
    fn icon_invalid_svg_returns_none() {
        let result = icon(b"not an svg", 32, [255, 0, 0]);
        assert!(result.is_none(), "invalid SVG should return None");
    }
}
