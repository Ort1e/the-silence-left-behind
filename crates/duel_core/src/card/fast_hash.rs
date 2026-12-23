//! A fast hasher for the card-id lookup (`Registry::by_id`): short strings, no untrusted input, never iterated.
//! FNV-1a, the data fingerprint's hash (`content/fingerprint.rs`).

use std::hash::BuildHasherDefault;

pub type FnvBuild = BuildHasherDefault<crate::util::Fnv>;
