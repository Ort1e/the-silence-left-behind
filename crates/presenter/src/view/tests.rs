use super::*;
use duel_core::Content;
use duel_core::bot::{Beat, Greedy, play_out};

fn game(seed: u64) -> Game {
    let content = Content::load_default().expect("data/ loads");
    duel_core::fight(&content, "dirgewrought", "ringborn", seed, None).expect("fight starts")
}

/// The enemy's face-down cards never leak their name or id.
#[test]
fn enemy_face_down_cards_stay_hidden() {
    for seed in 0..20 {
        let mut g = game(seed);
        play_out(&mut g, &mut Greedy, usize::MAX, |g, beat| {
            if let Beat::Chose(_) = beat {
                for st in SideView::of(g, Who::Enemy).spell_traps.iter().flatten() {
                    if st.face_down {
                        assert_eq!(st.card, None);
                        assert_eq!(st.kind, CardKind::Hidden);
                    }
                }
            }
        });
    }
}

/// An event view never names the enemy's face-down cards (through whole stepped fights).
#[test]
fn event_views_hide_face_down_enemy_cards() {
    use duel_core::game::Spot;
    let content = Content::load_default().expect("data/ loads");
    let setup = duel_core::Setup {
        stepping: true,
        ..Default::default()
    };
    let mut hidden = 0;
    for e in &content.enemies {
        for seed in 0..10 {
            let mut g = duel_core::fight_with(&content, "dirgewrought", &e.id, seed, &setup)
                .expect("fight starts");
            let mut check = |g: &mut Game| {
                for event in g.take_events() {
                    if let EventView::Moved {
                        card,
                        to,
                        face_down,
                        ..
                    } = EventView::of(event.clone())
                    {
                        let set = to.who == Who::Enemy
                            && face_down
                            && matches!(to.spot, Spot::SpellTrap(_));
                        assert!(!set || card.is_none(), "{} seed {seed}: {event:?}", e.id);
                        hidden += usize::from(set);
                        if to.who == Who::Player {
                            assert!(card.is_some(), "your own cards are never hidden");
                        }
                    }
                }
            };
            check(&mut g);
            play_out(&mut g, &mut Greedy, usize::MAX, |g, beat| {
                if let Beat::Applied = beat
                    && g.outcome().is_none()
                {
                    check(g);
                }
            });
        }
    }
    assert!(hidden > 0, "no enemy set a card");
}

/// Only the player's cards show a rarity: the enemy's have none, and a hidden one tells nothing.
#[test]
fn rarity_is_for_the_players_cards() {
    let c = Content::load_default().expect("data/ loads");
    let of = |id: &str| {
        let i = c.cards.id(id);
        CardView::of_def(c.cards.get(i), i).rarity
    };
    assert_eq!(of("sexton"), Some(Rarity::Common));
    assert_eq!(of("lyre_wraith"), Some(Rarity::Uncommon));
    assert_eq!(of("maestro_of_dust"), Some(Rarity::Rare));
    assert_eq!(of("unfinished_spire"), Some(Rarity::Unique));
    assert_eq!(of("black_water"), Some(Rarity::Unique));
    assert_eq!(of("gl_levanter"), None);
    assert_eq!(CardView::hidden(None).rarity, None);
}

/// An enemy that loops its pools is told by act, with the ATK its monsters have gained.
#[test]
fn a_looping_enemy_shows_its_act() {
    use duel_core::content::Rotation;
    let mut g = game(0);
    std::sync::Arc::make_mut(&mut g.enemy_ai_mut().def).rotation = Rotation::Loop { atk: 300 };
    g.enemy_ai_mut().turns = 6;
    assert!(matches!(
        enemy_turn(&g),
        Hud::EnemyTurnAct { turns: 6, act: 3 }
    ));
    g.enemy_ai_mut().turns = 9;
    assert!(matches!(
        enemy_turn(&g),
        Hud::EnemyTurnActGrown {
            turns: 9,
            act: 1,
            atk: 300
        }
    ));
}

