//! `<lang>/releases.ron`: the names of the numbered releases, by version (`CHANGELOG.md` has the English ones). A
//! language without the file, or a release without a name in it, reads the English name.

use super::written::Written;
use crate::Lang;
use crate::files::{Files, parse};
use std::collections::BTreeMap;

/// The name of each release written in a language, by version ("1.5.0").
pub type ReleaseNames = BTreeMap<String, String>;

/// `<lang>/releases.ron`, if the language has one.
pub(crate) fn load(files: &Files, lang: Lang) -> Result<ReleaseNames, String> {
    let path = lang.file("releases.ron");
    match files.exists(&path) {
        true => parse(files, &path),
        false => Ok(ReleaseNames::new()),
    }
}

pub(crate) fn written(names: &ReleaseNames, out: &mut Written) {
    for (version, name) in names {
        out.add("release", version, name);
    }
}

/// The name of the release `version` in the language, if it's written there.
pub fn release_name<'a>(names: &'a ReleaseNames, version: &str) -> Option<&'a str> {
    names
        .get(version)
        .map(String::as_str)
        .filter(|s| !s.is_empty())
}
