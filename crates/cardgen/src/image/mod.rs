//! A bare RGBA8 image and the few things the builder does with one: decode a PNG, draw one over another, encode.

/// Width, height and straight-alpha RGBA bytes, row after row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// A rectangle of an image: its top left corner and its size, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    /// Where `image` lands when drawn at its own size with its top left corner at (x, y).
    pub fn of(image: &Rgba, x: i32, y: i32) -> Rect {
        Rect {
            x,
            y,
            w: image.width,
            h: image.height,
        }
    }
}

impl Rgba {
    pub fn blank(width: u32, height: u32) -> Rgba {
        Rgba {
            width,
            height,
            data: vec![0; (width * height * 4) as usize],
        }
    }

    /// An RGBA 8-bit PNG; `None` for anything else.
    pub fn from_png(bytes: &[u8]) -> Option<Rgba> {
        let mut reader = png::Decoder::new(bytes).read_info().ok()?;
        let mut data = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut data).ok()?;
        if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
            return None;
        }
        data.truncate(info.buffer_size());
        Some(Rgba {
            width: info.width,
            height: info.height,
            data,
        })
    }

    /// Cover the rectangle with `color` at opacity `k`.
    pub fn fill_rect(&mut self, area: Rect, color: [u8; 3], k: f32) {
        let Rect { x, y, w, h } = area;
        for dy in 0..h as i32 {
            for dx in 0..w as i32 {
                self.blend(x + dx, y + dy, color, k);
            }
        }
    }

    /// A white SVG drawn `side` pixels wide at most, every pixel of it in `tint` (its alpha kept).
    pub fn from_svg(svg: &[u8], side: u32, tint: [u8; 3]) -> Option<Rgba> {
        let map = draw_svg(svg, side)?;
        let data = map
            .pixels()
            .iter()
            .flat_map(|p| [tint[0], tint[1], tint[2], p.alpha()])
            .collect();
        Some(Rgba {
            width: side,
            height: side,
            data,
        })
    }

    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut w) = enc.write_header() {
            // Writing to a Vec cannot fail.
            let _ = w.write_image_data(&self.data);
        }
        out
    }

    /// The middle of the image, its sides cut so that it is `ratio` wide for 1 high (unchanged if narrower already).
    pub fn crop_to_ratio(&self, ratio: f32) -> Rgba {
        let keep = ((self.height as f32 * ratio) as u32).clamp(1, self.width);
        let from = (self.width - keep) / 2;
        let mut out = Rgba::blank(keep, self.height);
        for y in 0..self.height {
            let src = ((y * self.width + from) * 4) as usize;
            let dst = (y * keep * 4) as usize;
            let n = (keep * 4) as usize;
            out.data[dst..dst + n].copy_from_slice(&self.data[src..src + n]);
        }
        out
    }

    /// Make the dark grey pixels of the rectangle transparent (the colored vine stays).
    pub fn clear_dark(&mut self, left: u32, top: u32, right: u32, bottom: u32) {
        for y in top..bottom.min(self.height) {
            for x in left..right.min(self.width) {
                let i = ((y * self.width + x) * 4) as usize;
                let rgb = &self.data[i..i + 3];
                let (hi, lo) = (rgb.iter().max().copied(), rgb.iter().min().copied());
                if let (Some(hi), Some(lo)) = (hi, lo)
                    && (30..100).contains(&hi)
                    && hi - lo < 30
                {
                    self.data[i + 3] = 0;
                }
            }
        }
    }

    fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.data[i],
            self.data[i + 1],
            self.data[i + 2],
            self.data[i + 3],
        ]
    }

    /// Blend one pixel of colour `c` (straight alpha) with coverage `k` (0..=1) over the image.
    pub fn blend(&mut self, x: i32, y: i32, c: [u8; 3], k: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = ((y as u32 * self.width + x as u32) * 4) as usize;
        let a = k.clamp(0.0, 1.0);
        let da = self.data[i + 3] as f32 / 255.0;
        let oa = a + da * (1.0 - a);
        if oa <= 0.0 {
            return;
        }
        for ch in 0..3 {
            let top = c[ch] as f32 * a;
            let under = self.data[i + ch] as f32 * da * (1.0 - a);
            self.data[i + ch] = ((top + under) / oa).round() as u8;
        }
        self.data[i + 3] = (oa * 255.0).round() as u8;
    }

    /// Draw `src` over the rectangle `area` of this image, stretched to fill it (bilinear).
    pub fn draw_scaled(&mut self, src: &Rgba, area: Rect) {
        let Rect { x, y, w, h } = area;
        if (src.width, src.height) == (w, h) {
            return self.draw(src, x, y);
        }
        for dy in 0..h {
            for dx in 0..w {
                let fx = (dx as f32 + 0.5) / w as f32 * src.width as f32 - 0.5;
                let fy = (dy as f32 + 0.5) / h as f32 * src.height as f32 - 0.5;
                let p = src.sample(fx, fy);
                self.blend_px(x + dx as i32, y + dy as i32, p);
            }
        }
    }

    /// Draw `src` over the image at (x, y), pixel for pixel: what is clear is skipped, what is solid is copied.
    fn draw(&mut self, src: &Rgba, x: i32, y: i32) {
        for sy in 0..src.height {
            for sx in 0..src.width {
                let p = src.at(sx, sy);
                match p[3] {
                    0 => {}
                    255 => {
                        let (tx, ty) = (x + sx as i32, y + sy as i32);
                        if tx >= 0 && ty >= 0 && tx < self.width as i32 && ty < self.height as i32 {
                            let i = ((ty as u32 * self.width + tx as u32) * 4) as usize;
                            self.data[i..i + 4].copy_from_slice(&p);
                        }
                    }
                    _ => self.blend_px(x + sx as i32, y + sy as i32, p),
                }
            }
        }
    }

    fn blend_px(&mut self, x: i32, y: i32, p: [u8; 4]) {
        self.blend(x, y, [p[0], p[1], p[2]], p[3] as f32 / 255.0);
    }

    /// Bilinear sample at fractional pixel coordinates (premultiplied, so a clear pixel adds no colour).
    fn sample(&self, fx: f32, fy: f32) -> [u8; 4] {
        let x0 = fx.floor();
        let y0 = fy.floor();
        let (tx, ty) = (fx - x0, fy - y0);
        let clamp = |v: f32, max: u32| (v.max(0.0) as u32).min(max - 1);
        let (xa, xb) = (clamp(x0, self.width), clamp(x0 + 1.0, self.width));
        let (ya, yb) = (clamp(y0, self.height), clamp(y0 + 1.0, self.height));
        let taps = [
            (self.at(xa, ya), (1.0 - tx) * (1.0 - ty)),
            (self.at(xb, ya), tx * (1.0 - ty)),
            (self.at(xa, yb), (1.0 - tx) * ty),
            (self.at(xb, yb), tx * ty),
        ];
        let mut acc = [0.0f32; 4];
        for (p, wgt) in taps {
            let a = p[3] as f32 / 255.0;
            for ch in 0..3 {
                acc[ch] += p[ch] as f32 * a * wgt;
            }
            acc[3] += a * wgt;
        }
        if acc[3] <= 0.0 {
            return [0, 0, 0, 0];
        }
        [
            (acc[0] / acc[3]).round() as u8,
            (acc[1] / acc[3]).round() as u8,
            (acc[2] / acc[3]).round() as u8,
            (acc[3] * 255.0).round() as u8,
        ]
    }
}

/// The SVG on a square pixmap, scaled so that its longer side is `side`.
fn draw_svg(svg: &[u8], side: u32) -> Option<resvg::tiny_skia::Pixmap> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    let mut map = tiny_skia::Pixmap::new(side, side)?;
    let k = side as f32 / tree.size().width().max(tree.size().height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(k, k),
        &mut map.as_mut(),
    );
    Some(map)
}

#[cfg(test)]
mod tests;
