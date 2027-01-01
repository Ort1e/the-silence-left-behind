//! Colors and text sizes, in one place. Our own look: dark tiles in hand-drawn frames (`frames.rs`).

use super::flags;
use bevy::prelude::*;
use bevy::text::{FontFeatureTag, FontFeatures};
use presenter::BiomeLights;
use presenter::Rarity;
use presenter::Session;
use presenter::view::CardKind;

pub const BACKGROUND: Color = Color::srgb(0.075, 0.08, 0.11);
/// The light in the middle of the backdrop during a run, by what the screen is.
pub struct Lights {
    pub fight: Color,
    pub map: Color,
    pub site: Color,
    pub end: Color,
    /// A boss fight; `fight` if the biome has none.
    pub boss: Color,
}

const FOREST: Lights = Lights {
    fight: Color::srgb(0.125, 0.14, 0.215),
    map: Color::srgb(0.10, 0.165, 0.185),
    site: Color::srgb(0.19, 0.15, 0.10),
    end: Color::srgb(0.11, 0.18, 0.145),
    boss: Color::srgb(0.125, 0.14, 0.215),
};

/// The lights of a biome of `data/biomes.ron`; outside a run, or in a biome with none of its own, the forest's.
pub fn lights(biome: Option<&BiomeLights>) -> Lights {
    let Some(l) = biome else { return FOREST };
    let c = |(r, g, b): (f32, f32, f32)| Color::srgb(r, g, b);
    Lights {
        fight: c(l.fight),
        map: c(l.map),
        site: c(l.site),
        end: c(l.end),
        boss: l.boss.map_or(c(l.fight), c),
    }
}

/// The lights of the biome the run is in.
pub fn run_lights(s: &Session) -> Lights {
    let run = s.flow.run();
    let biome = run.and_then(|r| s.content.biome(r.biome));
    lights(biome.and_then(|b| b.lights.as_ref()))
}

/// The light of the screens outside a run.
pub const LIGHT_SETUP: Color = Color::srgb(0.155, 0.125, 0.22);
/// The start menu's old, dusty light: warm browns, not the cool setup blue. It is the room that is lit, edge to
/// light, and a second, weaker light on the shelf.
pub const MENU_BACK: Color = Color::srgb(0.125, 0.097, 0.074);
pub const MENU_LIGHT: Color = Color::srgb(0.245, 0.182, 0.122);
pub const MENU_SHELF_LIGHT: Color = Color::srgba(0.95, 0.66, 0.34, 0.06);
pub const MENU_MUTED: Color = Color::srgb(0.74, 0.68, 0.57);
/// The wood of the shelf: its boards, their edge, and the back behind the books.
pub const WOOD: Color = Color::srgb(0.27, 0.18, 0.115);
pub const WOOD_EDGE: Color = Color::srgb(0.44, 0.31, 0.20);
pub const WOOD_BACK: Color = Color::srgb(0.105, 0.072, 0.05);
pub const PANEL: Color = Color::srgb(0.125, 0.13, 0.175);
pub const PANEL_EDGE: Color = Color::srgb(0.40, 0.42, 0.52);
pub const CARD: Color = Color::srgb(0.16, 0.165, 0.215);
pub const CARD_DIM: Color = Color::srgb(0.10, 0.105, 0.135);
/// A page of a book: old paper in a low light, dark enough for the cards and the light text on it.
pub const PAGE: Color = Color::srgb(0.245, 0.203, 0.155);
/// A page where it turns down into the spine.
pub const PAGE_SHADE: Color = Color::srgb(0.145, 0.116, 0.088);
pub const PAGE_EDGE: Color = Color::srgb(0.43, 0.355, 0.265);
/// What is written large on a page, and over the open book.
pub const PAGE_HEAD: Color = Color::srgb(0.93, 0.79, 0.53);
/// A box sunk in a page, and the boxes that lie in it: had, or not yet.
pub const PAGE_BOX: Color = Color::srgb(0.165, 0.134, 0.102);
pub const PAGE_CARD: Color = Color::srgb(0.285, 0.233, 0.172);
pub const PAGE_CARD_DIM: Color = Color::srgb(0.13, 0.105, 0.08);
pub const ZONE: Color = Color::srgba(0.5, 0.55, 0.7, 0.08);
pub const ZONE_EDGE: Color = Color::srgba(0.5, 0.55, 0.7, 0.38);
pub const TEXT: Color = Color::srgb(0.93, 0.93, 0.95);
pub const MUTED: Color = Color::srgb(0.72, 0.73, 0.80);
/// What an event's effect costs a deck: a curse. Cost is `error`, a gain `selected`.
pub const CURSE: Color = Color::srgb(0.78, 0.61, 1.0);
pub const GLOW: Color = Color::srgb(1.0, 0.83, 0.36);
const SELECTED_STD: Color = Color::srgb(0.45, 0.95, 0.65);
const SELECTED_CB: Color = Color::srgb(1.0, 0.97, 0.78);
/// What can be chosen now, when the game waits for it (gold is what can be played).
const TARGET_STD: Color = Color::srgb(1.0, 0.47, 0.82);
const TARGET_CB: Color = Color::srgb(1.0, 0.62, 0.25);
/// The brackets of a controller's focus: white, never pink like `TARGET`, and a different shape.
pub const CURSOR: Color = Color::srgb(0.97, 0.98, 1.0);
pub const FOCUS: Color = Color::srgb(0.35, 0.82, 1.0);
const ERROR_STD: Color = Color::srgb(1.0, 0.45, 0.45);
const ERROR_CB: Color = Color::srgb(0.90, 0.32, 0.36);
pub const ENEMY: Color = Color::srgb(0.86, 0.42, 0.40);
const PLAYER_STD: Color = Color::srgb(0.42, 0.66, 0.92);
const PLAYER_CB: Color = Color::srgb(0.30, 0.52, 0.90);
const ENERGY_STD: Color = Color::srgb(0.72, 0.52, 1.0);
const ENERGY_CB: Color = Color::srgb(0.70, 0.95, 0.50);
pub const BUTTON: Color = Color::srgb(0.25, 0.26, 0.35);
/// The edge of the buttons that lead on (start, back): dull bone, not a bright color.
pub const BUTTON_EDGE: Color = Color::srgb(0.64, 0.61, 0.55);
pub const BUTTON_OFF: Color = Color::srgb(0.14, 0.145, 0.18);

