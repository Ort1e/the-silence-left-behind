//! Every character the player can read is in the font: a missing one is an empty box.

use super::test_content;
use crate::look::theme;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

fn characters(dir: &Path, out: &mut BTreeSet<char>) {
    for e in fs::read_dir(dir).expect("a folder") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            characters(&p, out);
        } else if p.extension().is_some_and(|x| x == "ron") {
            out.extend(fs::read_to_string(&p).expect("a text file").chars());
        }
    }
}

#[test]
fn every_character_of_the_data_has_a_glyph() {
    let mut wanted = BTreeSet::new();
    characters(&test_content().root, &mut wanted);
    assert!(wanted.contains(&'œ'), "data/ is read");
    // The patch notes, the marks written by the screens, and capitals made from a lowercase (`capitalize`).
    wanted.extend(presenter::changelog::TEXT.chars());
    wanted.extend("·—Œ".chars());
    let upper: Vec<char> = wanted.iter().flat_map(|c| c.to_uppercase()).collect();
    wanted.extend(upper);

    let face = ttf_parser::Face::parse(theme::FONT, 0).expect("a font");
    let missing: Vec<char> = wanted
        .into_iter()
        .filter(|c| !c.is_control() && face.glyph_index(*c).is_none())
        .collect();
    assert!(missing.is_empty(), "not in the font: {missing:?}");
}
