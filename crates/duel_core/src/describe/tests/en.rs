use crate::card::Filter;
use crate::describe::{Noun, filter_text};
use crate::{Content, Lang};

fn text(id: &str) -> String {
    let c = Content::load_default().expect("data/ should load");
    let d = c.cards.get(c.cards.id(id));
    c.display_text(Lang::En, d, d.enemy)
}

#[test]
fn player_cards() {
    assert_eq!(
        text("lyre_wraith"),
        "Graveyard · once per turn\nCost: banish this card.\nEffect: special summon 1 Dirgewrought monster from your deck."
    );
    assert_eq!(
        text("brass_lament"),
        "On summon (optional)\nCost: erode 2.\nEffect: add 1 Dirgewrought card from your deck to your hand."
    );
    assert_eq!(
        text("lullaby_engine"),
        "1 Dirgewrought monster (not a Cortege).\nCan't be used as Effigy material.\nOn summon (optional)\nCost: discard 1 card.\nEffect: add 1 Dirgewrought field spell or Reliquary monster from your deck to your hand."
    );
    assert_eq!(
        text("downbeat"),
        "1. When the opponent attacks\n   Effect: destroy the attacking monster.\n2. Graveyard\n   Cost: banish this card.\n   Effect: draw 1."
    );
    assert_eq!(
        text("reprise"),
        "Effect: shuffle up to 3 banished Machines or Dirgewrought field spells into your deck, then, if you shuffled 2 or more, draw 1."
    );
}

#[test]
fn enemy_cards() {
    assert_eq!(
        text("rb_toothbearer"),
        "Tag-in\nEffect: its ATK becomes 1400."
    );
    assert_eq!(
        text("rb_sandwarden"),
        "Enters in defense position and can't change to attack position.\nTag-in\nEffect: its DEF becomes 1400."
    );
    assert_eq!(
        text("rb_overgrown_ring"),
        "Lasting\nEffect: each tag-out adds a counter (max 4). Ringborn gain 200 ATK per counter."
    );
    assert_eq!(
        text("gl_levanter"),
        "Enters in defense position and can't change to attack position.\nOn summon\nEffect: Gleaner monsters you control gain 300 ATK until the end of this turn."
    );
}

#[test]
fn an_enemy_never_chooses() {
    let c = Content::load_default().expect("data/ should load");
    for d in c.cards.cards.iter().filter(|d| d.enemy) {
        let text = c.display_text(Lang::En, d, d.enemy);
        assert!(!text.contains("(optional)"), "{}: {text}", d.id);
    }
}

#[test]
fn a_tag_alone_is_plural_only_if_it_can_be() {
    let c = Content::load_default().expect("data/ should load");
    let plural = |tag: &str| {
        let f = Filter {
            archetype: Some(tag.into()),
            ..Filter::default()
        };
        filter_text(c.language(Lang::En), &f, Noun::Card, true)
    };
    assert_eq!(plural("gleaner"), "Gleaners");
    assert_eq!(plural("ringborn"), "Ringborn");
    assert_eq!(plural("dirgewrought"), "Dirgewrought");
}

#[test]
fn drafts_keep_their_written_text() {
    assert_eq!(
        text("rb_last_toll"),
        "Effect: deal 1000 damage if the opponent controls no monsters."
    );
}

#[test]
fn chain_cards() {
    assert_eq!(
        text("swell"),
        "1. When the opponent activates a monster effect\n   Effect: negate it; destroy the monster whose effect is negated.\n2. When the opponent activates a spell\n   Effect: negate it.\n3. Graveyard\n   Cost: banish this card.\n   Effect: draw 1."
    );
    assert!(text("unfinished_spire").contains("during the enemy's turn"));
}

/// The same card reads as its holder plays it: the enemy banishes from its pool and uses all its triggers, you
/// banish from your deck and choose.
#[test]
fn a_card_reads_as_its_holder_plays_it() {
    let c = Content::load_default().expect("data/ should load");
    let d = c.cards.get(c.cards.id("lintel"));
    assert_eq!(
        c.display_text(Lang::En, d, true),
        "On summon\nEffect: banish 1 Lychgate monster from your current pool."
    );
    assert_eq!(
        c.display_text(Lang::En, d, false),
        "On summon (optional)\nEffect: banish 1 Lychgate monster from your deck."
    );
}