/// The one scale of text sizes, in design pixels. A size is a step of it, never an anchor plus a tweak.
pub const TINY: f32 = 13.0;
pub const SMALL: f32 = 14.0;
/// A line of notes and hints.
pub const NOTE: f32 = 15.0;
/// Labels over a row of choices, a page's number.
pub const LABEL: f32 = 16.0;
pub const BODY_S: f32 = 18.0;
pub const BODY: f32 = 20.0;
pub const BODY_L: f32 = 22.0;
pub const TITLE: f32 = 24.0;
/// The buttons of the ActionBar and Pager.
pub const BAR: f32 = 26.0;
/// A subtitle.
pub const HEADING: f32 = 28.0;
pub const HEADING_L: f32 = 34.0;
/// A screen's title.
pub const SCREEN: f32 = 38.0;
pub const HERO: f32 = 48.0;
/// The game's name on the menu.
pub const LOGO: f32 = 58.0;

// The values of the UI parts (`docs/design/ui/system.md` section 1), in design pixels. The screens move
// to them one by one; until then the sizes above stay theirs.

/// Buttons and boxes.
pub const RADIUS_BOX: f32 = 8.0;
/// Panels and dialogs.
pub const RADIUS_PANEL: f32 = 10.0;
/// Chips and pills.
pub const RADIUS_PILL: f32 = 20.0;
/// A part's edge, the white ring of what is pointed, the ring of what has the focus.
pub const EDGE: f32 = 2.0;
pub const RING: f32 = 3.0;
pub const FOCUS_RING: f32 = 4.0;
/// How far what is pointed rises.
pub const LIFT: f32 = 2.0;

// Colors by role (palette 2). The surface, edge, secondary button, gold, red and cyan are the ones above.

/// The main action's fill (`#ffd45c`), with dark text.
pub const MAIN_FILL: Color = GLOW;
/// The back button's edge (`#a9a9b8`): apart from the chosen cyan for every kind of color sight.
pub const BACK_EDGE: Color = Color::srgb(0.663, 0.663, 0.722);
/// The edge of what is chosen (`#59d1ff`), with a check mark.
pub const CHOSEN: Color = FOCUS;
/// The ring of what is pointed: white, with a lift.
pub const POINTED: Color = Color::WHITE;
/// Text on a gold or red fill.
pub const DARK_TEXT: Color = BACKGROUND;
/// Over the screen under a dialog.
pub const DIM: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// Alegreya Sans (SIL OFL, see `assets/fonts/OFL.txt`), embedded so a build needs no font file.
pub(crate) const FONT: &[u8] = include_bytes!("../../assets/fonts/AlegreyaSans-Regular.ttf");
/// Its bold face, for what a card shows first: its name and its numbers.
const BOLD_FONT: &[u8] = include_bytes!("../../assets/fonts/AlegreyaSans-Bold.ttf");
const BOLD: Handle<Font> = bevy::asset::uuid_handle!("6f1d2c3a-8b4e-4f7a-9c21-5e0b7d3a9f14");

