//! The traveler's stats (docs/design/traveler.md, "Stats"): points won by beating fights, placed on the map, and
//! what the run reads from them. Numbers: `rules.stats`.

use super::{Run, RunState};
pub use crate::content::Stat;
use crate::content::{Content, SetBonus, StatBonus};
use serde::{Deserialize, Serialize};

/// What a run holds of its traveler.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub vigor: u32,
    pub focus: u32,
    pub memory: u32,
    /// Points won and not placed yet.
    pub points: u32,
    fights_won: u32,
    /// Memory's free card removal was used in the current biome.
    free_removal_used: bool,
}

impl Stats {
    pub fn of(&self, stat: Stat) -> u32 {
        match stat {
            Stat::Vigor => self.vigor,
            Stat::Focus => self.focus,
            Stat::Memory => self.memory,
        }
    }
}

fn bonus_in(bonus: StatBonus, stat: Stat) -> i32 {
    match stat {
        Stat::Vigor => bonus.vigor,
        Stat::Focus => bonus.focus,
        Stat::Memory => bonus.memory,
    }
}

impl Run {
    /// Puts one point in `stat`, on the map, for the rest of the run.
    pub fn raise(&mut self, c: &Content, stat: Stat) -> Result<(), String> {
        if self.state != RunState::Map {
            return Err("points are placed between fights".to_owned());
        }
        if self.stats.points == 0 {
            return Err("no point to place".to_owned());
        }
        if !self.can_raise(c, stat) {
            return Err(format!("{stat:?} gives nothing more"));
        }
        self.stats.points -= 1;
        match stat {
            Stat::Vigor => {
                self.stats.vigor += 1;
                self.start_life += c.rules.stats.vigor.life;
            }
            Stat::Focus => self.stats.focus += 1,
            Stat::Memory => self.stats.memory += 1,
        }
        Ok(())
    }

    /// `false` once another point of `stat` would never give anything: Focus has only its two steps.
    pub fn can_raise(&self, c: &Content, stat: Stat) -> bool {
        stat != Stat::Focus || self.stat(c, stat) < self.steps(c).1 as i32
    }

    /// A fight was won: every `fights_per_point` of them give a point.
    pub(super) fn count_won_fight(&mut self, c: &Content) {
        self.stats.fights_won += 1;
        let every = c.rules.stats.fights_per_point;
        if every > 0 && self.stats.fights_won.is_multiple_of(every) {
            self.stats.points += 1;
        }
    }

    /// What the run has in `stat`: the points placed, the pieces worn and their sets. Below 0 with a piece that takes
    /// more than there is.
    pub fn stat(&self, c: &Content, stat: Stat) -> i32 {
        let mut totals = Stat::ALL.map(|s| self.stats.of(s) as i32);
        for piece in self.gear.worn.iter().filter_map(|id| c.piece(id)) {
            for (total, s) in totals.iter_mut().zip(Stat::ALL) {
                *total += bonus_in(piece.stats, s);
            }
            let temper = self.gear.tempered.get(&piece.id).copied().unwrap_or(0);
            totals[piece.main_stat() as usize] += i32::from(temper);
        }
        for (_, bonus) in c.set_bonuses(&self.gear.worn) {
            if let &SetBonus::LowestStat(points) = bonus {
                // `min_by_key` keeps the first on a tie: the order of `Stat::ALL`.
                if let Some(low) = totals.iter_mut().min_by_key(|t| **t) {
                    *low += points;
                }
            }
        }
        totals[stat as usize]
    }

    /// The points a stat needs for its first and second step, in this run.
    pub fn steps(&self, c: &Content) -> (u32, u32) {
        let mut bonuses = c.set_bonuses(&self.gear.worn).into_iter();
        let moved = bonuses.find_map(|(_, b)| match b {
            &SetBonus::Steps(first, second) => Some((first, second)),
            SetBonus::LowestStat(_) | SetBonus::Effect(_) => None,
        });
        moved.unwrap_or(c.rules.stats.steps)
    }

    /// How many of the two steps `stat` has reached.
    pub fn steps_reached(&self, c: &Content, stat: Stat) -> u32 {
        let (first, second) = self.steps(c);
        let at = self.stat(c, stat);
        u32::from(at >= first as i32) + u32::from(at >= second as i32)
    }

    /// The most life the traveler has: what healing stops at, out of a fight and in it.
    pub fn max_life(&self, c: &Content) -> i32 {
        c.rules.player_life_points + c.rules.stats.vigor.life * self.stat(c, Stat::Vigor)
    }

    /// The percent of the maximum life a rest site gives back.
    pub(super) fn rest_percent(&self, c: &Content) -> u32 {
        let base = c.rules.life.rest_percent;
        match self.steps_reached(c, Stat::Vigor) {
            2 => c.rules.stats.vigor.rest_percent.max(base),
            _ => base,
        }
    }

    /// The energy a fight starts with.
    pub fn start_energy(&self, c: &Content) -> u32 {
        let (first, second) = c.rules.stats.focus_energy;
        match self.steps_reached(c, Stat::Focus) {
            0 => 0,
            1 => first,
            _ => second,
        }
    }

    /// The percent of memory shards Memory adds.
    pub(super) fn memory_shards_percent(&self, c: &Content) -> u32 {
        c.rules.stats.memory.shards_percent * self.stat(c, Stat::Memory).max(0) as u32
    }

    /// The cards Memory adds to a reward offer.
    pub(super) fn memory_offered(&self, c: &Content) -> usize {
        match self.steps_reached(c, Stat::Memory) {
            0 => 0,
            _ => c.rules.stats.memory.offered,
        }
    }

    /// The next card removal at a Reminder costs nothing.
    pub fn free_removal(&self, c: &Content) -> bool {
        self.steps_reached(c, Stat::Memory) == 2 && !self.stats.free_removal_used
    }

    pub(super) fn use_free_removal(&mut self) {
        self.stats.free_removal_used = true;
    }

    /// A new biome: its free removal is there again.
    pub(super) fn renew_free_removal(&mut self) {
        self.stats.free_removal_used = false;
    }
}
