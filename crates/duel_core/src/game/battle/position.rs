//! Battle position: the turn action that turns a monster to attack or defense position.

use crate::card::Kind;
use crate::game::{Fate, LogEntry};
use crate::game::{Game, GameEvent, Phase, Who, Zone};

impl Game {
    /// True if the monster of `w` in `zone` may change its battle position now: once per monster per turn, in the
    /// main phase (before the battle phase), never the turn it was normal summoned. A face-down one
    /// turns up, unless it is one that emerges by its own rules. Never a Cortege monster (never in defense) or one that can only be in defense.
    pub(crate) fn can_change_position(&self, w: Who, zone: usize) -> bool {
        self.phase != Phase::Battle
            && self.side(w).monsters[zone].as_ref().is_some_and(|m| {
                let d = self.card(m.card);
                let turns = if m.face_down {
                    d.burrow.is_none()
                } else {
                    !d.defense_position && d.kind != Kind::Cortege
                };
                turns && !m.position_fixed
            })
    }

    /// The monster of `w` in `zone` turns to the other battle position, and can't change it again this turn.
    pub(in crate::game) fn change_position(&mut self, w: Who, zone: usize) {
        if self.face_down(w, zone) {
            return self.turn_up_by_hand(w, zone);
        }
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

    /// True if an attack of `atk` beats the monster of `w` in `zone`: its ATK, or its DEF in defense position.
    pub(in crate::game) fn beaten_by(&self, atk: i32, w: Who, zone: usize) -> bool {
        let m = self.side(w).monsters[zone].as_ref();
        m.is_some_and(|m| {
            atk > if m.attack_position {
                self.atk(w, zone)
            } else {
                self.def(w, zone)
            }
        })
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
        let (attacking, cannot, face_down) = (m.attack_position, m.cannot_attack, m.face_down);
        let d = w.other();
        let atk = self.atk(w, zone);
        let theirs: Vec<usize> = (0..self.rules.zones)
            .filter(|&t| self.side(d).monsters[t].is_some())
            .collect();
        let can_win = theirs.is_empty() || theirs.iter().any(|&t| self.beaten_by(atk, d, t));
        let threat = theirs
            .iter()
            .filter(|&&t| matches!(&self.side(d).monsters[t], Some(m) if m.attack_position))
            .map(|&t| self.atk(d, t))
            .max()
            .unwrap_or(0);
        let turn = if face_down {
            // It hides only from what it can't face.
            can_win || threat <= atk
        } else if attacking {
            !can_win && threat > atk
        } else {
            can_win && !cannot
        };
        if turn {
            self.change_position(w, zone);
        }
    }
}