/// Our font becomes the default one, its bold face sits at `BOLD`. Does nothing without text (tests).
pub fn use_font(app: &mut App) {
    let Some(mut fonts) = app.world_mut().get_resource_mut::<Assets<Font>>() else {
        return;
    };
    for (id, bytes) in [(AssetId::default(), FONT), (BOLD.id(), BOLD_FONT)] {
        if let Err(e) = fonts.insert(id, Font::from_bytes(bytes.to_vec())) {
            eprintln!("Font: {e}");
        }
    }
}

/// The color of a card family (`CardView::kind`): its icon, and its edge where it is not lit.
/// One table for both: the baked card pictures tint their icon with it (`cardgen::kind_tint`).
pub fn kind_color(kind: CardKind) -> Color {
    let [r, g, b] = cardgen::kind_tint(kind);
    Color::srgb_u8(r, g, b)
}

/// The name and the pips of a card of this rarity; the enemy's cards have none.
pub fn rarity_color(r: Option<Rarity>) -> Color {
    match r {
        None | Some(Rarity::Common) => TEXT,
        Some(Rarity::Uncommon) => Color::srgb(0.52, 0.88, 0.76),
        Some(Rarity::Rare) => Color::srgb(1.0, 0.80, 0.32),
        Some(Rarity::Unique) => Color::srgb(1.0, 0.56, 0.28),
    }
}

/// The rarity color for text on a white panel: the same hues, dark enough to be read there.
pub fn ink_rarity_color(r: Option<Rarity>) -> Color {
    match r {
        None | Some(Rarity::Common) => Color::srgb(0.1, 0.1, 0.12),
        Some(Rarity::Uncommon) => Color::srgb(0.04, 0.38, 0.28),
        Some(Rarity::Rare) => Color::srgb(0.52, 0.34, 0.0),
        Some(Rarity::Unique) => Color::srgb(0.66, 0.24, 0.04),
    }
}

/// A line of a centered column: centered too when it wraps.
pub fn centered(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (text(s, size, color), TextLayout::justify(Justify::Center))
}

/// Sets the factor of the text size option; true when it changed (the screens must be drawn again).
pub fn set_text_scale(factor: f32) -> bool {
    flags::swap_text_bits(factor.to_bits()) != factor.to_bits()
}

pub fn text_factor() -> f32 {
    text_scale()
}

fn text_scale() -> f32 {
    f32::from_bits(flags::text_bits())
}

pub fn text(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Text::new(s), font(size), TextColor(color), Pickable::IGNORE)
}

/// `text` in the bold face.
pub fn bold(s: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    let font = TextFont {
        font: BOLD.into(),
        ..font(size)
    };
    (Text::new(s), font, TextColor(color), Pickable::IGNORE)
}

pub(crate) fn font(size: f32) -> TextFont {
    TextFont {
        // The figures of a table: same height, whatever the font's default.
        font_features: FontFeatures::builder()
            .enable(FontFeatureTag::LINING_FIGURES)
            .build(),
        ..TextFont::from_font_size(size * text_scale())
    }
}

/// The text size option, followed: the screens are drawn again when it changes.
pub fn follow_text_size(mut fight: ResMut<crate::Playing>) {
    if set_text_scale(fight.session.settings().text_size.factor()) {
        fight.touched();
    }
}

/// The colors below read the colorblind palette option (`flags`).
fn pick(standard: Color, colorblind: Color) -> Color {
    if flags::colorblind() {
        colorblind
    } else {
        standard
    }
}

/// Good, chosen titles, a win.
pub fn selected() -> Color {
    pick(SELECTED_STD, SELECTED_CB)
}
/// Bad, a loss, damage, a fault.
pub fn error() -> Color {
    pick(ERROR_STD, ERROR_CB)
}
/// What can be chosen as a target.
pub fn target() -> Color {
    pick(TARGET_STD, TARGET_CB)
}
/// Energy.
pub fn energy() -> Color {
    pick(ENERGY_STD, ENERGY_CB)
}
/// You.
pub fn player() -> Color {
    pick(PLAYER_STD, PLAYER_CB)
}
/// The danger fill, with dark text.
pub fn danger_fill() -> Color {
    error()
}

/// The palette option, followed: the screens are drawn again when it changes.
pub fn follow_palette(mut fight: ResMut<crate::Playing>) {
    let on = fight.session.settings().colorblind;
    if flags::swap_colorblind(on) != on {
        fight.touched();
    }
}

#[cfg(test)]
mod scale_tests {
    use super::*;

    #[test]
    fn the_text_scale_only_goes_up() {
        let steps = [
            TINY, SMALL, NOTE, LABEL, BODY_S, BODY, BODY_L, TITLE, BAR, HEADING, HEADING_L, SCREEN,
            HERO, LOGO,
        ];
        assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    }
}
