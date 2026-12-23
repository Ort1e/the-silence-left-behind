//! A card's name on its face: where it breaks and how large it is. Both depend on the card's
//! proportions only, so a card reads the same at every size (the hand, the collection, the big card).

use crate::layout::{NAME_PANEL, PANEL_HEIGHT, TEXT_INSET};

/// The size the layout is decided at; the result is then scaled to the real card.
const REF: (f32, f32) = (300.0, 400.0);
/// The name's size as a share of the card's height, at most (the panel is `PANEL_HEIGHT` high).
const TEXT: f32 = 0.085;
/// No smaller than this, in pixels: below it a name is not readable anyway.
const FLOOR: f32 = 8.0;

/// The name's lines and its size in pixels, for a card of `w` x `h`.
pub fn fit(name: &str, w: f32, h: f32) -> (String, f32) {
    let air = 2.0 * TEXT_INSET * REF.0;
    // `one_line` takes 10 off the width it is given: that is the room around the letters' own sidebearings.
    let panel_w = (NAME_PANEL[2] - NAME_PANEL[0]) * REF.0 - air + 10.0;
    let (lines, size) = layout(name, panel_w, PANEL_HEIGHT * REF.1 - air);
    let scale = (w / REF.0).min(h / REF.1);
    (lines, (size * scale).max(FLOOR))
}

/// The size at which `name` fits `width` on one line (a bold letter is a bit over half its size).
fn one_line(name: &str, width: f32) -> f32 {
    let letters = name.chars().count().max(1) as f32;
    (((width - 10.0) / letters) / 0.53).min(REF.1 * TEXT)
}

/// The lines and size at the reference card. "Reliquary - Hollow Plate" breaks after its dash,
/// any other name at the space nearest its middle when that lets it be larger.
fn layout(name: &str, width: f32, height: f32) -> (String, f32) {
    let one = one_line(name, width);
    let split = match name.find(" - ") {
        Some(i) => Some((i + 2, true)),
        None => {
            let middle = name.chars().count() / 2;
            name.char_indices()
                .filter(|&(_, c)| c == ' ')
                .min_by_key(|&(i, _)| name[..i].chars().count().abs_diff(middle))
                .map(|(i, _)| (i, false))
        }
    };
    let Some((i, forced)) = split else {
        return (name.to_string(), one);
    };
    let (a, b) = (&name[..i], name[i..].trim_start());
    let longer = if a.chars().count() >= b.chars().count() {
        a
    } else {
        b
    };
    let two = one_line(longer, width).min(height / 2.6);
    if forced || two > one * 1.15 {
        (format!("{a}\n{b}"), two)
    } else {
        (name.to_string(), one)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card is not meant to change when resized: the same lines at every size, the same look scaled.
    #[test]
    fn a_name_breaks_the_same_at_every_size() {
        for name in [
            "Reliquary - Hollow Plate",
            "Masque - Understudy",
            "Vigil Bell",
            "Ash",
        ] {
            let (big, s_big) = fit(name, 330.0, 440.0);
            for (w, h) in [(165.0, 220.0), (110.0, 147.0), (75.0, 100.0)] {
                let (lines, size) = fit(name, w, h);
                assert_eq!(lines, big, "{name} at {w}x{h}");
                assert!(size <= s_big, "{name} at {w}x{h}");
            }
        }
    }

    #[test]
    fn a_dash_name_is_cut_after_the_dash() {
        let (lines, _) = fit("Reliquary - Aegis of Hush", 200.0, 267.0);
        assert_eq!(lines, "Reliquary -\nAegis of Hush");
    }
}
