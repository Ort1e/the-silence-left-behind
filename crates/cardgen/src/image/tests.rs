use super::*;

fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Rgba {
    let mut img = Rgba::blank(width, height);
    for i in 0..(width * height) as usize {
        img.data[i * 4..i * 4 + 4].copy_from_slice(&rgba);
    }
    img
}

// --- Rgba::blank ---

#[test]
fn blank_creates_transparent_image() {
    let img = Rgba::blank(4, 3);
    assert_eq!(img.width, 4);
    assert_eq!(img.height, 3);
    assert_eq!(img.data.len(), 4 * 3 * 4);
    assert!(img.data.iter().all(|&b| b == 0));
}

// --- Rect::of ---

#[test]
fn rect_of_uses_image_dimensions() {
    let img = Rgba::blank(10, 20);
    let r = Rect::of(&img, 5, 7);
    assert_eq!(r.x, 5);
    assert_eq!(r.y, 7);
    assert_eq!(r.w, 10);
    assert_eq!(r.h, 20);
}

// --- blend ---

#[test]
fn blend_out_of_bounds_is_noop() {
    let mut img = solid(4, 4, [100, 100, 100, 255]);
    let before = img.data.clone();
    img.blend(-1, 0, [255, 0, 0], 1.0);
    img.blend(0, -1, [255, 0, 0], 1.0);
    img.blend(4, 0, [255, 0, 0], 1.0);
    img.blend(0, 4, [255, 0, 0], 1.0);
    assert_eq!(img.data, before);
}

#[test]
fn blend_full_opacity_replaces_color() {
    let mut img = solid(2, 2, [0, 0, 0, 255]);
    img.blend(0, 0, [255, 0, 0], 1.0);
    let i = 0;
    assert_eq!(img.data[i], 255);
    assert_eq!(img.data[i + 1], 0);
    assert_eq!(img.data[i + 2], 0);
    assert_eq!(img.data[i + 3], 255);
}

#[test]
fn blend_zero_opacity_is_noop() {
    let mut img = solid(2, 2, [100, 100, 100, 255]);
    let before = img.data.clone();
    img.blend(0, 0, [255, 0, 0], 0.0);
    assert_eq!(img.data, before);
}

#[test]
fn blend_half_opacity_blends_colors() {
    let mut img = solid(2, 2, [0, 0, 0, 255]);
    img.blend(0, 0, [255, 255, 255], 0.5);
    let i = 0;
    // 50% white over 100% opaque black = ~128 grey
    assert!((img.data[i] as i32 - 128).abs() <= 1, "got {}", img.data[i]);
    assert!(
        (img.data[i + 1] as i32 - 128).abs() <= 1,
        "got {}",
        img.data[i + 1]
    );
    assert!(
        (img.data[i + 2] as i32 - 128).abs() <= 1,
        "got {}",
        img.data[i + 2]
    );
    assert_eq!(img.data[i + 3], 255);
}

#[test]
fn blend_clamps_coverage() {
    let mut img = solid(2, 2, [0, 0, 0, 255]);
    img.blend(0, 0, [255, 0, 0], 2.0); // should clamp to 1.0
    assert_eq!(img.data[0], 255);
}

// --- fill_rect ---

#[test]
fn fill_rect_fills_area() {
    let mut img = Rgba::blank(4, 4);
    img.fill_rect(
        Rect {
            x: 1,
            y: 1,
            w: 2,
            h: 2,
        },
        [255, 0, 0],
        1.0,
    );
    // Corner (0,0) should be untouched
    assert_eq!(img.at(0, 0), [0, 0, 0, 0]);
    // Center (1,1) should be red
    assert_eq!(img.at(1, 1), [255, 0, 0, 255]);
    // Corner (3,3) should be untouched
    assert_eq!(img.at(3, 3), [0, 0, 0, 0]);
}

#[test]
fn fill_rect_with_partial_opacity() {
    let mut img = solid(2, 2, [0, 0, 0, 255]);
    img.fill_rect(
        Rect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        },
        [255, 255, 255],
        0.5,
    );
    let p = img.at(0, 0);
    assert!((p[0] as i32 - 128).abs() <= 1, "got {}", p[0]);
    assert_eq!(p[3], 255);
}

// --- draw (pixel-for-pixel) ---

