//! Every text of a language as its files have it, by key: what the record of the translations compares.
//! Nothing is looked up by a list of ids: what is read from a file is here.

use std::collections::BTreeMap;

/// The texts by key: what they are, then whose ("flavor.sexton", "describe.Action.Draw").
#[derive(Default)]
pub(crate) struct Written(pub(crate) BTreeMap<String, String>);

impl Written {
    /// An empty text is one that isn't there.
    pub(crate) fn add(&mut self, what: &str, id: &str, text: &str) {
        if !text.is_empty() {
            let was = self.0.insert(format!("{what}.{id}"), text.to_owned());
            debug_assert!(was.is_none(), "{what}.{id} is written twice");
        }
    }
}
