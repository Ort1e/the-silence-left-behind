//! A card's name on its face: the fitting is in `cardgen`, shared with devtools; this keeps the check on the real cards.

pub use cardgen::name::fit;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every "Reliquary - ..." card (and any other "X - Y" name), in both languages: two lines cut after
    /// the dash, at the big card's size and at the collection's and the hand's.
    #[test]
    fn every_dash_name_is_on_two_lines_at_every_size() {
        let content = crate::tests::test_content();
        let mut seen = 0;
        for lang in [presenter::Lang::En, presenter::Lang::Fr] {
            for card in 0..content.cards.cards.len() {
                let name = content.card_name(lang, card);
                let Some(i) = name.find(" - ") else { continue };
                let want = format!("{} -\n{}", &name[..i], &name[i + 3..]);
                for (w, h) in [(330.0, 440.0), (150.0, 200.0), (105.0, 140.0), (60.0, 80.0)] {
                    assert_eq!(fit(name, w, h).0, want, "{name} at {w}x{h}");
                }
                seen += 1;
            }
        }
        assert!(seen > 0, "no card name with a dash");
    }
}