#[test]
fn draw_skips_transparent_pixels() {
    let mut dst = solid(2, 2, [100, 100, 100, 255]);
    let mut src = Rgba::blank(1, 1); // fully transparent
    src.data[3] = 0; // alpha = 0
    dst.draw(&src, 0, 0);
    assert_eq!(dst.at(0, 0), [100, 100, 100, 255]);
}

#[test]
fn draw_copies_solid_pixels() {
    let mut dst = Rgba::blank(2, 2);
    let src = solid(1, 1, [255, 0, 0, 255]);
    dst.draw(&src, 0, 0);
    assert_eq!(dst.at(0, 0), [255, 0, 0, 255]);
}

#[test]
fn draw_blends_semi_transparent_pixels() {
    let mut dst = solid(2, 2, [0, 0, 0, 255]);
    let src = solid(1, 1, [255, 255, 255, 128]); // ~50% alpha
    dst.draw(&src, 0, 0);
    let p = dst.at(0, 0);
    assert!((p[0] as i32 - 128).abs() <= 2, "got {}", p[0]);
    assert_eq!(p[3], 255);
}

#[test]
fn draw_out_of_bounds_is_clipped() {
    let mut dst = Rgba::blank(2, 2);
    let src = solid(4, 4, [255, 0, 0, 255]);
    dst.draw(&src, -1, -1); // partially off-screen
    // Pixel (0,0) of dst corresponds to (1,1) of src, which is solid red
    assert_eq!(dst.at(0, 0), [255, 0, 0, 255]);
}

// --- draw_scaled ---

#[test]
fn draw_scaled_same_size_delegates_to_draw() {
    let mut dst = Rgba::blank(2, 2);
    let src = solid(2, 2, [255, 0, 0, 255]);
    dst.draw_scaled(
        &src,
        Rect {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        },
    );
    assert_eq!(dst.at(0, 0), [255, 0, 0, 255]);
    assert_eq!(dst.at(1, 1), [255, 0, 0, 255]);
}

#[test]
fn draw_scaled_stretches() {
    let mut dst = Rgba::blank(4, 4);
    let src = solid(1, 1, [255, 0, 0, 255]);
    dst.draw_scaled(
        &src,
        Rect {
            x: 0,
            y: 0,
            w: 4,
            h: 4,
        },
    );
    // All pixels should be red (stretched from 1x1)
    for y in 0..4 {
        for x in 0..4 {
            assert_eq!(dst.at(x, y), [255, 0, 0, 255], "pixel ({x},{y})");
        }
    }
}

#[test]
fn draw_scaled_shrinks() {
    let mut dst = Rgba::blank(1, 1);
    let src = solid(4, 4, [255, 0, 0, 255]);
    dst.draw_scaled(
        &src,
        Rect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        },
    );
    assert_eq!(dst.at(0, 0), [255, 0, 0, 255]);
}

// --- crop_to_ratio ---

#[test]
fn crop_to_ratio_wider_than_target_keeps_center() {
    // 4x2 image, crop to 1:1 ratio → keep 2 columns from center
    let mut img = Rgba::blank(4, 2);
    // Fill left half red, right half blue
    for y in 0..2 {
        for x in 0..2 {
            let i = ((y * 4 + x) * 4) as usize;
            img.data[i..i + 4].copy_from_slice(&[255, 0, 0, 255]);
        }
        for x in 2..4 {
            let i = ((y * 4 + x) * 4) as usize;
            img.data[i..i + 4].copy_from_slice(&[0, 0, 255, 255]);
        }
    }
    let cropped = img.crop_to_ratio(1.0);
    assert_eq!(cropped.width, 2);
    assert_eq!(cropped.height, 2);
    // Should have kept columns 1 and 2 (the center)
    // Column 1 was red, column 2 was blue
    assert_eq!(cropped.at(0, 0), [255, 0, 0, 255]);
    assert_eq!(cropped.at(1, 0), [0, 0, 255, 255]);
}

#[test]
fn crop_to_ratio_narrower_than_target_unchanged() {
    let img = solid(2, 4, [255, 0, 0, 255]);
    let cropped = img.crop_to_ratio(1.0); // wants square, but already taller than wide
    assert_eq!(cropped.width, 2);
    assert_eq!(cropped.height, 4);
}

