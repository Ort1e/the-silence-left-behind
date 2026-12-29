//! Assembles a card: the picture in the window, the frame over it, the name in its panel.

use duel_core::Rarity;

use crate::image::{Rect, Rgba};
use crate::layout::{ART_WINDOW, GAP, NAME_PANEL, TEXT_INSET};
use crate::{name, text};

use crate::cache;
use std::sync::Arc;

/// The ink of a name on the white panel: dark, hued by the card's rarity (none: the enemy's cards, plain).
fn ink(rarity: Option<Rarity>) -> [u8; 3] {
    match rarity {
        None | Some(Rarity::Common) => [26, 26, 31],
        Some(Rarity::Uncommon) => [10, 97, 71],
        Some(Rarity::Rare) => [133, 87, 0],
        Some(Rarity::Unique) => [168, 61, 10],
    }
}

/// What a card is made of: its data, not its fight state (stats change live, the client draws them).
pub struct CardSpec<'a> {
    pub name: &'a str,
    /// An RGBA PNG; `None` leaves the window bare.
    pub picture: Option<&'a [u8]>,
    /// The artwork with its two stat panels (a monster) or without (a spell, a trap).
    pub stats: bool,
    /// Colors the name; `None` for a card with no rarity (the enemy's).
    pub rarity: Option<Rarity>,
    /// A white SVG and its tint, centred in the window of a card with no picture of its own.
    pub icon: Option<(&'a [u8], [u8; 3])>,
    /// A smaller one over the icon's lower right corner, on a dark plate.
    pub mark: Option<(&'a [u8], [u8; 3])>,
    /// A white SVG (a star, rings) and the number beside it, in a badge at the window's top left.
    pub level: Option<(&'a [u8], u8)>,
}

/// The card `width` pixels wide (3:4; the frame itself is 600 wide); `None` if the frame is unreadable.
pub fn compose(spec: &CardSpec, width: u32) -> Option<Rgba> {
    let height = width * 4 / 3;
    let (w, h) = (width as f32, height as f32);
    let mut card = Rgba::blank(width, height);
    let mut frame_layer = cache::frame_layer(spec.stats, width)?;
    if let Some(pic) = spec.picture.and_then(Rgba::from_png) {
        let [l, t, r, b] = ART_WINDOW;
        let (x, y) = ((l * w) as i32, (t * h) as i32);
        let [gl, gt, gr, gb] = GAP;
        // With stat plates the picture runs on down to the bottom of the strip between them, at its own scale:
        // its sides are cropped (under the frame's border and plates) rather than the strip left empty.
        let bottom = if spec.stats { gb } else { b };
        let (width, height) = (((r - l) * w) as u32, ((bottom - t) * h) as u32);
        let pic = pic.crop_to_ratio(width as f32 / height as f32);
        let window = Rect {
            x,
            y,
            w: width,
            h: height,
        };
        card.draw_scaled(&pic, window);
        if spec.stats {
            // The dark strip between the two stat plates gives way: the picture shows through.
            Arc::make_mut(&mut frame_layer).clear_dark(
                (gl * w) as u32,
                (gt * h) as u32,
                (gr * w) as u32,
                (gb * h) as u32,
            );
        }
    }
    if spec.picture.is_none()
        && let Some((svg, tint)) = spec.icon
        && let Some(icon) = cache::icon(svg, (0.4 * w) as u32, tint)
    {
        let [l, t, r, b] = ART_WINDOW;
        let x = ((l + r) * w / 2.0) as i32 - icon.width as i32 / 2;
        let y = ((t + b) * h / 2.0) as i32 - icon.height as i32 / 2;
        card.draw_scaled(&icon, Rect::of(&icon, x, y));
        if let Some((svg, tint)) = spec.mark {
            let corner = (x + icon.width as i32, y + icon.height as i32);
            mark(&mut card, svg, tint, corner);
        }
    }
    let whole = Rect::of(&card, 0, 0);
    card.draw_scaled(&frame_layer, whole);
    if let Some((svg, n)) = spec.level {
        badge(&mut card, svg, n);
    }
    let (lines, size) = name::fit(spec.name, w, h);
    let [l, t, r, b] = NAME_PANEL;
    let air = TEXT_INSET * w;
    text::centered(
        &mut card,
        &lines,
        [l * w + air, t * h + air, r * w - air, b * h - air],
        size,
        ink(spec.rarity),
    );
    Some(card)
}

/// The mark, centred on the icon's lower right corner.
fn mark(card: &mut Rgba, svg: &[u8], tint: [u8; 3], (x, y): (i32, i32)) {
    let side = (0.18 * card.width as f32) as u32;
    let (x, y) = (x - side as i32 / 2, y - side as i32 / 2);
    let plate = Rect {
        x,
        y,
        w: side,
        h: side,
    };
    card.fill_rect(plate, [20, 20, 25], 0.85);
    let pad = side / 10;
    if let Some(icon) = cache::icon(svg, side - 2 * pad, tint) {
        card.draw_scaled(&icon, Rect::of(&icon, x + pad as i32, y + pad as i32));
    }
}

/// The badge's right edge, as a share of the card's width.
const BADGE_RIGHT: f32 = 0.87;

/// The level: a dark badge at the top right of the picture, the symbol then the number, in white.
fn badge(card: &mut Rgba, svg: &[u8], n: u8) {
    let (w, h) = (card.width as f32, card.height as f32);
    let [_, t, ..] = ART_WINDOW;
    let side = (0.05 * h) as u32;
    let digits = n.to_string().len() as f32;
    let width = (side as f32 * (1.6 + 0.6 * digits)) as u32;
    // Right side, its edge short of the vine that climbs the window's border.
    let (x, y) = (
        (BADGE_RIGHT * w) as i32 - width as i32,
        (t * h + 0.015 * h) as i32,
    );
    let plate = Rect {
        x,
        y,
        w: width,
        h: side,
    };
    card.fill_rect(plate, [20, 20, 25], 0.72);
    let pad = side / 8;
    let Some(icon) = cache::icon(svg, side - 2 * pad, [255, 255, 255]) else {
        return;
    };
    card.draw_scaled(&icon, Rect::of(&icon, x + pad as i32, y + pad as i32));
    let left = (x as u32 + side) as f32;
    let rect = [
        left,
        y as f32,
        (x as u32 + width) as f32,
        (y as u32 + side) as f32,
    ];
    text::centered(
        card,
        &n.to_string(),
        rect,
        side as f32 * 0.8,
        [255, 255, 255],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_the_size_of_its_frame_and_has_a_name_on_it() {
        let plain = compose(
            &CardSpec {
                name: "",
                picture: None,
                stats: true,
                rarity: None,
                icon: None,
                mark: None,
                level: None,
            },
            600,
        )
        .expect("frame");
        let named = compose(
            &CardSpec {
                name: "Vigil Bell",
                picture: None,
                stats: true,
                rarity: None,
                icon: None,
                mark: None,
                level: None,
            },
            600,
        )
        .expect("frame");
        assert_eq!((named.width, named.height), (600, 800));
        assert_ne!(plain, named, "the name left no ink");
    }

    #[test]
    fn a_picture_shows_through_the_window() {
        let art = include_bytes!("../../client/assets/cards/art/hollow_plate.png");
        let bare = compose(
            &CardSpec {
                name: "A",
                picture: None,
                stats: false,
                rarity: None,
                icon: None,
                mark: None,
                level: None,
            },
            600,
        )
        .expect("frame");
        let with = compose(
            &CardSpec {
                name: "A",
                picture: Some(art),
                stats: false,
                rarity: None,
                icon: None,
                mark: None,
                level: None,
            },
            600,
        )
        .expect("frame");
        assert_ne!(bare, with);
    }

    #[test]
    fn rarity_colors_the_name_and_an_icon_fills_a_bare_window() {
        let spec = |rarity, icon| CardSpec {
            name: "Ash",
            picture: None,
            stats: false,
            rarity,
            icon,
            mark: None,
            level: None,
        };
        let svg: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="white"/></svg>"#;
        let plain = compose(&spec(None, None), 600).expect("frame");
        assert_ne!(
            plain,
            compose(&spec(Some(Rarity::Rare), None), 600).expect("frame")
        );
        assert_ne!(
            plain,
            compose(&spec(None, Some((svg, [200, 0, 0]))), 600).expect("frame")
        );
    }

    #[test]
    fn a_level_is_drawn_on_the_card() {
        let svg: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="white"/></svg>"#;
        let card = |level| {
            let spec = CardSpec {
                name: "Ash",
                picture: None,
                stats: false,
                rarity: None,
                icon: None,
                mark: None,
                level,
            };
            compose(&spec, 400).expect("frame")
        };
        assert_ne!(card(None), card(Some((svg, 4))));
        assert_ne!(card(Some((svg, 4))), card(Some((svg, 7))));
    }

    #[test]
    fn the_strip_between_the_stat_plates_shows_the_picture() {
        let art = include_bytes!("../../client/assets/cards/art/hollow_plate.png");
        let spec = CardSpec {
            name: "A",
            picture: Some(art),
            stats: true,
            rarity: None,
            icon: None,
            mark: None,
            level: None,
        };
        let card = compose(&spec, 600).expect("frame");
        // Left of the vine, inside the strip: the picture's paper, not the frame's dark.
        let (x, y) = (0.48 * 600.0, 0.9 * 800.0);
        let i = ((y as u32 * 600 + x as u32) * 4) as usize;
        assert!(card.data[i] > 150, "dark strip: {:?}", &card.data[i..i + 4]);
    }

    #[test]
    fn a_name_keeps_air_to_the_edge_of_its_panel() {
        let spec = CardSpec {
            name: "Reliquary - Aegis of Hush",
            picture: None,
            stats: false,
            rarity: None,
            icon: None,
            mark: None,
            level: None,
        };
        let with = compose(&spec, 600).expect("frame");
        let bare = compose(&CardSpec { name: "", ..spec }, 600).expect("frame");
        let [l, t, r, b] = NAME_PANEL;
        let air = (TEXT_INSET * 600.0) as u32;
        let (l, t, r, b) = (
            (l * 600.0) as u32,
            (t * 800.0) as u32,
            (r * 600.0) as u32,
            (b * 800.0) as u32,
        );
        for y in t..b {
            for x in l..r {
                let inside = x >= l + air && x < r - air && y >= t + air && y < b - air;
                let i = ((y * 600 + x) * 4) as usize;
                assert!(
                    inside || with.data[i..i + 4] == bare.data[i..i + 4],
                    "ink at {x},{y}"
                );
            }
        }
    }
}
