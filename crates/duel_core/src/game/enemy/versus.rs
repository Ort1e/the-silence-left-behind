//! A fight between two enemies: no person plays, both sides run on their card pools.

use crate::card::Registry;
use crate::content::{EnemyDef, Rules};
use crate::game::LogEntry;
use crate::game::{Game, PlayerSetup, PoolAi, QueuedStep, Who};

impl Game {
    /// `a` plays the player side, `b` the enemy side; the seed picks who goes first. The fight
    /// runs to the end here: `outcome` is `Won` if `a` wins, `Lost` if `b` wins, `None` if it
    /// hit the turn limit. "You" in the log is `a`.
    pub fn versus(rules: Rules, reg: Registry, a: EnemyDef, b: EnemyDef, seed: u64) -> Self {
        let mut g = Self::blank(rules, reg, b, seed, PlayerSetup::default());
        g.board.player.life_points = a.life_points;
        g.note(LogEntry::VersusBegins {
            a: a.id.clone(),
            a_life: a.life_points,
            b: g.enemy_ai.def.id.clone(),
            b_life: g.board.enemy.life_points,
        });
        g.player_ai = Some(PoolAi::new(a));
        g.place_start_field(Who::Player);
        g.place_start_field(Who::Enemy);
        g.player_first = g.rng.below(2) == 0;
        let first = if g.player_first {
            Who::Player
        } else {
            Who::Enemy
        };
        g.note(LogEntry::GoesFirst { who: first });
        g.queue.steps.push_back(QueuedStep::Begin(first));
        g.run_steps();
        g
    }
}