#[test]
fn crop_to_ratio_clamps_to_min_one() {
    let img = solid(100, 1, [255, 0, 0, 255]);
    let cropped = img.crop_to_ratio(0.01); // very narrow ratio
    assert!(cropped.width >= 1);
}

// --- clear_dark ---

#[test]
fn clear_dark_removes_dark_grey_pixels() {
    let mut img = Rgba::blank(4, 4);
    // Set some pixels to dark grey (hi-lo < 30, hi in 30..100)
    let i = 20; // pixel at (1,1) in a 4-wide image: (1*4+1)*4
    img.data[i..i + 4].copy_from_slice(&[60, 60, 60, 255]); // dark grey
    img.clear_dark(0, 0, 4, 4);
    assert_eq!(img.at(1, 1)[3], 0); // alpha should be 0
}

#[test]
fn clear_dark_keeps_colored_pixels() {
    let mut img = Rgba::blank(4, 4);
    let i = 20; // pixel at (1,1)
    img.data[i..i + 4].copy_from_slice(&[200, 50, 50, 255]); // red, hi-lo = 150 >= 30
    img.clear_dark(0, 0, 4, 4);
    assert_eq!(img.at(1, 1)[3], 255); // alpha unchanged
}

#[test]
fn clear_dark_keeps_bright_pixels() {
    let mut img = Rgba::blank(4, 4);
    let i = 20; // pixel at (1,1)
    img.data[i..i + 4].copy_from_slice(&[150, 150, 150, 255]); // hi = 150 >= 100
    img.clear_dark(0, 0, 4, 4);
    assert_eq!(img.at(1, 1)[3], 255); // alpha unchanged
}

#[test]
fn clear_dark_respects_rect_bounds() {
    let mut img = Rgba::blank(4, 4);
    // Dark grey at (0,0) and (3,3)
    for (x, y) in [(0, 0), (3, 3)] {
        let i = ((y * 4 + x) * 4) as usize;
        img.data[i..i + 4].copy_from_slice(&[60, 60, 60, 255]);
    }
    img.clear_dark(0, 0, 2, 2); // only clear top-left 2x2
    assert_eq!(img.at(0, 0)[3], 0); // cleared
    assert_eq!(img.at(3, 3)[3], 255); // not cleared (out of rect)
}

// --- to_png / from_png roundtrip ---

#[test]
fn png_roundtrip_preserves_pixels() {
    let img = solid(3, 2, [255, 128, 64, 255]);
    let png = img.to_png();
    let decoded = Rgba::from_png(&png).expect("should decode");
    assert_eq!(decoded.width, 3);
    assert_eq!(decoded.height, 2);
    assert_eq!(decoded.data, img.data);
}

#[test]
fn from_png_rejects_invalid_data() {
    assert!(Rgba::from_png(b"not a png").is_none());
}

// --- sample (bilinear) ---

#[test]
fn sample_at_integer_coords_returns_pixel() {
    let img = solid(2, 2, [255, 0, 0, 255]);
    let p = img.sample(0.0, 0.0);
    assert_eq!(p, [255, 0, 0, 255]);
}

#[test]
fn sample_at_halfway_blends() {
    let mut img = Rgba::blank(2, 1);
    img.data[0..4].copy_from_slice(&[255, 0, 0, 255]); // red
    img.data[4..8].copy_from_slice(&[0, 0, 255, 255]); // blue
    let p = img.sample(0.5, 0.0); // halfway between red and blue
    // Should be ~purple: R~128, B~128
    assert!((p[0] as i32 - 128).abs() <= 2, "R={}", p[0]);
    assert!((p[2] as i32 - 128).abs() <= 2, "B={}", p[2]);
    assert_eq!(p[3], 255);
}

#[test]
fn sample_clamps_out_of_bounds() {
    let img = solid(2, 2, [255, 0, 0, 255]);
    let p = img.sample(-10.0, -10.0);
    assert_eq!(p, [255, 0, 0, 255]);
    let p = img.sample(100.0, 100.0);
    assert_eq!(p, [255, 0, 0, 255]);
}

#[test]
fn sample_transparent_returns_clear() {
    let img = Rgba::blank(2, 2); // all transparent
    let p = img.sample(0.5, 0.5);
    assert_eq!(p, [0, 0, 0, 0]);
}
