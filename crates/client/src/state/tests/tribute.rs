//! A summon that takes tributes or materials waits for "Confirm" after its last pick.

use super::{each_decision, sources, state, targets};
use crate::state::*;
use crate::target::Key;
use presenter::Item;
use presenter::Selection;
use presenter::Verb;

/// The picks that complete a tribute summon from `t`, if it has some.
fn tribute_picks(f: &Fight, t: Target) -> Option<Vec<Item>> {
    let mut s = f.picking.selection().cloned()?;
    let _ = s.pick(t.item(f.session.bout.table())?);
    if s.verbs().contains(&Verb::Summon) {
        let _ = s.choose(Verb::Summon);
    }
    while s.complete().is_none() {
        let next = *s.next_picks().first()?;
        let _ = s.pick(next);
    }
    (s.holds_back() && s.confirmable().is_some()).then(|| s.picks().to_vec())
}

#[test]
fn the_last_tribute_does_not_play_the_summon() {
    let (mut by_button, mut by_enter, mut undone) = (0, 0, 0);
    each_decision(|f| {
        if f.game().is_some_and(|g| g.prompt().is_some()) {
            return;
        }
        let before = state(f);
        for t in sources(f) {
            let Some(picks) = tribute_picks(f, t) else {
                continue;
            };
            let click_all = |f: &mut Fight| {
                f.click(t);
                if f.picking.asking() {
                    f.click(Target::Verb(Verb::Summon));
                }
                for &p in &picks {
                    let at = targets(f, p).first().copied().expect("a target");
                    f.click(at);
                }
            };
            click_all(f);
            assert!(state(f) == before, "{t:?}: the last pick plays it");
            assert!(
                f.picking
                    .selection()
                    .and_then(Selection::confirmable)
                    .is_some(),
                "{t:?}: Confirm is offered"
            );
            f.cancel();
            assert!(
                state(f) == before && f.picking.selection().is_some_and(|s| s.picks().is_empty())
            );
            undone += 1;
            click_all(f);
            if by_button <= by_enter {
                f.confirm();
                by_button += 1;
            } else {
                f.key(Key::Enter);
                by_enter += 1;
            }
            assert!(state(f) != before, "{t:?}: Confirm plays it");
            return;
        }
    });
    assert!(
        by_button > 0 && by_enter > 0 && undone > 0,
        "{by_button} {by_enter} {undone}"
    );
}

#[test]
fn tribute_picks_are_numbered_in_order() {
    let mut numbered = 0;
    each_decision(|f| {
        if f.game().is_some_and(|g| g.prompt().is_some()) {
            return;
        }
        for t in sources(f) {
            let Some(picks) = tribute_picks(f, t) else {
                continue;
            };
            let n = picks.len();
            if n < 2 {
                continue;
            }
            f.click(t);
            if f.picking.asking() {
                f.click(Target::Verb(Verb::Summon));
            }
            let mut ats = Vec::new();
            for (i, &p) in picks.iter().enumerate() {
                let at = targets(f, p).first().copied().expect("a target");
                assert!(
                    f.tribute_order(at).is_none(),
                    "{at:?}: numbered before its pick"
                );
                f.click(at);
                assert_eq!(f.tribute_order(at), Some((i + 1, n)), "{at:?}");
                ats.push(at);
            }
            assert!(
                f.picking.selection().is_some_and(|s| !s.picks().is_empty()),
                "the picks are still held back"
            );
            f.cancel();
            assert!(ats.iter().all(|&at| f.tribute_order(at).is_none()));
            numbered += 1;
            return;
        }
    });
    assert!(numbered > 0, "no tribute summon with two picks");
}
