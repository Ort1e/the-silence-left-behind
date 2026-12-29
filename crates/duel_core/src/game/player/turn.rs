//! The start of the player's turn, and its energy.

use crate::game::LogEntry;
use crate::game::{Game, GameEvent, Phase, Who};

impl Game {
    pub(in crate::game) fn start_player_turn(&mut self) {
        self.turn += 1;
        self.note(LogEntry::YourTurn { turn: self.turn });
        self.emit(GameEvent::TurnStarted {
            who: Who::Player,
            turn: self.turn,
        });
        self.enter_phase(Who::Player, Phase::Start);
        self.board.player.normal_summoned = false;
        self.board.player.cortege_this_turn = false;
        self.clear_turn_marks();
        self.board.player.clear_turn_boosts();
        self.board.player.attack_declared = false;
        for m in self.board.player.monsters.iter_mut().flatten() {
            m.attacked = false;
            m.position_fixed = false;
            m.battled = false;
            m.cannot_attack = m.cannot_attack_next > 0;
            m.cannot_attack_next = m.cannot_attack_next.saturating_sub(1);
        }
        self.focus = None;
        self.gain_energy();
        self.turn_start_burns(Who::Player);
        self.draw(Who::Player);
        if self.turn == 1 {
            self.first_turn_relics();
        }
        self.settle_obligations();
        self.enter_phase(Who::Player, Phase::Main);
    }

    /// A turn of either side begins: what "once per turn" and "this turn" effects of both sides counted starts afresh.
    pub(in crate::game) fn clear_turn_marks(&mut self) {
        self.board.player.used_once_per_turn.clear();
        self.board.enemy.used_once_per_turn.clear();
        self.board.player.banished_this_turn.clear();
        self.board.enemy.banished_this_turn.clear();
        self.board.player.used_life_triggers.clear();
        for side in [&mut self.board.player, &mut self.board.enemy] {
            side.perks.used_this_turn.clear();
        }
        self.board.player.summoned_this_turn = false;
    }

    /// The turn's power energy, up to the maximum (none without powers).
    pub(in crate::game) fn gain_energy(&mut self) {
        if self.powers.is_empty() {
            return;
        }
        let e = &self.rules.energy;
        self.board.player.energy = (self.board.player.energy + e.per_turn).min(e.max);
        self.emit(GameEvent::Energy {
            to: self.board.player.energy,
        });
    }
}
