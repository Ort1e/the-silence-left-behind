//! The display options the free functions of `theme` and `motion` read (text size, colorblind palette,
//! reduced motion). One value per process in the game; in tests one per thread, so a test that turns an option
//! on cannot change the look of another running beside it. That holds only for an app whose systems run on its
//! test's thread: the tests' `on_this_thread` sees to it.

#[cfg(test)]
pub use local::*;
#[cfg(not(test))]
pub use store::*;

#[cfg(not(test))]
mod store {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

    static TEXT_SCALE: AtomicU32 = AtomicU32::new(0x3F80_0000);
    static COLORBLIND: AtomicBool = AtomicBool::new(false);
    static REDUCED: AtomicBool = AtomicBool::new(false);

    pub fn text_bits() -> u32 {
        TEXT_SCALE.load(Relaxed)
    }
    pub fn swap_text_bits(bits: u32) -> u32 {
        TEXT_SCALE.swap(bits, Relaxed)
    }
    pub fn colorblind() -> bool {
        COLORBLIND.load(Relaxed)
    }
    pub fn swap_colorblind(on: bool) -> bool {
        COLORBLIND.swap(on, Relaxed)
    }
    pub fn reduced() -> bool {
        REDUCED.load(Relaxed)
    }
    pub fn set_reduced(on: bool) {
        REDUCED.store(on, Relaxed);
    }
}

#[cfg(test)]
mod local {
    use std::cell::Cell;

    thread_local! {
        static TEXT_SCALE: Cell<u32> = const { Cell::new(0x3F80_0000) };
        static COLORBLIND: Cell<bool> = const { Cell::new(false) };
        static REDUCED: Cell<bool> = const { Cell::new(false) };
    }

    pub fn text_bits() -> u32 {
        TEXT_SCALE.with(Cell::get)
    }
    pub fn swap_text_bits(bits: u32) -> u32 {
        TEXT_SCALE.with(|c| c.replace(bits))
    }
    pub fn colorblind() -> bool {
        COLORBLIND.with(Cell::get)
    }
    pub fn swap_colorblind(on: bool) -> bool {
        COLORBLIND.with(|c| c.replace(on))
    }
    pub fn reduced() -> bool {
        REDUCED.with(Cell::get)
    }
    pub fn set_reduced(on: bool) {
        REDUCED.with(|c| c.set(on));
    }
}
