//! The colors a card's icon can take, by the name its data gives (`tint`): one per family, so that a hand is
//! read at a glance. A color never tells two cards apart alone: their icons differ too.

const TINTS: [(&str, [u8; 3]); 8] = [
    ("brass", [224, 164, 88]),
    ("silver", [214, 218, 230]),
    ("rose", [236, 130, 178]),
    ("violet", [176, 142, 240]),
    ("teal", [82, 200, 190]),
    ("ember", [240, 118, 76]),
    ("moss", [140, 196, 96]),
    ("blood", [206, 72, 72]),
];

/// The color of that name.
pub fn tint(name: &str) -> Option<[u8; 3]> {
    TINTS.iter().find(|(n, _)| *n == name).map(|&(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::tint;
    use crate::icon::Icon;
    use duel_core::test_support::test_content;
    use std::collections::HashMap;

    /// Every card the player can own has its own picture, a mark and a known color; an upgrade looks like
    /// its base.
    #[test]
    fn every_player_card_has_its_own_look() {
        let cards = &test_content().cards.cards;
        let mut taken = HashMap::new();
        for d in cards.iter().filter(|d| !d.enemy) {
            let look = d
                .look
                .as_ref()
                .unwrap_or_else(|| panic!("{}: no look", d.id));
            for name in [&look.icon, &look.mark] {
                assert!(Icon::from_name(name).is_some(), "{}: icon {name}", d.id);
            }
            assert!(tint(&look.tint).is_some(), "{}: tint", d.id);
            match &d.upgrade_of {
                Some(base) => {
                    let base = cards.iter().find(|b| b.id == *base).expect("a base");
                    assert_eq!(d.look, base.look, "{}", d.id);
                }
                None => {
                    let other = taken.insert(look.icon.clone(), d.id.clone());
                    assert_eq!(other, None, "{} shares its icon", d.id);
                }
            }
        }
    }
}
