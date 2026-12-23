//! Where the parts of a card are, as fractions of the card (left, top, right, bottom). Measured on
//! `frame_art.png`, which is shown whole; the face is laid out over it.

pub const NAME_PANEL: [f32; 4] = [0.15, 0.025, 0.85, 0.17];
pub const LEFT_PANEL: [f32; 4] = [0.06, 0.855, 0.45, 0.985];
pub const RIGHT_PANEL: [f32; 4] = [0.57, 0.855, 0.94, 0.985];
/// Where the picture of a card shows through the artwork.
pub const ART_WINDOW: [f32; 4] = [0.03, 0.17, 0.97, 0.85];
/// The height of the name and stat panels, as a share of the card's (the stat panels are a little smaller).
pub const PANEL_HEIGHT: f32 = NAME_PANEL[3] - NAME_PANEL[1];
/// Air kept between text and the edge of its panel, as a share of the card's width.
pub const TEXT_INSET: f32 = 0.015;
/// The strip of the artwork between its two stat plates, which a picture continues into.
pub const GAP: [f32; 4] = [0.455, 0.85, 0.575, 1.0];

#[cfg(test)]
#[expect(
    clippy::assertions_on_constants,
    reason = "layout constants are compile-time known; tests document the invariant"
)]
mod tests {
    use super::*;

    fn assert_valid_rect(name: &str, r: [f32; 4]) {
        let [l, t, rr, b] = r;
        assert!((0.0..=1.0).contains(&l), "{name}: left {l} out of [0,1]");
        assert!((0.0..=1.0).contains(&t), "{name}: top {t} out of [0,1]");
        assert!((0.0..=1.0).contains(&rr), "{name}: right {rr} out of [0,1]");
        assert!((0.0..=1.0).contains(&b), "{name}: bottom {b} out of [0,1]");
        assert!(l < rr, "{name}: left {l} >= right {rr}");
        assert!(t < b, "{name}: top {t} >= bottom {b}");
    }

    #[test]
    fn name_panel_is_valid() {
        assert_valid_rect("NAME_PANEL", NAME_PANEL);
    }

    #[test]
    fn left_panel_is_valid() {
        assert_valid_rect("LEFT_PANEL", LEFT_PANEL);
    }

    #[test]
    fn right_panel_is_valid() {
        assert_valid_rect("RIGHT_PANEL", RIGHT_PANEL);
    }

    #[test]
    fn art_window_is_valid() {
        assert_valid_rect("ART_WINDOW", ART_WINDOW);
    }

    #[test]
    fn gap_is_valid() {
        assert_valid_rect("GAP", GAP);
    }

    #[test]
    fn panel_height_is_positive_and_less_than_one() {
        assert!(PANEL_HEIGHT > 0.0, "PANEL_HEIGHT = {PANEL_HEIGHT}");
        assert!(PANEL_HEIGHT < 1.0, "PANEL_HEIGHT = {PANEL_HEIGHT}");
    }

    #[test]
    fn panel_height_matches_name_panel() {
        let expected = NAME_PANEL[3] - NAME_PANEL[1];
        assert_eq!(PANEL_HEIGHT, expected);
    }

    #[test]
    fn text_inset_is_small_positive() {
        assert!(TEXT_INSET > 0.0, "TEXT_INSET = {TEXT_INSET}");
        assert!(TEXT_INSET < 0.1, "TEXT_INSET = {TEXT_INSET}");
    }

    #[test]
    fn panels_do_not_overlap_art_window_vertically() {
        // Name panel is at the top, stat panels at the bottom, art window in between.
        assert!(
            NAME_PANEL[3] <= ART_WINDOW[1],
            "name panel bottom should be above art window top"
        );
        assert!(
            ART_WINDOW[3] <= LEFT_PANEL[1],
            "art window bottom should be above stat panels top"
        );
        assert!(
            ART_WINDOW[3] <= RIGHT_PANEL[1],
            "art window bottom should be above stat panels top"
        );
    }

    #[test]
    fn left_and_right_panels_do_not_overlap_horizontally() {
        assert!(
            LEFT_PANEL[2] < RIGHT_PANEL[0],
            "left panel right should be left of right panel left"
        );
    }
}
