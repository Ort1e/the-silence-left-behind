//! What acts on a monster, with where each thing comes from: for a front end to list (`stats.rs` sums the same).

use crate::card::CardId;
use crate::game::{Game, Source, Who};

/// Where a change to a monster's ATK or DEF comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// A card in force (itself, another monster, a spell, an equip).
    Card(CardId),
    /// Given until the end of the turn: by which card isn't kept.
    ThisTurn,
    /// Set to another value by an effect.
    Changed,
    /// The enemy's pools have looped.
    Cycle,
    /// The enemy's rank.
    Rank,
    /// Your relics, all together.
    Relics,
}

/// One thing acting on a monster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Influence {
    Stats {
        from: Cause,
        atk: i32,
        def: i32,
    },
    /// An equip that changes neither.
    Equipped(CardId),
    Negated,
    CannotAttack,
    /// It can't attack for this many of its side's turns to come.
    CannotAttackNext(u8),
    /// When it destroys a monster by battle, the other side takes this much.
    Burns(i32),
}

impl Game {
    /// What acts on the monster of `w` in `zone`; nothing while it is face-down.
    pub fn influences(&self, w: Who, zone: usize) -> Vec<Influence> {
        let Some(m) = self.side(w).monsters[zone]
            .as_ref()
            .filter(|m| !m.face_down)
        else {
            return Vec::new();
        };
        let mut stats: Vec<(Cause, i32, i32)> = Vec::new();
        let mut add = |from: Cause, atk: i32, def: i32| match stats.iter_mut().find(|s| s.0 == from)
        {
            Some(s) => (s.1, s.2) = (s.1 + atk, s.2 + def),
            None => stats.push((from, atk, def)),
        };
        self.atk_changes(w, zone, &mut |from, v| add(from, v, 0));
        self.def_changes(w, zone, &mut |from, v| add(from, 0, v));
        let changes = stats.into_iter().filter(|s| (s.1, s.2) != (0, 0));
        let mut out: Vec<Influence> = changes
            .map(|(from, atk, def)| Influence::Stats { from, atk, def })
            .collect();
        let equips = self.in_force(w, |src, _| match src {
            Source::Spell(st) if st.equipped_to == Some(zone) => Some(st.card),
            _ => None,
        });
        for card in equips {
            let listed = |i: &Influence| matches!(i, Influence::Stats { from: Cause::Card(c), .. } | Influence::Equipped(c) if *c == card);
            if !out.iter().any(listed) {
                out.push(Influence::Equipped(card));
            }
        }
        if m.negated {
            out.push(Influence::Negated);
        }
        if m.cannot_attack {
            out.push(Influence::CannotAttack);
        }
        if m.cannot_attack_next > 0 {
            out.push(Influence::CannotAttackNext(m.cannot_attack_next));
        }
        if m.burn_on_destroy > 0 && m.acts() {
            out.push(Influence::Burns(m.burn_on_destroy));
        }
        out
    }
}
