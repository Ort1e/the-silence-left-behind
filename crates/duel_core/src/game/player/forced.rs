//! A drawn card that must be normal summoned (`Trigger::WhenDrawn` with `Action::MustNormalSummon`).

use crate::card::{CardId, Trigger};
use crate::game::{Game, Phase, PlayerAction, Resolution, Who, combinations};

impl Game {
    /// A card entered your hand by a draw: its `WhenDrawn` effects happen at once.
    pub(in crate::game) fn drawn(&mut self, c: CardId) {
        if self.has_trigger(c, Trigger::WhenDrawn) {
            self.resolve_trigger(
                Trigger::WhenDrawn,
                Resolution::new(Who::Player, Some(c), None, None),
            );
            // A card drawn with no room to summon it owes nothing.
            self.settle_obligations();
        }
    }

    /// Drops the obligations that can't be met: the card left the hand, or no monster zone is free.
    pub(in crate::game) fn settle_obligations(&mut self) {
        let no_room = self.board.player.free_monster_zone().is_none();
        let mut hand = self.board.player.hand.clone();
        let mut kept = Vec::new();
        for &c in &self.board.player.must_summon {
            if let Some(i) = hand.iter().position(|&h| h == c) {
                hand.remove(i);
                if !no_room {
                    kept.push(c);
                }
            }
        }
        self.board.player.must_summon = kept;
    }

    /// The normal summons of the hand card `hand`, with each set of tributes and position.
    pub(in crate::game) fn normal_summons(&self, hand: usize) -> Vec<PlayerAction> {
        let p = &self.board.player;
        let d = self.card(p.hand[hand]);
        let need = self.rules.tributes_for(d.level);
        let tribute_sets = if need == 0 {
            if p.free_monster_zone().is_some() {
                vec![vec![]]
            } else {
                vec![]
            }
        } else {
            let occupied: Vec<usize> = (0..self.rules.zones)
                .filter(|&z| p.monsters[z].is_some())
                .collect();
            combinations(&occupied, need)
        };
        // Attack first, then defense; a card summoned in defense by its own text only in defense.
        let positions: &[bool] = if d.defense_position {
            &[true]
        } else {
            &[false, true]
        };
        let mut out = Vec::new();
        for tributes in tribute_sets {
            for &defense in positions {
                out.push(PlayerAction::NormalSummon {
                    hand,
                    tributes: tributes.clone(),
                    defense,
                });
            }
        }
        out
    }

    /// The card you must normal summon now (a drawn card with `MustNormalSummon`), for the question bar.
    pub fn must_summon(&self) -> Option<CardId> {
        match self.forced_summons().first() {
            Some(PlayerAction::NormalSummon { hand, .. }) => {
                self.board.player.hand.get(*hand).copied()
            }
            _ => None,
        }
    }

    /// While a drawn card must be summoned and it can be (the normal summon is unused, the main phase is open): its
    /// summons, and nothing else.
    pub(in crate::game) fn forced_summons(&self) -> Vec<PlayerAction> {
        let p = &self.board.player;
        if p.normal_summoned || p.must_summon.is_empty() || self.phase != Phase::Main {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut seen: Vec<CardId> = Vec::new();
        for (i, &c) in p.hand.iter().enumerate() {
            if p.must_summon.contains(&c) && !seen.contains(&c) {
                seen.push(c);
                out.extend(self.normal_summons(i));
            }
        }
        out
    }
}
