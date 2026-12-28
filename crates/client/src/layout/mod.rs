//! Where everything is, on a design screen that `UiScale` fits to the window: 1920x1080, or a smaller
//! one for a phone in landscape (`Layout::Compact`), where everything is bigger and there is less at once.
//! Pure numbers, nothing of `look/`: those of each layout of a fight are in `table.rs`, those of the other
//! parts and screens in a file per owner.

pub mod action_bar;
pub mod button;
pub mod cards;
pub mod collection;
pub mod confirm_dialog;
pub mod credits;
pub mod detail_box;
pub mod event;
pub mod frame;
pub mod guide;
pub mod help;
pub mod hint;
pub mod journal;
pub mod map;
pub mod menu;
pub mod message;
pub mod new_run;
pub mod notes;
pub mod options;
pub mod pager;
pub mod panel;
pub mod part;
pub mod records;
pub mod relics;
pub mod report;
pub mod route;
pub mod run_bar;
pub mod run_menu;
pub mod setup;
pub mod sizes;
mod staged;
mod table;
#[cfg(test)]
mod tests;
pub mod watch;

pub use staged::{Card, Effect, Stage};
pub use table::Table;

use crate::target::{Pile, Row};
use bevy::math::{Rect, Vec2, Vec2Swizzles};
use presenter::Who;
use presenter::Zone;

/// A window lower than this, wider than tall, is a phone in landscape (CSS pixels).
const PHONE_HEIGHT: f32 = 520.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    #[default]
    Wide,
    Compact,
}

impl Layout {
    /// The layout of a window of this size.
    pub fn for_window(width: f32, height: f32) -> Layout {
        if height < PHONE_HEIGHT && width > height {
            Layout::Compact
        } else {
            Layout::Wide
        }
    }

    pub fn compact(self) -> bool {
        self == Layout::Compact
    }

    /// `wide` or `compact`, as the layout is.
    pub fn pick<T>(self, wide: T, compact: T) -> T {
        match self {
            Layout::Wide => wide,
            Layout::Compact => compact,
        }
    }

