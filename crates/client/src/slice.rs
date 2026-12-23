//! A part of a frame given to background work: a clock in the game, a count of steps in the tests, so the tests
//! play the same on any machine.

use std::time::Duration;

/// Steps a test gives to the work of one frame.
#[cfg(test)]
const TEST_STEPS: usize = 8;

/// The time left to work in this frame.
pub struct Slice {
    #[cfg(not(test))]
    from: web_time::Instant,
    #[cfg(not(test))]
    limit: Duration,
    #[cfg(test)]
    steps: usize,
}

impl Slice {
    /// Starts a slice of `limit` (the game's clock; a test ignores it).
    pub fn of(limit: Duration) -> Slice {
        #[cfg(test)]
        let _ = limit;
        Slice {
            #[cfg(not(test))]
            from: web_time::Instant::now(),
            #[cfg(not(test))]
            limit,
            #[cfg(test)]
            steps: 0,
        }
    }

    /// One step is done: is the slice used up?
    pub fn spent(&mut self) -> bool {
        #[cfg(test)]
        {
            self.steps += 1;
            self.steps >= TEST_STEPS
        }
        #[cfg(not(test))]
        {
            self.from.elapsed() >= self.limit
        }
    }
}
