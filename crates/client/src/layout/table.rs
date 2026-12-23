//! The numbers of each layout.

use bevy::math::{Rect, Vec2};

/// Where the fight screen's parts are, in design pixels.
#[derive(Debug, Clone, Copy)]
pub struct Table {
    pub screen: Vec2,
    pub field_card: Vec2,
    /// A spell/trap zone's card and a shelf card: smaller than a monster, mostly face-down.
    pub back_card: Vec2,
    pub hand_card: Vec2,
    /// A pile on the side: a box with its icon and count.
    pub pile_chip: Vec2,
    /// A card going into or out of a pile, at its middle.
    pub pile_card: Vec2,
    /// A card of an open pile.
    pub drawer_card: Vec2,
    pub picker_card: Vec2,
    /// The middle of the zones, across.
    pub(super) board_x: f32,
    pub(super) zone_step: f32,
    /// How much further than a zone the field zone is from the monsters.
    pub(super) field_apart: f32,
    pub(super) row_gap: f32,
    pub(super) rows_top: f32,
    /// Space between the two sides, for the question bar.
    pub(super) middle: f32,
    pub(super) row_width: f32,
    /// The question bar: its left and its width.
    pub(super) prompt: Vec2,
    /// How much further left the bar goes when the enemy's move can be answered.
    pub(super) answer_room: f32,
    pub preview: Rect,
    pub player_bar: Rect,
    /// Right of the enemy's piles: the phases of the turn.
    pub phases: Rect,
    pub side_buttons: Rect,
    pub drawer: Rect,
    /// The first card of an open pile, from the drawer's corner, and between two columns.
    pub(super) drawer_inside: Vec2,
    pub(super) drawer_gap: f32,
    /// Beside the hand.
    pub shelf: Rect,
    pub(super) shelf_top: f32,
    pub hand: Rect,
    /// Most between two hand cards.
    pub(super) hand_step: f32,
    /// The fan: how low the middle card is, and how much lower the sides.
    pub(super) fan: Vec2,
    pub(super) fan_angle: f32,
    /// The first pile's left, and from one to the next (across, down) in a side's grid.
    pub(super) piles: f32,
    pub(super) pile_step: Vec2,
    /// How many piles side by side before the next line.
    pub(super) pile_columns: usize,
    /// Left of the played cards, and from one down to the next.
    pub(super) played: Vec2,
    /// The middle of the player's life bar, from its bar.
    pub(super) player_life: Vec2,
    pub(super) picker_row: usize,
    pub(super) picker_gap: f32,
    /// Below the middle of the screen.
    pub(super) picker_down: f32,
    /// Half of the room the picker's question needs.
    pub(super) question_half: f32,
    /// The picker's panel: beside its cards, and above them.
    pub(super) picker_margin: Vec2,
}

const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect {
        min: Vec2::new(x, y),
        max: Vec2::new(x + w, y + h),
    }
}

pub(super) const WIDE: Table = Table {
    screen: Vec2::new(1920.0, 1080.0),
    // Every card is 3:4, as the artwork; the hand stands below the screen's edge (it rises when pointed).
    field_card: Vec2::new(210.0, 280.0),
    back_card: Vec2::new(96.0, 128.0),
    hand_card: Vec2::new(186.0, 248.0),
    pile_chip: Vec2::new(153.0, 61.0),
    pile_card: Vec2::new(45.0, 60.0),
    drawer_card: Vec2::new(171.0, 228.0),
    picker_card: Vec2::new(171.0, 228.0),
    // A monster in defense, turned, is 280 wide: the zones are far enough apart for it at full size.
    board_x: 1140.0,
    zone_step: 292.0,
    field_apart: 0.0,
    row_gap: 6.0,
    rows_top: 68.0,
    middle: 52.0,
    row_width: 800.0,
    prompt: Vec2::new(456.0, 1110.0),
    answer_room: 0.0,
    preview: rect(24.0, 84.0, 420.0, 560.0),
    player_bar: rect(24.0, 760.0, 420.0, 300.0),
    // Ends before the first monster zone (x 800); two lines when the life line and the buttons don't fit one.
    phases: rect(1584.0, 146.0, 312.0, 146.0),
    side_buttons: rect(1584.0, 304.0, 312.0, 220.0),
    // An open pile covers the board; the piles and buttons on the right, which close it, stay free.
    drawer: rect(456.0, 76.0, 1116.0, 868.0),
    drawer_inside: Vec2::new(16.0, 48.0),
    drawer_gap: 10.0,
    shelf: rect(1584.0, 952.0, 312.0, 128.0),
    shelf_top: 0.0,
    hand: rect(460.0, 952.0, 1112.0, 128.0),
    hand_step: 168.0,
    fan: Vec2::new(0.0, 12.0),
    fan_angle: 0.12,
    piles: 1584.0,
    pile_step: Vec2::new(159.0, 67.0),
    pile_columns: 2,
    played: Vec2::new(1635.0, 24.0),
    player_life: Vec2::new(165.0, 60.0),
    picker_row: 7,
    picker_gap: 16.0,
    picker_down: 0.0,
    question_half: 320.0,
    picker_margin: Vec2::new(30.0, 80.0),
};

/// A phone in landscape: about 0.72 window pixels a design pixel at 844x390, twice the wide one. Cards
/// are wider than tall and don't turn (a monster in defense says so), the preview floats over the board.
pub(super) const COMPACT: Table = Table {
    screen: Vec2::new(1170.0, 540.0),
    field_card: Vec2::new(112.0, 80.0),
    back_card: Vec2::new(112.0, 80.0),
    hand_card: Vec2::new(112.0, 100.0),
    pile_chip: Vec2::new(64.0, 80.0),
    pile_card: Vec2::new(64.0, 80.0),
    drawer_card: Vec2::new(112.0, 80.0),
    picker_card: Vec2::new(150.0, 120.0),
    board_x: 585.0,
    zone_step: 120.0,
    field_apart: 8.0,
    row_gap: 4.0,
    rows_top: 42.0,
    middle: 64.0,
    row_width: 360.0,
    prompt: Vec2::new(270.0, 616.0),
    answer_room: 110.0,
    preview: rect(6.0, 42.0, 369.0, 492.0),
    player_bar: rect(6.0, 286.0, 256.0, 250.0),
    // Left of the enemy's zones (they start at x 281), over where the preview floats.
    phases: rect(1030.0, 58.0, 134.0, 68.0),
    side_buttons: rect(890.0, 128.0, 274.0, 224.0),
    // On the left: the piles and Cancel, which close it, stay free.
    drawer: rect(6.0, 128.0, 474.0, 308.0),
    drawer_inside: Vec2::new(7.0, 34.0),
    drawer_gap: 4.0,
    shelf: rect(892.0, 436.0, 272.0, 102.0),
    shelf_top: 14.0,
    hand: rect(268.0, 438.0, 618.0, 102.0),
    hand_step: 116.0,
    fan: Vec2::new(0.0, 8.0),
    fan_angle: 0.08,
    piles: 890.0,
    pile_step: Vec2::new(68.0, 0.0),
    pile_columns: 4,
    played: Vec2::new(770.0, 10.0),
    player_life: Vec2::new(125.0, 46.0),
    picker_row: 6,
    picker_gap: 10.0,
    picker_down: 20.0,
    question_half: 280.0,
    picker_margin: Vec2::new(20.0, 62.0),
};
