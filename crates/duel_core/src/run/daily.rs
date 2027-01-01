//! The daily run: the same seed, class and unlocks for everyone on one UTC day (`docs/DECISIONS.md`, 2026-12-22).
//! The clock is read by the caller; here a day is a number of seconds, so the same day gives the same run everywhere.

use super::{Pieces, Start, Unlock};
use crate::content::{Content, Slot};
use crate::rng::{Rng, mix};

const DAY_SECS: u64 = 86_400;
/// Seeds are drawn below this, like the ones a player's new run draws.
const SEEDS: u64 = 10_000_000_000;

/// One UTC day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    /// Days since 1970-01-01.
    pub number: u64,
    pub year: u64,
    pub month: u64,
    pub day: u64,
}

impl Day {
    /// The day of a moment, in seconds since 1970 (UTC).
    pub fn of(time: u64) -> Day {
        let number = time / DAY_SECS;
        // Days to a date: years that start in March, in eras of 400 years.
        let z = number + 719_468;
        let (era, doe) = (z / 146_097, z % 146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + u64::from(month <= 2);
        Day {
            number,
            year,
            month,
            day,
        }
    }

    /// `2026-12-22`.
    pub fn label(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// The seed of the day's run.
    pub fn seed(&self) -> u64 {
        mix(self.year * 10_000 + self.month * 100 + self.day) % SEEDS
    }

    /// The class of the day: every Doctrine, one after the other, whatever the save has unlocked.
    pub fn class(&self, c: &Content) -> Option<String> {
        let all = &c.rules.doctrines;
        let n = usize::try_from(self.number).ok()?;
        all.get(n.checked_rem(all.len())?).cloned()
    }

    /// The pieces everyone starts with: one of `class`'s per slot, drawn by the day, untempered, level 0.
    pub fn start(&self, c: &Content, class: &str) -> Start {
        let mut rng = Rng::new(mix(self.seed()));
        let mut starting = Vec::new();
        for slot in Slot::ALL {
            let mut left: Vec<&str> = c
                .gear
                .iter()
                .filter(|g| g.slot == slot && c.finds(class, g))
                .map(|g| g.id.as_str())
                .collect();
            if !left.is_empty() {
                starting.push(left.swap_remove(rng.below(left.len())).to_owned());
            }
        }
        let pieces: Pieces = starting.iter().map(|id| (id.clone(), 0)).collect();
        Start {
            pieces,
            level: 0,
            starting,
        }
    }

    /// What everyone starts with: every Doctrine, and no power a win unlocks.
    pub fn unlocks(&self, c: &Content) -> Vec<Unlock> {
        let all = c.rules.doctrines.iter();
        all.map(|d| Unlock::Doctrine(d.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_a_utc_date() {
        let day = Day::of(951_827_696);
        assert_eq!(day.label(), "2000-02-29");
        assert_eq!(Day::of(1_798_761_599).label(), "2026-12-31");
        assert_eq!(Day::of(0).label(), "1970-01-01");
    }

    /// Whatever a save has unlocked: everyone plays the same class, a locked one too.
    #[test]
    fn the_days_take_every_doctrine_in_turn() {
        let c = crate::test_support::test_content();
        let of = |day: u64| Day::of(day * 86_400).class(c).expect("a class");
        let mut two = [of(20_000), of(20_001)];
        two.sort();
        assert_eq!(two, ["dirgewrought", "lychgate"]);
    }

    #[test]
    fn the_whole_day_has_one_seed_and_the_next_day_another() {
        let (start, end) = (Day::of(1_798_675_200), Day::of(1_798_675_200 + 86_399));
        assert_eq!(start.seed(), end.seed());
        assert_ne!(start.seed(), Day::of(1_798_675_200 + 86_400).seed());
        assert!(start.seed() < SEEDS);
    }
}
