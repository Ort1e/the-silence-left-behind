//! The cards the screen wants, asked without a screen: the pure `wanted` questions.

use super::*;
use crate::fight::hud::preview_text;
use crate::fight::{board, hand, piles, sync};

/// The hand's fan: one card each, in order, rising in z.
#[test]
fn the_hand_wants_every_card_in_fan_order() {
    let f = started_fight();
    let hand = &f.playback.stage().player.hand;
    let wants = hand::wanted(&f);
    assert_eq!(wants.len(), hand.len());
    for (i, (w, c)) in wants.iter().zip(hand.iter()).enumerate() {
        assert_eq!(w.slot.area, Area::Hand);
        assert_eq!(w.slot.target, Target::Hand(i));
        assert_eq!(w.home.z, 10 + i as i32);
        assert_eq!(w.staged, Some((c.id, c.born)));
        assert_eq!(w.view, c.view);
    }
}

/// The board wants a card for every full zone and every played card, and nothing else.
#[test]
fn the_board_wants_only_full_zones_and_played_cards() {
    let f = started_fight();
    let stage = f.playback.stage();
    let wants = board::wanted(&f);
    let mut expected = 0;
    for who in [Who::Enemy, Who::Player] {
        let side = stage.side(who);
        expected += side.monsters.iter().filter(|c| c.is_some()).count();
        expected += side.spell_traps.iter().filter(|c| c.is_some()).count();
        expected += usize::from(side.field_spell.is_some());
        expected += side.played.len();
    }
    assert_eq!(wants.len(), expected);
    let mut seen: Vec<Target> = Vec::new();
    for w in &wants {
        assert!(
            !seen.contains(&w.slot.target),
            "duplicate {:?}",
            w.slot.target
        );
        seen.push(w.slot.target);
        match w.slot.area {
            Area::Field => {
                let Target::Field(who, zone) = w.slot.target else {
                    panic!("{:?}", w.slot.target)
                };
                let side = stage.side(who);
                let full = match zone {
                    Zone::Monster(i) => side.monsters.get(i).is_some_and(Option::is_some),
                    Zone::SpellTrap(i) => side.spell_traps.get(i).is_some_and(Option::is_some),
                    Zone::Field => side.field_spell.is_some(),
                };
                assert!(full, "{:?} is empty", w.slot.target);
            }
            Area::Played => {
                let (id, _) = w.staged.expect("a staged card");
                assert_eq!(w.stays, stage.is_held(id));
            }
            a => panic!("unexpected area {a:?}"),
        }
    }
}

/// The screen's cards are exactly the board's, the hand's and the piles'.
#[test]
fn the_sync_wants_the_union_of_the_areas() {
    let f = started_fight();
    let (b, h, p) = (board::wanted(&f), hand::wanted(&f), piles::wanted(&f));
    let all = sync::wanted(&f);
    assert_eq!(all.len(), b.len() + h.len() + p.len());
    for w in b.iter().chain(&h).chain(&p) {
        assert!(all.contains(w), "{w:?} is missing");
    }
}

/// What the preview tells: a card's words, a face-down card's hint, nothing for a button.
#[test]
fn the_preview_text_reads_cards_and_hints() {
    let f = started_fight();
    let told = preview_text(&f, Target::Hand(0)).expect("the hand card is told");
    assert!(!told.name.is_empty() && !told.kind.is_empty());
    assert!(preview_text(&f, Target::EndTurn).is_none());
    let stage = f.playback.stage();
    for who in [Who::Enemy, Who::Player] {
        for (i, c) in stage.side(who).monsters.iter().enumerate() {
            if c.is_none() {
                continue;
            }
            let t = Target::Field(who, Zone::Monster(i));
            if f.card_at(t).is_some() {
                continue;
            }
            // Face down: only the hint, no type line, no rarity, no flavor.
            let told = preview_text(&f, t).expect("the hint is told");
            assert!(told.kind.is_empty() && told.rarity.is_none() && told.flavor.is_none());
        }
    }
}
