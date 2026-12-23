//! The patch notes shown once after an update: what changed since the version the save last saw.

use super::Keeper;
use crate::changelog::{self, Release};
use std::cmp::Ordering;

/// What a save from before the patch notes has seen.
pub const FIRST: &str = "1.0.0";

impl Keeper {
    /// The releases to show once to the player of game version `current`, newest first. None for a new save (it
    /// sees `current` from now on), a damaged or locked one, nor one a newer game has seen.
    pub fn news(&mut self, current: &str) -> Vec<&'static Release> {
        self.news_in(changelog::releases(), current)
    }

    pub(super) fn news_in<'a>(&mut self, all: &'a [Release], current: &str) -> Vec<&'a Release> {
        if self.locked {
            return Vec::new();
        }
        if self.fresh {
            self.saw(current);
            return Vec::new();
        }
        let seen = self.save.seen_version.as_deref().unwrap_or(FIRST);
        changelog::since(all, seen, current)
    }

    /// The news of `current` were shown: kept, unless the save has seen a later version.
    pub fn saw(&mut self, current: &str) {
        let seen = self.save.seen_version.as_deref().unwrap_or(FIRST);
        if self.save.seen_version.is_none()
            || changelog::compare(current, seen) == Ordering::Greater
        {
            self.save.seen_version = Some(current.to_owned());
        }
    }
}