    pub fn table(self) -> &'static Table {
        self.pick(&table::WIDE, &table::COMPACT)
    }

    /// The design screen.
    pub fn screen(self) -> Vec2 {
        self.table().screen
    }

    /// Window pixels for a design pixel, in a window of this size.
    pub fn scale(self, width: f32, height: f32) -> f32 {
        (width / self.screen().x).min(height / self.screen().y)
    }

    fn row_top(self, who: Who, row: Row) -> f32 {
        let t = self.table();
        let enemy_monsters = t.rows_top + t.back_card.y + t.row_gap;
        let player_monsters = enemy_monsters + t.field_card.y + t.middle;
        match (who, row) {
            (Who::Enemy, Row::SpellTraps) => t.rows_top,
            (Who::Enemy, Row::Monsters | Row::Field) => enemy_monsters,
            (Who::Player, Row::Monsters | Row::Field) => player_monsters,
            (Who::Player, Row::SpellTraps) => player_monsters + t.field_card.y + t.row_gap,
        }
    }

    /// The card of a row: a monster's, or the smaller one of the spells and traps.
    fn row_card(self, row: Row) -> Vec2 {
        let t = self.table();
        if row == Row::SpellTraps {
            t.back_card
        } else {
            t.field_card
        }
    }

    /// `zones`: how many zones its row has; the field zone is placed against the monsters.
    pub fn zone(self, who: Who, z: Zone, zones: usize) -> Rect {
        let t = self.table();
        let (row, step) = match z {
            Zone::Monster(i) => (Row::Monsters, i as f32),
            Zone::SpellTrap(i) => (Row::SpellTraps, i as f32),
            // On the monster line, a little apart.
            Zone::Field => (Row::Field, -1.0 - t.field_apart / t.zone_step),
        };
        let x = t.board_x + (step - (zones as f32 - 1.0) / 2.0) * t.zone_step;
        let size = self.row_card(row);
        at(Vec2::new(x - size.x / 2.0, self.row_top(who, row)), size)
    }

    /// A card turned sideways (defense) in a zone: smaller when its height would not fit across the zone.
    pub fn sideways(self, card: Rect) -> Rect {
        let t = self.table();
        let room = t.zone_step - 2.0 * t.row_gap;
        let k = (room / card.height()).min(1.0);
        Rect::from_center_size(card.center(), card.size() * k)
    }

    /// A whole row: where cards can be dropped.
    pub fn row(self, who: Who, r: Row) -> Rect {
        if r == Row::Field {
            return self.zone(who, Zone::Field, 3);
        }
        let t = self.table();
        let left = t.board_x - t.row_width / 2.0;
        let min = Vec2::new(left, self.row_top(who, r));
        at(min, Vec2::new(t.row_width, self.row_card(r).y))
    }

    /// The question bar, in the gap between the sides.
    pub fn prompt_bar(self) -> Rect {
        let t = self.table();
        let top = self.row_top(Who::Enemy, Row::Monsters) + t.field_card.y;
        at(
            Vec2::new(t.prompt.x, top + 4.0),
            Vec2::new(t.prompt.y, t.middle - 8.0),
        )
    }

    /// The words of the question (and of a "Show me"), large, where the card preview shows when one is pointed:
    /// the left of the wide screen is empty the rest of the time. None on a phone, which has no room: its words stay
    /// in the question bar.
    pub fn note_bar(self) -> Option<Rect> {
        let p = self.table().preview;
        (!self.compact()).then(|| at(p.min, Vec2::new(p.width(), p.height() * 0.75)))
    }

    /// How far a monster can lean out of its row without covering the question bar.
    pub fn lean_room(self) -> f32 {
        let monsters = self.row(Who::Enemy, Row::Monsters);
        (self.prompt_bar().min.y - monsters.max.y - 1.0).max(0.0)
    }

    /// The bar when the enemy's move can be answered: its buttons need room.
    pub fn answer_bar(self) -> Rect {
        let r = self.prompt_bar();
        Rect::new(
            r.min.x - self.table().answer_room,
            r.min.y,
            r.max.x,
            r.max.y,
        )
    }

    /// A pile's box: each side's piles in a grid on its spell/trap row.
    pub fn pile(self, p: Pile) -> Rect {
        let t = self.table();
        let who = match p {
            Pile::EnemyGraveyard | Pile::EnemyBanished => Who::Enemy,
            _ => Who::Player,
        };
        let i = match p {
            Pile::EnemyGraveyard | Pile::Graveyard => 0,
            Pile::EnemyBanished | Pile::Banished => 1,
            Pile::Extra => 2,
            Pile::Deck => 3,
        };
        let cell = Vec2::new((i % t.pile_columns) as f32, (i / t.pile_columns) as f32);
        let top = Vec2::new(t.piles, self.row_top(who, Row::SpellTraps));
        at(top + cell * t.pile_step, t.pile_chip)
    }

    /// Where a card going into or out of a pile is drawn: a small card in the middle of its box.
    pub fn pile_spot(self, p: Pile) -> Rect {
        Rect::from_center_size(self.pile(p).center(), self.table().pile_card)
    }

    /// Card `i` of those being played: beside the monsters of its side, across from the field zone.
    pub fn played(self, who: Who, i: usize) -> Rect {
        let t = self.table();
        let top = self.row_top(who, Row::Monsters);
        at(
            Vec2::new(t.played.x, top + t.played.y * i as f32),
            t.field_card,
        )
    }

    /// Where cards from nowhere come from: past the edge of their side.
    pub fn outside(self, who: Who) -> Rect {
        let t = self.table();
        let y = match who {
            Who::Enemy => -t.field_card.y,
            Who::Player => t.screen.y,
        };
        let x = t.board_x - t.field_card.x / 2.0;
        at(Vec2::new(x, y), t.field_card)
    }

    /// The middle of a life bar: what a direct attack hits.
    pub fn life(self, who: Who) -> Vec2 {
        let t = self.table();
        match who {
            Who::Enemy => {
                // The life bar in the enemy's slot of the RunBar, at the bottom of it.
                let slot = run_bar::info(self, run_bar::Info::Enemy);
                Vec2::new(slot.center().x, slot.max.y - self.pick(15.0, 13.0))
            }
            Who::Player => t.player_bar.min + t.player_life,
        }
    }

    /// Hand card `i` of `n` and its angle: a fan that tightens as the hand grows.
    pub fn hand(self, i: usize, n: usize) -> (Rect, f32) {
        let t = self.table();
        let k = i as f32 - (n as f32 - 1.0) / 2.0;
        let room = t.hand.width() - t.hand_card.x;
        let step = (room / (n as f32 - 1.0).max(1.0)).min(t.hand_step);
        let spread = k / (n as f32).max(1.0);
        let x = t.hand.center().x + k * step - t.hand_card.x / 2.0;
        let y = t.hand.min.y + t.fan.x + t.fan.y * spread * spread;
        (at(Vec2::new(x, y), t.hand_card), spread * t.fan_angle)
    }

    /// Shelf card `i` of `n`.
    pub fn shelf(self, i: usize, n: usize) -> Rect {
        let t = self.table();
        let size = t.back_card;
        let room = t.shelf.width() - size.x;
        let step = (room / (n as f32 - 1.0).max(1.0)).min(size.x + 10.0);
        at(t.shelf.min + Vec2::new(i as f32 * step, t.shelf_top), size)
    }

    /// How many cards side by side in an open pile.
    pub fn drawer_per_row(self) -> usize {
        let t = self.table();
        let room = t.drawer.width() - 2.0 * t.drawer_inside.x + t.drawer_gap;
        ((room / (t.drawer_card.x + t.drawer_gap)) as usize).max(1)
    }

    /// Drawer card `i` of `n`: rows overlap when the pile is big, names stay visible.
    pub fn drawer(self, i: usize, n: usize) -> Rect {
        let t = self.table();
        let per_row = self.drawer_per_row();
        let size = t.drawer_card;
        let rows = n.div_ceil(per_row).max(1);
        let top = t.drawer.min + t.drawer_inside;
        let room = t.drawer.max.y - top.y - size.y - 6.0;
        let step = (room / (rows as f32 - 1.0).max(1.0)).min(size.y + 4.0);
        let across = size.x + t.drawer_gap;
        let p = Vec2::new((i % per_row) as f32 * across, (i / per_row) as f32 * step);
        at(top + p, size)
    }

    /// Picker card `i` of `n`, in rows around the middle of the screen.
    pub fn picker(self, i: usize, n: usize) -> Rect {
        let t = self.table();
        let per_row = t.picker_row;
        let in_row = (n - i / per_row * per_row).min(per_row) as f32;
        let k = (i % per_row) as f32 - (in_row - 1.0) / 2.0;
        let rows = n.div_ceil(per_row) as f32;
        let step = t.picker_card + Vec2::splat(t.picker_gap);
        let x = t.screen.x / 2.0 + k * step.x - t.picker_card.x / 2.0;
        let y = t.screen.y / 2.0 + ((i / per_row) as f32 - rows / 2.0) * step.y;
        at(Vec2::new(x, y + t.picker_down), t.picker_card)
    }

    pub fn picker_panel(self, n: usize) -> Rect {
        let t = self.table();
        let (a, b) = (self.picker(0, n), self.picker(n.saturating_sub(1), n));
        let left = (0..n.min(t.picker_row)).map(|i| self.picker(i, n).min.x);
        let x = left.fold(a.min.x, f32::min);
        // Room for the question.
        let x = x.min(t.screen.x / 2.0 - t.question_half);
        let w = 2.0 * (t.screen.x / 2.0 - x);
        let (side, above) = (t.picker_margin.x, t.picker_margin.y);
        Rect::from_corners(
            Vec2::new(x - side, a.min.y - above),
            Vec2::new(x + w + side, b.max.y + side),
        )
    }

    /// Where the card preview is. In the compact layout it floats over the board, on the side away
    /// from the finger (`on_left`: the pointer is on the left half of the screen).
    pub fn preview(self, on_left: bool) -> Rect {
        let t = self.table();
        if self.compact() && on_left {
            let left = t.screen.x - t.preview.width() - t.preview.min.x;
            return at(Vec2::new(left, t.preview.min.y), t.preview.size());
        }
        t.preview
    }
}

/// The room a card takes when turned by `angle` (a quarter turn, or none).
pub fn turned(card: Rect, angle: f32) -> Rect {
    let s = card.size();
    let size = if angle.abs() > 1.0 { s.yx() } else { s };
    Rect::from_center_size(card.center(), size)
}

/// The mark on a card that can answer: across its top edge, over no text.
pub fn answer_tag(card: Rect) -> Rect {
    let at = Vec2::new(card.center().x, card.min.y - 8.0);
    Rect::from_center_size(at, Vec2::new(80.0, 22.0))
}

fn at(p: Vec2, size: Vec2) -> Rect {
    Rect::from_corners(p, p + size)
}
