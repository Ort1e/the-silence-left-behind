//! Battle position: the turn action that turns a monster to attack or defense position.

use crate::card::Kind;
use crate::game::{Fate, LogEntry};
use crate::game::{Game, GameEvent, Phase, Who, Zone};

impl Game {
    /// True if the monster of `w` in `zone` may change its battle position now: once per monster per turn, in the
    /// main phase (before the battle phase), never the turn it was normal summoned or set, and never a face-down
    /// monster (it turns up by its own rules), a Cortege monster (never in defense) or one that can only be in defense.
    pub(crate) fn can_change_position(&self, w: Who, zone: usize) -> bool {
        self.phase != Phase::Battle
            && self.side(w).monsters[zone].as_ref().is_some_and(|m| {
                let d = self.card(m.card);
                !m.face_down && !m.position_fixed && !d.defense_position && d.kind != Kind::Cortege
            })
    }

    /// The monster of `w` in `zone` turns to the other battle position, and can't change it again this turn.
    pub(in crate::game) fn change_position(&mut self, w: Who, zone: usize) {
        let Some(m) = self.side_mut(w).monsters[zone].as_mut() else {
            return;
        };
        m.attack_position = !m.attack_position;
        m.position_fixed = true;
        let (card, attack_position) = (m.card, m.attack_position);
        self.focus = Some((w, Zone::Monster(zone)));
        self.emit(GameEvent::PositionChanged {
            who: w,
            zone,
            attack_position,
        });
        self.note(LogEntry::Side {
            who: w,
            fate: Fate::Switches {
                attack: attack_position,
            },
            card,
        });
    }

    /// The piloted side `w` (the enemy, or a bot against another) turns its monster in `zone`: to attack if it
    /// has a target it beats (or the opponent has no monster), to defense if it has none and an opposing monster
    /// out-powers it. No dice: the same board gives the same choice.
    pub(in crate::game) fn pool_position(&mut self, w: Who, zone: usize) {
        if !self.can_change_position(w, zone) {
            return;
        }
        let Some(m) = self.side(w).monsters[zone].as_ref() else {
            return;
        };
        let (attacking, cannot) = (m.attack_position, m.cannot_attack);
        let d = w.other();
        let atk = self.atk(w, zone);
        let theirs: Vec<usize> = (0..self.rules.zones)
            .filter(|&t| self.side(d).monsters[t].is_some())
            .collect();
        let beats = |t: usize| {
            let m = self.side(d).monsters[t].as_ref().unwrap();
            atk > if m.attack_position {
                self.atk(d, t)
            } else {
                self.def(d, t)
            }
        };
        let can_win = theirs.is_empty() || theirs.iter().any(|&t| beats(t));
        let threat = theirs
            .iter()
            .filter(|&&t| matches!(&self.side(d).monsters[t], Some(m) if m.attack_position))
            .map(|&t| self.atk(d, t))
            .max()
            .unwrap_or(0);
        let turn = if attacking {
            !can_win && threat > atk
        } else {
            can_win && !cannot
        };
        if turn {
            self.change_position(w, zone);
        }
    }
}
