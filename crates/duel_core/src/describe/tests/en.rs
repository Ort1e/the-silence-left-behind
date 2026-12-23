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
        "Graveyard: banish this card; special summon 1 Dirgewrought monster from your deck. Once per turn."
    );
    assert_eq!(
        text("brass_lament"),
        "On summon: you can erode 2; add 1 Dirgewrought card from your deck to your hand."
    );
    assert_eq!(
        text("lullaby_engine"),
        "1 Dirgewrought monster (not a Cortege). Can't be used as Effigy material. On summon: you can discard 1 card; add 1 Dirgewrought field spell or Reliquary monster from your deck to your hand."
    );
    assert_eq!(
        text("downbeat"),
        "When the opponent attacks: destroy the attacking monster. Graveyard: banish this card; draw 1."
    );
    assert_eq!(
        text("reprise"),
        "Shuffle up to 3 banished Machines or Dirgewrought field spells into your deck, then, if you shuffled 2 or more, draw 1."
    );
}

#[test]
fn enemy_cards() {
    assert_eq!(text("rb_toothbearer"), "Tag-in: its ATK becomes 1400.");
    assert_eq!(
        text("rb_sandwarden"),
        "Enters in defense position: it guards, and does not attack. Tag-in: its DEF becomes 1400."
    );
    assert_eq!(
        text("rb_overgrown_ring"),
        "Each tag-out adds a counter (max 4). Ringborn gain 200 ATK per counter."
    );
    assert_eq!(
        text("gl_levanter"),
        "Enters in defense position: it guards, and does not attack. On summon: Gleaner monsters you control gain 300 ATK until the end of this turn."
    );
}

#[test]
fn an_enemy_never_chooses() {
    let c = Content::load_default().expect("data/ should load");
    for d in c.cards.cards.iter().filter(|d| d.enemy) {
        let text = c.display_text(Lang::En, d, d.enemy);
        assert!(!text.to_lowercase().contains("you can"), "{}: {text}", d.id);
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
    let c = Content::load_default().expect("data/ should load");
    let relics = c.archetypes.iter().flat_map(|a| &a.relics);
    let draft = relics.clone().find(|r| r.draft).expect("a draft relic");
    let written = c.draft_relic_text(Lang::En, &draft.id).expect("a text");
    assert_eq!(c.relic_text(Lang::En, draft), written);
    assert_eq!(
        text("rb_last_toll"),
        "Deal 1000 damage if the opponent controls no monsters."
    );
}

#[test]
fn chain_cards() {
    assert_eq!(
        text("swell"),
        "When the opponent activates a monster effect: negate it; destroy the monster whose effect is negated. When the opponent activates a spell: negate it. Graveyard: banish this card; draw 1."
    );
    assert!(text("unfinished_spire").contains("During the enemy's turn"));
}

/// The same card reads as its holder plays it: the enemy banishes from its pool and uses all its triggers, you
/// banish from your deck and choose.
#[test]
fn a_card_reads_as_its_holder_plays_it() {
    let c = Content::load_default().expect("data/ should load");
    let d = c.cards.get(c.cards.id("lintel"));
    assert_eq!(
        c.display_text(Lang::En, d, true),
        "On summon: banish 1 Lychgate monster from your current pool."
    );
    assert_eq!(
        c.display_text(Lang::En, d, false),
        "On summon: you can banish 1 Lychgate monster from your deck."
    );
}
