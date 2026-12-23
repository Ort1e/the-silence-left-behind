//! Cards and their names, the sides.

use crate::Lang;
use crate::card::{CardDef, CardId};
use crate::content::PowerDef;
use crate::game::{FieldMonster, Game, Side, Who};

impl Game {
    pub fn card(&self, c: CardId) -> &CardDef {
        self.reg.get(c)
    }

    pub fn name(&self, c: CardId) -> String {
        if self.quiet {
            return String::new(); // a lookahead copy writes no text
        }
        self.reg.name(c).to_owned()
    }

    pub(crate) fn power_name(&self, p: &PowerDef) -> String {
        self.reg.languages.power_name(Lang::En, &p.id).to_owned()
    }

    pub fn side(&self, w: Who) -> &Side {
        match w {
            Who::Player => &self.board.player,
            Who::Enemy => &self.board.enemy,
        }
    }

    pub(in crate::game) fn side_mut(&mut self, w: Who) -> &mut Side {
        match w {
            Who::Player => &mut self.board.player,
            Who::Enemy => &mut self.board.enemy,
        }
    }

    /// Changes `w`'s monster in `zone`; nothing without a zone or a monster there.
    pub(in crate::game) fn with_monster_mut(
        &mut self,
        w: Who,
        zone: Option<usize>,
        f: impl FnOnce(&mut FieldMonster),
    ) {
        if let Some(m) = zone.and_then(|z| self.side_mut(w).monsters[z].as_mut()) {
            f(m);
        }
    }
}
