//! A copy of the fight as the player knows it, for a bot that plays lines ahead. It is the only copy a bot uses: the
//! deck order, the enemy's face-down cards and the fight's rng are never the real ones.

use crate::card::CardId;
use crate::content::Pool;
use crate::game::{FieldMonster, Game, Recorder, Who};
use crate::rng::Rng;
use std::sync::Arc;

impl Game {
    /// The fight as it may be, for a player who knows their own deck list and the enemy's pools: what is hidden is
    /// drawn again with `rng`. Events and log are empty, the enemy's turn runs inside `apply`.
    pub fn imagine(&self, rng: &mut Rng) -> Game {
        let mut g = self.clone();
        g.recorder.log.clear();
        g.recorder = Recorder::default();
        g.stepping = false;
        // Sorted first: the result doesn't depend on the real order.
        g.board.player.deck.sort_unstable();
        rng.shuffle(&mut g.board.player.deck);
        g.redraw_hidden(rng);
        g.reseed(rng.next_u64());
        g
    }

    /// Other chances from here on: the lines a bot compares go on with the same ones.
    pub(crate) fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }

    /// The enemy's face-down cards become others it could have set.
    fn redraw_hidden(&mut self, rng: &mut Rng) {
        let side = &self.board.enemy;
        let known = |m: &&FieldMonster| !m.face_down || self.card(m.card).burrow.is_none();
        let monsters = side.monsters.iter().flatten().filter(known);
        let spells = side.face_up_spells();
        // On the field, so not set again (`pool_ids`).
        let mut taken: Vec<CardId> = monsters.map(|m| m.card).collect();
        taken.extend(spells.map(|s| s.card));
        for z in 0..self.rules.zones {
            if let Some(set) = self.board.enemy.monsters[z]
                .as_ref()
                // One turned face-down was seen: only a card that is set is hidden.
                .filter(|m| m.face_down && self.card(m.card).burrow.is_some())
                .map(|m| m.set_half_turn)
                && let Some(c) = self.could_be_set(set, &taken, true, rng)
            {
                taken.push(c);
                if let Some(m) = self.board.enemy.monsters[z].as_mut() {
                    m.card = c;
                }
            }
            if let Some(set) = self.board.enemy.spell_traps[z]
                .as_ref()
                .filter(|s| s.face_down)
                .map(|s| s.set_half_turn)
                && let Some(c) = self.could_be_set(set, &taken, false, rng)
            {
                taken.push(c);
                if let Some(s) = self.board.enemy.spell_traps[z].as_mut() {
                    s.card = c;
                }
            }
        }
    }

    /// A card the enemy could have set in this half-turn: from that turn's pool, else from any of its pools. `None`
    /// only for a card that can't come from its pools (a test's own board).
    fn could_be_set(
        &self,
        half_turn: u32,
        taken: &[CardId],
        monster: bool,
        rng: &mut Rng,
    ) -> Option<CardId> {
        let def = Arc::clone(&self.enemy_ai.def);
        // Turns alternate: the enemy's n-th turn is in half-turn 2n or 2n + 1.
        let pool = self.enemy_ai.played_pools.get(half_turn as usize / 2);
        let fits = |pools: &[Pool]| -> Vec<CardId> {
            let mut out: Vec<CardId> = Vec::new();
            for p in pools {
                let list = if monster { &p.monsters } else { &p.traps };
                for c in list.iter().map(|id| self.reg.id(id)) {
                    let hides = if monster {
                        self.card(c).burrow.is_some()
                    } else {
                        !self.spent(Who::Enemy, c)
                    };
                    if hides && !taken.contains(&c) && !out.contains(&c) {
                        out.push(c);
                    }
                }
            }
            out
        };
        let mut cards = pool.map_or(Vec::new(), |&p| fits(&def.pools[p..=p]));
        if cards.is_empty() {
            cards = fits(&def.pools);
        }
        rng.pick(&cards)
    }
}
