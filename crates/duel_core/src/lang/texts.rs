//! `<lang>/text.ron`: the sentences of the program. The front end knows the keys.

use super::written::Written;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The sentences of one language: by group, then by name.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct Texts(BTreeMap<String, BTreeMap<String, String>>);

impl Texts {
    pub fn get(&self, group: &str, name: &str) -> Option<&str> {
        Some(self.0.get(group)?.get(name)?.as_str())
    }

    /// Every group and name.
    pub fn keys(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .flat_map(|(g, names)| names.keys().map(move |n| (g.as_str(), n.as_str())))
    }

    /// `file`: the beginning of the keys.
    pub(crate) fn written(&self, file: &str, out: &mut Written) {
        for (group, names) in &self.0 {
            for (name, sentence) in names {
                out.add(file, &format!("{group}.{name}"), sentence);
            }
        }
    }
}