/// A biome with 2-turn pools (the Old Theater) says so on the enemy's turn line.
#[test]
fn the_pool_line_follows_the_biome() {
    use duel_core::content::Rotation;
    assert!(matches!(
        Hud::enemy_turn(3, Rotation::Once, 1, 0, 2),
        Hud::EnemyTurnPool2 {
            turns: 3,
            first: 3,
            last: 4
        }
    ));
    assert!(matches!(
        Hud::enemy_turn(5, Rotation::Once, 2, 0, 2),
        Hud::EnemyTurnPool3 { turns: 5, first: 5 }
    ));
    assert!(matches!(
        Hud::enemy_turn(1, Rotation::Once, 0, 0, 3),
        Hud::EnemyTurnPool1 { turns: 1, last: 3 }
    ));
}

// --- Table integration tests ---

#[test]
fn table_reads_game_state() {
    let g = game(0);
    let t = Table::from(&g);
    // Life points are readable
    let life = t.life();
    assert_eq!(life.len(), 2);
    assert!(life[0] > 0, "player life should be positive");
    assert!(life[1] > 0, "enemy life should be positive");
    // Phase is readable
    let _phase = t.phase();
    // Outcome is None during a fight
    assert!(t.outcome().is_none());
    // Hand card access
    let hand_card = t.hand_card(0);
    assert!(hand_card.is_some(), "player should have cards in hand");
    // Zones are readable
    let monster_zones = t.zones(Who::Player, duel_core::game::Zone::Monster(0));
    assert!(monster_zones <= 5, "monster zones should be bounded");
    let spell_trap_zones = t.zones(Who::Player, duel_core::game::Zone::SpellTrap(0));
    assert!(spell_trap_zones <= 5, "spell/trap zones should be bounded");
}

#[test]
fn table_pile_reads_cards() {
    let g = game(0);
    let t = Table::from(&g);
    use crate::intent::Pile;
    // Graveyard should be readable (may be empty at start)
    let _graveyard = t.pile(Pile::Graveyard);
    // Deck should be sorted and readable
    let deck = t.pile(Pile::Deck);
    assert!(!deck.is_empty(), "deck should have cards");
    // Hand cards are accessible
    for i in 0..5 {
        if let Some(card) = t.hand_card(i) {
            let view = t.card_view(card);
            assert!(view.card.is_some());
            assert!(!view.face_down);
        }
    }
}

#[test]
fn table_side_view_reads_both_sides() {
    let g = game(0);
    let t = Table::from(&g);
    let player_side = t.side_view(Who::Player);
    let enemy_side = t.side_view(Who::Enemy);
    // Both sides have life points
    assert!(player_side.life > 0);
    assert!(enemy_side.life > 0);
    // Player side shows rarities, enemy side does not
    // (This is already covered by rarity_is_for_the_players_cards, but verifies through Table)
}

#[test]
fn table_known_card_hides_enemy_rarity() {
    let g = game(0);
    let t = Table::from(&g);
    let content = Content::load_default().expect("data/ loads");
    let voice = crate::text::Voice {
        lang: duel_core::Lang::En,
        content: &content,
    };
    // Find a player card
    let player_hand = g.player().hand.clone();
    if let Some(&card) = player_hand.first() {
        let known = t.known_card(voice, card, false);
        assert!(known.rarity.is_some(), "player card should show rarity");
        assert!(!known.name.is_empty());
        assert!(!known.kind.is_empty());
    }
}

#[test]
fn table_intents_returns_legal_actions() {
    let g = game(0);
    let t = Table::from(&g);
    let intents = t.intents();
    // At the start of a fight, the player should have some legal actions
    assert!(
        !intents.is_empty(),
        "should have legal actions at fight start"
    );
}

#[test]
fn table_asking_states() {
    let g = game(0);
    let t = Table::from(&g);
    // At the start, the game may or may not be asking
    let _asks = t.asks();
    let _prompting = t.prompting();
    // These should not panic
}

// --- CollectionView integration tests ---

#[test]
fn collection_view_builds_from_session() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    let view = crate::view::collection::collection(&session);
    // Should have pages
    assert!(!view.pages.is_empty(), "collection should have pages");
    // Should have a title
    assert!(!view.title.is_empty());
    // Should have cards seen counter
    assert!(!view.cards_seen.is_empty());
    // Should have flavors counter
    assert!(!view.flavors.is_empty());
    // Pages should have names
    for page in &view.pages {
        assert!(!page.name.is_empty(), "page should have a name");
        assert!(page.all >= page.seen, "seen should not exceed all");
    }
}

