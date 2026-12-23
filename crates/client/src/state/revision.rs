//! The redraw counter: what the draw systems compare to know that the fight changed.

/// Differs after each change of what is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Revision(u64);

impl Revision {
    pub(super) fn bump(&mut self) {
        self.0 += 1;
    }
}
