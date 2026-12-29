//! The collection: what is seen, kept in the save, and the powers unlocked.

use super::*;
use crate::save::tests::Folder;
use crate::view::collection;
use duel_core::RunState;
use duel_core::run::unlock::every_unlock;

fn seen_ids(s: &Session) -> Vec<String> {
    let cards = s.content.cards.cards.iter();
    let seen = cards.filter(|d| s.seen(&d.id)).map(|d| d.id.clone());
    seen.collect()
}

/// From the map to the first fight of the run.
pub(super) fn to_fight(s: &mut Session) {
    while s.screen != Screen::Fight {
        let node = s.flow.run().expect("a run").choices()[0];
        s.pick_node(node);
        match s.screen {
            Screen::Chest => s.leave_chest(),
            Screen::Shop => s.leave_shop(),
            Screen::Rest => play_rest(s),
            Screen::Event => play_event(s),
            _ => {}
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
}

#[test]
fn a_new_save_has_seen_only_the_starters() {
    let s = Session::new(test_content().clone(), None);
    assert!(s.keeper.save.progress.seen.is_empty());
    assert!(!s.keeper.holds_something(), "nothing to reset");
    // Every class's starter is seen, a locked one's too (its pages aren't shown: `view::collection::playable`).
    let starters = |class: &[duel_core::content::ArchetypeDef]| -> Vec<String> {
        let mut ids: Vec<String> = class
            .iter()
            .flat_map(|a| a.starter.main.iter().chain(&a.starter.extra))
            .map(|(id, _)| id.clone())
            .collect();
        ids.sort();
        ids.dedup();
        ids
    };
    let all = starters(&s.content.archetypes);
    let wanted = starters(&s.content.archetypes[..1]);
    let mut seen = seen_ids(&s);
    seen.sort();
    assert_eq!(seen, all);
    let view = collection(&s);
    let class = &view.pages[0];
    assert_eq!(class.seen, wanted.len());
    assert!(class.all > class.seen);
    let faces = class.rows.iter().flat_map(|r| &r.cards);
    assert_eq!(faces.filter(|v| v.card.is_some()).count(), wanted.len());
    // The enemies' cards are all face down, and no relic is found.
    let enemy = view.pages.iter().find(|p| p.enemy).expect("an enemy page");
    assert!(
        enemy.seen == 0
            && enemy
                .rows
                .iter()
                .flat_map(|r| &r.cards)
                .all(|v| v.card.is_none())
    );
    let powers = view
        .pages
        .iter()
        .find(|p| p.name == s.say(crate::text::Collection::PowersAndRelics))
        .expect("the powers page");
    // One page lists the powers of every class the save can play, another the relics.
    let starters = ["Ferryman's Obol", "Mourner's Bell"];
    let known = |r: &&crate::view::Entry| r.on;
    assert!(
        powers.lists[1]
            .1
            .iter()
            .filter(known)
            .all(|r| starters.contains(&r.name.as_str()))
    );
    assert!(
        powers.lists[1]
            .1
            .iter()
            .filter(|r| !r.on)
            .all(|r| r.text.is_empty())
    );
    // Counted over the pages shown: not those of a locked class.
    assert!(view.cards_seen.contains(&format!("{} of", wanted.len())));
}

/// Seen in the offer is enough, and the save keeps it.
#[test]
fn a_reward_offer_is_seen_even_if_not_taken() {
    let dir = Folder::new("seen-reward");
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    s.setup.seed = "7".into();
    s.start_run();
    to_fight(&mut s);
    s.win_fight(i32::MAX);
    let Some(RunState::Reward(offer)) = s.flow.run().map(|r| r.state.clone()) else {
        panic!("a reward");
    };
    let ids: Vec<String> = offer
        .iter()
        .map(|&c| s.content.cards.get(c).id.clone())
        .collect();
    assert!(ids.iter().all(|id| s.seen(id)), "{ids:?}");
    s.take_rewards();
    let mut back = Session::new(test_content().clone(), None);
    back.keep_in(dir.store());
    assert!(ids.iter().all(|id| back.seen(id)), "kept in the save");
    back.keeper.reset();
    assert!(
        back.keeper.save.progress.seen.is_empty(),
        "a reset clears it"
    );
}

#[test]
fn an_enemy_card_shown_in_a_fight_is_seen() {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "2".into();
    s.start_run();
    to_fight(&mut s);
    let enemy_card = |s: &Session| {
        let source = |id: &String| {
            s.content
                .cards
                .find(id)
                .and_then(|c| s.content.card_source.get(&c))
        };
        let seen = &s.keeper.save.progress.seen;
        seen.iter()
            .any(|id| source(id).is_some_and(|src| src.starts_with("enemies/")))
    };
    assert!(!enemy_card(&s));
    for _ in 0..2000 {
        let Some(g) = s.bout.game().filter(|g| g.outcome().is_none()) else {
            break;
        };
        if enemy_card(&s) {
            break;
        }
        if g.busy() {
            s.next();
        } else {
            let i = duel_core::bot::pick(g);
            s.apply(i);
        }
    }
    assert!(enemy_card(&s), "the enemy showed nothing");
    let view = collection(&s);
    assert!(view.pages.iter().any(|p| p.enemy && p.seen > 0));
}

/// A save from before the collection: what it revealed, and its run's deck, were seen.
#[test]
fn an_older_save_has_seen_what_it_revealed_and_its_run() {
    let dir = Folder::new("seen-old");
    dir.put("(version: 2, progress: (revealed: [\"lyre_wraith\"]))");
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    assert!(s.keeper.notice.is_none(), "{:?}", s.keeper.notice);
    assert!(s.seen("lyre_wraith") && !s.seen("brass_lament"));
    // A run with a reward card, saved with nothing seen.
    s.setup.seed = "4".into();
    s.start_run();
    s.flow
        .run_mut()
        .expect("a run")
        .cards
        .push("brass_lament".into());
    s.keeper.save.progress.seen.clear();
    s.keep_run();
    let mut back = Session::new(test_content().clone(), None);
    back.keep_in(dir.store());
    assert!(back.seen("brass_lament") && !back.seen("swell"));
}

#[test]
fn every_power_is_locked_or_unlocked() {
    let mut s = Session::new(test_content().clone(), None);
    let page = |s: &Session| {
        let view = collection(s);
        view.pages
            .into_iter()
            .find(|p| p.name == s.say(crate::text::Collection::PowersAndRelics))
            .expect("the powers page")
    };
    // One page lists the powers of every class the save can play.
    let classes = s.content.archetypes.clone();
    let fresh = page(&s);
    let fresh_powers = &fresh.lists[0].1;
    assert_eq!(fresh_powers.len(), classes[0].powers.len());
    let on = fresh_powers.iter().filter(|p| p.on).count();
    assert_eq!(
        on,
        classes[0].starting_powers().len() + classes[0].unlocked_at_start.len(),
        "the first class's basic + new save's: the other is locked"
    );
    assert!(fresh_powers.iter().all(|p| !p.text.is_empty()));
    let mut all = Vec::new();
    for a in &classes {
        all.extend(every_unlock(&s.content, &a.id));
    }
    s.keeper.save.progress.unlocked = all;
    assert!(
        page(&s).lists[0].1.iter().all(|p| p.on),
        "an all-unlocked save"
    );
}

/// An enemy's page is "???" until one of its cards was seen: its name tells what is ahead.
#[test]
fn an_unmet_enemy_has_no_name() {
    let mut s = Session::new(test_content().clone(), None);
    // A Doctrine's page is named once its class is playable: its cards are the player's own.
    let enemies = |s: &Session| -> Vec<String> {
        let view = collection(s);
        let doctrines = &s.content.rules.doctrines;
        let pages = view.pages.into_iter().filter(|p| p.enemy);
        let both = s.content.enemies.iter().zip(pages);
        both.filter(|(e, _)| !doctrines.contains(&e.id))
            .map(|(_, p)| p.name)
            .collect()
    };
    assert!(enemies(&s).iter().all(|n| n == "???"), "{:?}", enemies(&s));
    let e = s.content.enemies[0].clone();
    let card = s.content.cards_from(&format!("enemies/{}", e.id))[0];
    let id = s.content.cards.get(card).id.clone();
    s.keeper.save.progress.seen.insert(id);
    let names = enemies(&s);
    assert_eq!(names[0], s.voice().enemy(&e));
    assert!(names[1..].iter().all(|n| n == "???"), "only the met one");
}

#[test]
fn an_enemy_page_holds_only_the_cards_of_its_pools() {
    let s = Session::new(test_content().clone(), None);
    let view = collection(&s);
    let pages = view.pages.iter().filter(|p| p.enemy);
    assert_eq!(pages.clone().count(), s.content.enemies.len());
    for (e, page) in s.content.enemies.iter().zip(pages) {
        let mut wanted: Vec<_> = e
            .pools
            .iter()
            .flat_map(|p| p.cards())
            .filter_map(|id| s.content.cards.find(id))
            .filter(|&c| !s.content.cards.get(c).draft)
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        let shown = page.rows.iter().map(|r| r.cards.len()).sum::<usize>();
        assert_eq!((page.all, shown), (wanted.len(), wanted.len()), "{}", e.id);
    }
}

/// An enemy's page lists the cards of its pools: no draft, each once, none of another's.
#[test]
fn an_enemy_page_holds_its_pools_cards_once() {
    let s = Session::new(test_content().clone(), None);
    let view = collection(&s);
    let c = &s.content;
    for (e, page) in c.enemies.iter().zip(view.pages.iter().filter(|p| p.enemy)) {
        let mut wanted: Vec<&String> = e
            .pools
            .iter()
            .flat_map(|p| p.cards())
            .filter(|id| c.cards.find(id).is_some_and(|i| !c.cards.get(i).draft))
            .collect();
        wanted.sort_unstable();
        wanted.dedup();
        let shown: usize = page.rows.iter().map(|r| r.cards.len()).sum();
        assert_eq!(shown, wanted.len(), "{}", e.id);
        assert_eq!(
            (page.all, page.rows.len() <= 1),
            (wanted.len(), true),
            "{}",
            e.id
        );
    }
}

/// An enemy not met keeps its name hidden; a Doctrine's cards are counted with its class, once.
#[test]
fn an_unmet_enemy_is_hidden_and_a_doctrine_is_not_counted_twice() {
    let s = Session::new(test_content().clone(), None);
    let view = collection(&s);
    let unmet = s.say(crate::text::Collection::Unmet);
    let pages: Vec<_> = view.pages.iter().filter(|p| p.enemy).collect();
    assert_eq!(pages.len(), s.content.enemies.len());
    for p in pages.iter().filter(|p| p.seen == 0) {
        assert_eq!(p.name, unmet);
    }
    let total: usize = view
        .pages
        .iter()
        .filter(|p| !p.enemy && p.lists.is_empty())
        .map(|p| p.all)
        .sum();
    let enemy_only: usize = s
        .content
        .enemies
        .iter()
        .zip(pages)
        .filter(|(e, _)| !s.content.rules.doctrines.contains(&e.id))
        .map(|(_, p)| p.all)
        .sum();
    // The counter is "seen of all": its `all` is the classes' and generic cards plus the enemies' own.
    let all = format!("{}", total + enemy_only);
    assert!(view.cards_seen.contains(&all), "{}", view.cards_seen);
}

#[test]
fn a_binder_page_lists_every_piece_and_tracks_what_is_found() {
    let mut s = Session::new(test_content().clone(), None);
    let gear_heading = s.say(crate::text::Gear::Heading);
    let binder_idx = collection(&s)
        .pages
        .iter()
        .position(|p| p.lists.first().is_some_and(|(h, _)| h == &gear_heading))
        .expect("a binder page");
    s.pages.show_collection_page(binder_idx);
    let empty = &collection(&s).pages[binder_idx];
    assert_eq!(empty.seen, 0);
    assert!(empty.all > 0);
    assert!(
        empty.lists[0]
            .1
            .iter()
            .all(|e| !e.on && e.piece.is_some_and(|(_, r)| r.is_none()))
    );
    let piece = s
        .content
        .gear
        .iter()
        .find(|g| s.content.finds("dirgewrought", g))
        .expect("a piece")
        .id
        .clone();
    s.keeper
        .save
        .progress
        .binders
        .entry("dirgewrought".to_owned())
        .or_default()
        .pieces
        .insert(piece, 1);
    let found = &collection(&s).pages[binder_idx];
    assert_eq!(found.seen, 1);
    let kept = found.lists[0]
        .1
        .iter()
        .find(|e| e.on)
        .expect("the found piece");
    assert!(kept.piece.is_some_and(|(_, r)| r.is_some()));
    assert!(kept.text.contains(&s.say(crate::text::Gear::Tempered)));
    assert_eq!(
        crate::view::entries(&s).len(),
        found.lists.iter().map(|(_, es)| es.len()).sum::<usize>()
    );
}