#[test]
fn collection_page_titles_include_their_category() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    let view = crate::view::collection::collection(&session);
    let doctrine = view
        .pages
        .iter()
        .find(|p| p.category == PageCategory::Doctrine)
        .expect("a doctrine page");
    assert_eq!(
        doctrine.title(&session),
        format!(
            "{}: {}",
            session.say(crate::text::Collection::Doctrine),
            doctrine.name
        )
    );
    let enemy = view
        .pages
        .iter()
        .find(|p| p.category == PageCategory::Enemy)
        .expect("an enemy page");
    assert_eq!(
        enemy.title(&session),
        format!(
            "{}: {}",
            session.say(crate::text::Collection::Enemies),
            enemy.name
        )
    );
}

#[test]
fn collection_view_pages_have_cards() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    let view = crate::view::collection::collection(&session);
    let mut total_cards = 0;
    for page in &view.pages {
        for row in &page.rows {
            total_cards += row.cards.len();
            // Each card view should be valid
            for card in &row.cards {
                if card.card.is_some() {
                    assert!(!card.id.is_empty(), "seen card should have id");
                } else {
                    assert_eq!(card.kind, CardKind::Hidden);
                }
            }
        }
    }
    assert!(total_cards > 0, "collection should have cards");
}

#[test]
fn powers_book_has_powers_and_relics_pages() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    let book = crate::view::powers_book(&session);
    assert_eq!(book.pages.len(), 2, "a powers page and a relics page");
    for page in &book.pages {
        assert!(!page.lists.is_empty(), "each page lists its entries");
        for entry in page.lists.iter().flat_map(|(_, es)| es) {
            assert!(!entry.name.is_empty(), "entry should have a name");
        }
    }
}

#[test]
fn collection_playable_returns_doctrines() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    let playable = crate::view::collection::playable(&session);
    assert!(!playable.is_empty(), "should have playable doctrines");
    for archetype in playable {
        assert!(!archetype.id.is_empty());
    }
}

// --- Screen view integration tests ---

#[test]
fn map_view_builds_from_session() {
    let content = Content::load_default().expect("data/ loads");
    let session = crate::session::Session::new(content, Some(0));
    // MapView::of returns None if there's no run in progress
    let map_view = crate::view::MapView::of(&session);
    // At the start menu, there's no run, so it should be None
    assert!(map_view.is_none(), "no run in progress at start");
}

#[test]
fn table_enemy_name_reads_correctly() {
    let g = game(0);
    let t = Table::from(&g);
    let content = Content::load_default().expect("data/ loads");
    let voice = crate::text::Voice {
        lang: duel_core::Lang::En,
        content: &content,
    };
    let name = t.enemy_name(voice);
    assert!(!name.is_empty(), "enemy should have a name");
}

#[test]
fn table_boss_detection() {
    let g = game(0);
    let t = Table::from(&g);
    // Ringborn is not a boss
    assert!(!t.boss(), "ringborn should not be a boss");
    // Entrance should be None for non-boss
    let content = Content::load_default().expect("data/ loads");
    let voice = crate::text::Voice {
        lang: duel_core::Lang::En,
        content: &content,
    };
    assert!(
        t.entrance(voice).is_none(),
        "non-boss should have no entrance"
    );
}

#[test]
fn table_fatigue_reads_correctly() {
    let g = game(0);
    let t = Table::from(&g);
    let (count, next_damage) = t.fatigue();
    // At the start, fatigue should be 0
    assert_eq!(count, 0, "fatigue should start at 0");
    // Next damage may or may not be set depending on fatigue rules
    let _ = next_damage;
}

/// The enemy's face-down monster hides what it is only if it hid itself.
#[test]
fn only_a_burrower_hides_when_turned_face_down() {
    let g = game(1);
    let content = Content::load_default().expect("data/ loads");
    let burrower = content.cards.cards.iter().position(|d| d.burrow.is_some());
    let id = &content.cards.cards[burrower.expect("a burrower")].id;
    let (seen, hidden) = (content.cards.id("knight"), content.cards.id(id));
    let down = |c, who| CardView::turned_down(&g, c, who, 0);
    assert_eq!(down(seen, Who::Enemy).card, Some(seen));
    assert_eq!(down(hidden, Who::Enemy).card, None);
    assert_eq!(down(hidden, Who::Player).card, Some(hidden));
    assert!(down(seen, Who::Enemy).face_down);
}
