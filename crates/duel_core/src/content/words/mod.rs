//! The languages against the content: loading what `data/lang/<code>/` says of it, what it lacks, and what the
//! player reads of a definition.

pub(crate) mod help;
mod language;
mod load;
mod missing;
mod names;
mod nouns;
#[cfg(test)]
mod nouns_tests;
#[cfg(test)]
pub(crate) mod tests;
mod written;

pub use help::{HelpLine, HelpSection};
