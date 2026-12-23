//! Playing cards: summons from the hand and the Vestiges, spells and traps.

use crate::card::Kind;
use crate::game::{Deed, LogEntry};
use crate::game::{Exit, Game, How, Pile, Spot, Target, Who};

impl Game {
    /// `NormalSummon`: the hand card, after its `tributes` go to the graveyard.
    pub(super) fn normal_summon(&mut self, hand: usize, tributes: Vec<usize>, defense: bool) {
        let c = self.play_from_hand(Who::Player, hand);
        self.board.player.normal_summoned = true;
        if let Some(i) = self.board.player.must_summon.iter().position(|&x| x == c) {
            self.board.player.must_summon.remove(i);
        }
        for &z in &tributes {
            let exit = Exit::To(Pile::Graveyard);
            if let Some(m) = self.leave_field(Who::Player, z, exit) {
                self.note(LogEntry::Card {
                    who: Who::Player,
                    deed: Deed::Tribute,
                    card: m.card,
                });
            }
        }
        let how = if defense {
            How::NormalDefense
        } else {
            How::Normal
        };
        self.summon(Who::Player, c, how, Spot::Played);
    }

    /// `ActivateSpell`: a spell resolves; an equip, continuous or field spell is placed.
    pub(super) fn activate_spell(&mut self, hand: usize, target: Option<Target>) {
        let c = self.play_from_hand(Who::Player, hand);
        if self.card(c).kind == Kind::Spell {
            return self.activate_normal_spell(Who::Player, c, Spot::Played, target);
        }
        self.emit_activated(Who::Player, c, Spot::Played);
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::Activate,
            card: c,
        });
        if self.enemy_negates_spell_trap(c, None) {
            self.land(Who::Player, c, Spot::Played, Pile::Graveyard);
        } else if self.card(c).kind == Kind::FieldSpell {
            self.place_field_spell(Who::Player, c, Spot::Played);
        } else {
            let z = self.board.player.free_spell_trap_zone().unwrap();
            self.place_spell_trap(Who::Player, z, c, Spot::Played);
            if let Some(Target::OwnMonster(m)) = target {
                self.equip(Who::Player, z, m);
            }
        }
    }

    /// `SetTrap`: the hand trap is set face down.
    pub(super) fn set_trap(&mut self, hand: usize) {
        let z = self.board.player.free_spell_trap_zone().unwrap();
        let (c, from) = self.take(Who::Player, Pile::Hand, hand);
        self.set_spell_trap(Who::Player, z, c, from);
        self.note(LogEntry::SetsCard { who: Who::Player });
    }

    /// `CortegeSummon`: the materials go to the graveyard, the Cortege is special summoned.
    pub(super) fn cortege_summon(&mut self, extra: usize, materials: Vec<usize>) {
        for &z in &materials {
            self.leave_field(Who::Player, z, Exit::To(Pile::Graveyard));
        }
        let (c, from) = self.take(Who::Player, Pile::Extra, extra);
        self.summon(Who::Player, c, How::Special, from);
        self.on_cortege_summon();
    }

    /// `EffigySummon`: the materials leave the field and are attached to the summoned Effigy.
    pub(super) fn effigy_summon(&mut self, extra: usize, materials: Vec<usize>) {
        let mut mats = Vec::new();
        for &z in &materials {
            if let Some(m) = self.leave_field(Who::Player, z, Exit::AsMaterial) {
                mats.push(m.card);
            }
        }
        let (c, from) = self.take(Who::Player, Pile::Extra, extra);
        let zone = self.summon(Who::Player, c, How::Special, from);
        for m in mats {
            if !zone.is_some_and(|z| self.attach(Who::Player, z, m, Spot::Played)) {
                self.land(Who::Player, m, Spot::Played, Pile::Graveyard);
            }
        }
    }
}
