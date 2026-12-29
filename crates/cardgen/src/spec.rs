//! How a card's data becomes a [`CardSpec`]: the one place that decides whether it has stat plates, which icon and tint
//! it wears, and its level badge. The client (from the views it draws) and devtools (`cards-build`) both ask here.

use crate::compose::CardSpec;
use duel_core::{CardDef, CardId};
use presenter::Icon;
use presenter::view::{CardKind, CardView};

/// The color of a card family: the icon of a baked card, and the client's `theme::kind_color`.
pub fn kind_tint(kind: CardKind) -> [u8; 3] {
    match kind {
        CardKind::Monster => [219, 179, 77],
        CardKind::Spell => [84, 148, 199],
        CardKind::Trap => [199, 84, 92],
        CardKind::Extra => [168, 148, 230],
        CardKind::Hidden => [107, 112, 133],
    }
}

/// The level (or the cortege rating) shown on a card, with its icon; `None` for a card without.
fn level_of(v: &CardView) -> Option<(Icon, u8)> {
    match (v.cortege_rating, v.level) {
        (0, 0) => None,
        (0, n) => Some((Icon::FlatStar, n)),
        (n, _) => Some((Icon::LinkedRings, n)),
    }
}

impl<'a> CardSpec<'a> {
    /// The card as a view draws it: `name` in the player's language, `picture` its art if it has some.
    pub fn from_view(v: &CardView, name: &'a str, picture: Option<&'a [u8]>) -> CardSpec<'a> {
        CardSpec {
            name,
            picture,
            stats: v.atk.is_some(),
            rarity: v.rarity,
            icon: Some((v.icon.svg(), v.tint.unwrap_or_else(|| kind_tint(v.kind)))),
            mark: v.mark.map(|m| (m.svg(), kind_tint(v.kind))),
            level: level_of(v).map(|(i, n)| (i.svg(), n)),
        }
    }

    /// The card as its data prints it (`card` is its id in the registry).
    pub fn for_card(
        def: &CardDef,
        card: CardId,
        name: &'a str,
        picture: Option<&'a [u8]>,
    ) -> CardSpec<'a> {
        CardSpec::from_view(&CardView::of_def(def, card), name, picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use presenter::view::CardKind;

    // --- kind_tint ---

    #[test]
    fn kind_tint_monster_is_gold() {
        assert_eq!(kind_tint(CardKind::Monster), [219, 179, 77]);
    }

    #[test]
    fn kind_tint_spell_is_blue() {
        assert_eq!(kind_tint(CardKind::Spell), [84, 148, 199]);
    }

    #[test]
    fn kind_tint_trap_is_red() {
        assert_eq!(kind_tint(CardKind::Trap), [199, 84, 92]);
    }

    #[test]
    fn kind_tint_extra_is_purple() {
        assert_eq!(kind_tint(CardKind::Extra), [168, 148, 230]);
    }

    #[test]
    fn kind_tint_hidden_is_grey() {
        assert_eq!(kind_tint(CardKind::Hidden), [107, 112, 133]);
    }

    #[test]
    fn kind_tint_all_variants_have_distinct_colors() {
        let kinds = [
            CardKind::Monster,
            CardKind::Spell,
            CardKind::Trap,
            CardKind::Extra,
            CardKind::Hidden,
        ];
        let tints: Vec<[u8; 3]> = kinds.iter().map(|k| kind_tint(*k)).collect();
        for (i, a) in tints.iter().enumerate() {
            for (j, b) in tints.iter().enumerate() {
                if i != j {
                    assert_ne!(a, b, "kinds {i} and {j} share tint {a:?}");
                }
            }
        }
    }

    // --- level_of ---

    fn view_with(level: u8, cortege_rating: u8) -> CardView {
        CardView {
            level,
            cortege_rating,
            ..CardView::default()
        }
    }

    #[test]
    fn level_of_no_level_no_cortege_is_none() {
        let v = view_with(0, 0);
        assert!(level_of(&v).is_none());
    }

    #[test]
    fn level_of_level_only_gives_flat_star() {
        let v = view_with(3, 0);
        let result = level_of(&v);
        assert!(result.is_some());
        let (icon, n) = result.unwrap();
        assert_eq!(icon, Icon::FlatStar);
        assert_eq!(n, 3);
    }

    #[test]
    fn level_of_cortege_rating_gives_linked_rings() {
        let v = view_with(0, 2);
        let result = level_of(&v);
        assert!(result.is_some());
        let (icon, n) = result.unwrap();
        assert_eq!(icon, Icon::LinkedRings);
        assert_eq!(n, 2);
    }

    #[test]
    fn level_of_cortege_rating_takes_precedence_over_level() {
        let v = view_with(5, 3);
        let result = level_of(&v);
        assert!(result.is_some());
        let (icon, n) = result.unwrap();
        assert_eq!(icon, Icon::LinkedRings);
        assert_eq!(n, 3);
    }

    #[test]
    fn level_of_level_one_is_some() {
        let v = view_with(1, 0);
        assert!(level_of(&v).is_some());
    }

    #[test]
    fn level_of_cortege_rating_one_is_some() {
        let v = view_with(0, 1);
        assert!(level_of(&v).is_some());
    }
}
