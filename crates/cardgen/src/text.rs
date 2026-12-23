//! Text on an image: lines of a bold font, centred in a rectangle.

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

use crate::image::Rgba;

const BOLD: &[u8] = include_bytes!("../../client/assets/fonts/AlegreyaSans-Bold.ttf");

fn font() -> Option<FontRef<'static>> {
    FontRef::try_from_slice(BOLD).ok()
}

/// Draw `text` (lines split at `\n`) centred in the rectangle (left, top, right, bottom) in pixels.
pub fn centered(img: &mut Rgba, text: &str, rect: [f32; 4], size: f32, ink: [u8; 3]) {
    let Some(font) = font() else { return };
    let scaled = font.as_scaled(PxScale::from(size));
    let line_h = scaled.ascent() - scaled.descent() + scaled.line_gap();
    let lines: Vec<&str> = text.lines().collect();
    let [l, t, r, b] = rect;
    let block = line_h * lines.len() as f32;
    let mut y = t + ((b - t) - block) / 2.0 + scaled.ascent();
    for line in lines {
        let width: f32 = line
            .chars()
            .map(|c| scaled.h_advance(scaled.glyph_id(c)))
            .sum();
        let mut x = l + ((r - l) - width) / 2.0;
        for c in line.chars() {
            let id = scaled.glyph_id(c);
            let glyph = id.with_scale_and_position(PxScale::from(size), ab_glyph::point(x, y));
            if let Some(out) = font.outline_glyph(glyph) {
                let bb = out.px_bounds();
                out.draw(|gx, gy, k| {
                    img.blend(
                        bb.min.x as i32 + gx as i32,
                        bb.min.y as i32 + gy as i32,
                        ink,
                        k,
                    );
                });
            }
            x += scaled.h_advance(id);
        }
        y += line_h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_opaque_pixels(img: &Rgba) -> usize {
        let (chunks, _) = img.data.as_chunks::<4>();
        chunks.iter().filter(|px| px[3] > 0).count()
    }

    #[test]
    fn centered_with_empty_text_leaves_image_unchanged() {
        let mut img = Rgba::blank(100, 50);
        let before = img.data.clone();
        centered(&mut img, "", [0.0, 0.0, 100.0, 50.0], 16.0, [255, 255, 255]);
        assert_eq!(img.data, before, "empty text should not modify image");
    }

    #[test]
    fn centered_draws_some_pixels() {
        let mut img = Rgba::blank(200, 100);
        centered(
            &mut img,
            "Hello",
            [0.0, 0.0, 200.0, 100.0],
            24.0,
            [255, 255, 255],
        );
        assert!(
            count_opaque_pixels(&img) > 0,
            "text should draw some pixels"
        );
    }

    #[test]
    fn centered_respects_ink_color() {
        let mut img = Rgba::blank(200, 100);
        centered(&mut img, "Hi", [0.0, 0.0, 200.0, 100.0], 24.0, [255, 0, 0]);
        // Find a pixel that was drawn and check its color
        let (chunks, _) = img.data.as_chunks::<4>();
        for px in chunks {
            if px[3] > 200 {
                // Mostly opaque pixel should have the ink color
                assert!(
                    px[0] > 200 && px[1] < 50 && px[2] < 50,
                    "expected red ink, got [{}, {}, {}]",
                    px[0],
                    px[1],
                    px[2]
                );
                return;
            }
        }
        panic!("no drawn pixel found");
    }

    #[test]
    fn centered_handles_multiline_text() {
        let mut img = Rgba::blank(200, 200);
        centered(
            &mut img,
            "Line one\nLine two\nLine three",
            [0.0, 0.0, 200.0, 200.0],
            20.0,
            [255, 255, 255],
        );
        assert!(count_opaque_pixels(&img) > 0, "multiline text should draw");
    }

    #[test]
    fn centered_handles_single_character() {
        let mut img = Rgba::blank(100, 100);
        centered(
            &mut img,
            "A",
            [0.0, 0.0, 100.0, 100.0],
            32.0,
            [255, 255, 255],
        );
        assert!(
            count_opaque_pixels(&img) > 0,
            "single character should draw"
        );
    }

    #[test]
    fn centered_with_zero_size_does_not_panic() {
        let mut img = Rgba::blank(100, 100);
        // Should not panic, may or may not draw
        centered(
            &mut img,
            "Hi",
            [0.0, 0.0, 100.0, 100.0],
            0.0,
            [255, 255, 255],
        );
    }

    #[test]
    fn centered_with_tiny_rect_does_not_panic() {
        let mut img = Rgba::blank(100, 100);
        centered(
            &mut img,
            "Hi",
            [50.0, 50.0, 51.0, 51.0],
            16.0,
            [255, 255, 255],
        );
    }

    #[test]
    fn centered_with_rect_outside_image_does_not_panic() {
        let mut img = Rgba::blank(100, 100);
        centered(
            &mut img,
            "Hi",
            [-50.0, -50.0, -40.0, -40.0],
            16.0,
            [255, 255, 255],
        );
    }

    #[test]
    fn centered_larger_text_draws_more_pixels() {
        let mut small = Rgba::blank(200, 100);
        centered(
            &mut small,
            "Hi",
            [0.0, 0.0, 200.0, 100.0],
            12.0,
            [255, 255, 255],
        );
        let small_count = count_opaque_pixels(&small);

        let mut large = Rgba::blank(200, 100);
        centered(
            &mut large,
            "Hi",
            [0.0, 0.0, 200.0, 100.0],
            48.0,
            [255, 255, 255],
        );
        let large_count = count_opaque_pixels(&large);

        assert!(
            large_count > small_count,
            "larger font should draw more pixels: small={small_count}, large={large_count}"
        );
    }
}
