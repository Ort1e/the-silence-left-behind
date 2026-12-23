//! Small helpers with no dependency on the rest of the crate: any module may use them.

/// This crate's folder in the source tree, for what a build reads from there. A published build (`TSL_PUBLISH`,
/// set by the release) holds `.` instead: the folder's path has the builder's name in it.
pub(crate) const SOURCE: &str = match option_env!("TSL_PUBLISH") {
    Some(_) => ".",
    None => env!("CARGO_MANIFEST_DIR"),
};

/// The first letter in upper case (accents too).
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// FNV-1a, 64 bits.
#[derive(Debug, Clone, Copy)]
pub struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    pub fn eat(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }

    pub fn finish(self) -> u64 {
        self.0
    }
}

/// The same hash as a `Hasher`, for the card-id lookup (`card/fast_hash.rs`).
impl std::hash::Hasher for Fnv {
    fn write(&mut self, bytes: &[u8]) {
        self.eat(bytes);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}
