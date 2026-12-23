//! Helpers for the tests of every crate (feature `test-support`): the content of `data/`, loaded once.

use crate::content::Content;
use std::sync::LazyLock;

static CONTENT: LazyLock<Content> = LazyLock::new(|| Content::load_default().expect("data/ loads"));

/// The content of `data/`, loaded once for every test of the program. A test that changes it clones it first.
pub fn test_content() -> &'static Content {
    &CONTENT
}
