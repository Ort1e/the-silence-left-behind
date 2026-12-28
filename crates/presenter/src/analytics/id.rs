//! The ID sent with a run, so that one player's runs can't pass for many: a one-way hash of a secret that stays in
//! the save and of the data's hash. Nothing about the player or the machine goes in it.

use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// Random, kept in the save, never sent.
pub type Secret = [u8; 32];

/// A new secret; `None` if the system gives no random bytes.
pub fn new_secret() -> Option<Secret> {
    let mut secret = Secret::default();
    getrandom::fill(&mut secret).ok()?;
    Some(secret)
}

/// The ID of the runs played with `secret` on the data of `data_hash`: 32 hex characters.
pub fn player_id(secret: &Secret, data_hash: u64) -> String {
    let mut hash = Sha256::new();
    hash.update(secret);
    hash.update(data_hash.to_le_bytes());
    let mut id = String::with_capacity(32);
    for byte in hash.finalize().iter().take(16) {
        let _ = write!(id, "{byte:02x}");
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_id_a_secret_and_a_version() {
        let (a, b) = ([1; 32], [2; 32]);
        let id = player_id(&a, 7);
        assert_eq!(id.len(), 32);
        assert_eq!(id, player_id(&a, 7));
        assert_ne!(id, player_id(&a, 8));
        assert_ne!(id, player_id(&b, 7));
        assert_ne!(new_secret(), new_secret());
    }
}
