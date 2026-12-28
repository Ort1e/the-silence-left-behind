//! `<lang>/tutorial.ron`: what each step of the first-fight tutorial says, by its id (`data/help.ron`). The same
//! `{values}` as the help.

use super::written::Written;
use crate::Lang;
use crate::files::{Files, parse};
use std::collections::BTreeMap;

pub type TutorialWords = BTreeMap<String, String>;

pub(crate) fn load(files: &Files, lang: Lang) -> Result<TutorialWords, String> {
    let path = lang.file("tutorial.ron");
    match files.exists(&path) {
        true => parse(files, &path),
        false => Ok(TutorialWords::default()),
    }
}

pub(crate) fn written(words: &TutorialWords, out: &mut Written) {
    for (id, sentence) in words {
        out.add("tutorial", id, sentence);
    }
}
