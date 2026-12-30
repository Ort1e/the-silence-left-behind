use super::*;
use crate::layout;

fn hits(a: Rect, b: Rect) -> bool {
    let i = a.intersect(b);
    i.width() > 0.0 && i.height() > 0.0
}

fn zones() -> Vec<Rect> {
    let mut out = Vec::new();
    for w in [Who::Player, Who::Enemy] {
        for i in 0..3 {
            out.push(layout::zone(w, Zone::Monster(i), 3));
            out.push(layout::zone(w, Zone::SpellTrap(i), 3));
        }
        out.push(layout::zone(w, Zone::Field, 3));
    }
    out
}

#[test]
fn nothing_covers_the_zones() {
    let t = layout::TABLE;
    let mut over = vec![
        t.player_bar,
        t.phases,
        t.side_buttons,
        t.shelf,
        layout::prompt_bar(),
        t.hand,
    ];
    // The drawer floats over the board while it is open.
    over.push(t.preview);
    over.extend(Pile::ALL.map(layout::pile));
    for z in zones() {
        for o in &over {
            assert!(!hits(z, *o), "{o:?} covers the zone {z:?}");
        }
    }
}

/// The RunBar is drawn over the top of a fight: nothing of the board is under it.
#[test]
fn the_run_bar_covers_nothing() {
    use crate::layout::run_bar::{self, Action};
    let t = layout::TABLE;
    let mut bar = vec![run_bar::bar()];
    bar.extend(run_bar::infos(true).iter().map(|&i| run_bar::info(i)));
    bar.extend(
        Action::shown(true)
            .iter()
            .filter_map(|&a| run_bar::action(a)),
    );
    let mut under = zones();
    under.extend(Pile::ALL.map(layout::pile));
    under.extend([
        t.phases,
        t.side_buttons,
        t.shelf,
        t.hand,
        t.player_bar,
        layout::prompt_bar(),
    ]);
    for b in &bar {
        for u in &under {
            assert!(!hits(*b, *u), "{b:?} covers {u:?}");
        }
    }
}

#[test]
fn what_closes_an_open_pile_stays_free() {
    let t = layout::TABLE;
    for p in Pile::ALL {
        assert!(!hits(t.drawer, layout::pile(p)), "{p:?}");
    }
    assert!(!hits(t.drawer, t.side_buttons),);
    // The card pointed at in it is shown beside it.
    assert!(!hits(t.drawer, t.preview),);
}

#[test]
fn zones_rows_and_piles_are_apart() {
    let t = layout::TABLE;
    let z = zones();
    for (i, a) in z.iter().enumerate() {
        assert!(z[i + 1..].iter().all(|b| !hits(*a, *b)),);
    }
    let mut piles: Vec<Rect> = Pile::ALL.map(layout::pile).to_vec();
    piles.extend([
        t.phases,
        t.side_buttons,
        layout::tray(),
        layout::prompt_bar(),
    ]);
    for (i, a) in piles.iter().enumerate() {
        assert!(piles[i + 1..].iter().all(|b| !hits(*a, *b)), "{a:?}");
    }
    // The shelf, the drawer and the hand never meet: a shelf card is always free to drag.
    assert!(!hits(t.shelf, t.drawer) && !hits(layout::tray(), t.hand));
    // The tray stands clear of the hand: its cards are not held ones.
    assert!(layout::tray().min.x - t.hand.max.x >= 50.0,);
    assert!(!hits(t.player_bar, t.hand),);
    // A drop on the field zone isn't one on the monsters.
    for w in [Who::Player, Who::Enemy] {
        assert!(!hits(
            layout::row(w, Row::Monsters),
            layout::row(w, Row::Field)
        ));
    }
}

#[test]
fn everything_is_on_the_screen() {
    let screen = Rect::from_corners(Vec2::ZERO, layout::TABLE.screen);
    let on = |r: Rect| screen.contains(r.min) && screen.contains(r.max);
    let mut all = zones();
    all.extend(Pile::ALL.map(layout::pile));
    all.extend([layout::TABLE.preview, layout::answer_bar()]);
    all.push(layout::note_bar());
    for r in all {
        assert!(on(r), "{r:?}");
    }
    for n in 1..13 {
        assert!(on(layout::picker_panel(n)), "picker of {n}");
    }
}

/// The words of a question are beside the board: they hide nothing that is played with.
#[test]
fn the_note_panel_covers_nothing() {
    let note = layout::note_bar();
    let t = layout::TABLE;
    let mut others = zones();
    others.extend(Pile::ALL.map(layout::pile));
    others.extend([t.phases, t.side_buttons, t.preview, t.player_bar]);
    others.extend([layout::tray(), layout::prompt_bar(), layout::answer_bar()]);
    for r in others {
        assert!(!hits(note, r), "{r:?}");
    }
}

#[test]
fn hand_and_shelf_stay_in_their_place() {
    let t = layout::TABLE;
    for n in 1..41 {
        for i in 0..n {
            let d = layout::drawer(i, n);
            let inside = t.drawer.contains(d.min) && t.drawer.contains(d.max);
            assert!(inside, "drawer {i}/{n}");
        }
    }
    for n in 1..15 {
        for i in 0..n {
            let (r, _) = layout::hand(i, n);
            let inside = r.min.x >= t.hand.min.x && r.max.x <= t.hand.max.x;
            assert!(inside, "{i}/{n}");
            let s = layout::shelf(i, n);
            assert!(s.min.x >= t.shelf.min.x && s.max.x <= t.shelf.max.x + 0.01);
            // Like the hand, it stands below the edge and rises when pointed.
            assert!(s.min.y < layout::TABLE.screen.y && s.min.y >= t.hand.min.y);
        }
    }
    for n in 1..15 {
        let panel = layout::picker_panel(n);
        assert!((0..n).all(|i| panel.contains(layout::picker(i, n).center())));
    }
}

/// The artwork is drawn whole: a card that is not 3:4 stretches it.
#[test]
fn wide_cards_are_three_by_four() {
    let t = layout::TABLE;
    let cards = [
        t.field_card,
        t.back_card,
        t.hand_card,
        t.pile_card,
        t.drawer_card,
        t.picker_card,
        layout::preview_card().size(),
        layout::preview_card().size(),
    ];
    for c in cards {
        assert!((c.x / c.y - 0.75).abs() < 0.005, "{c:?} is not 3:4");
    }
}

/// A monster in defense is turned sideways (wide only, `card::turn`) at full size: it spills over its
/// zone's outline, as on a real mat, but meets no other card nor the question bar.
#[test]
fn a_defending_monster_is_full_size() {
    let side = -std::f32::consts::FRAC_PI_2;
    let t = layout::TABLE;
    for w in [Who::Player, Who::Enemy] {
        let mut cards: Vec<Rect> = (0..3)
            .map(|i| turned(layout::sideways(layout::zone(w, Zone::Monster(i), 3)), side))
            .collect();
        for a in &cards {
            assert_eq!(a.size(), t.field_card.yx(), "shrunk");
        }
        // A field spell stands upright.
        cards.push(layout::zone(w, Zone::Field, 3));
        for (i, a) in cards.iter().enumerate() {
            assert!(cards[i + 1..].iter().all(|b| !hits(*a, *b)), "{a:?}");
            assert!(!hits(*a, layout::prompt_bar()), "{a:?}");
            for o in [t.preview, t.phases, t.side_buttons] {
                assert!(!hits(*a, o), "{a:?} covers {o:?}");
            }
            for p in Pile::ALL {
                assert!(!hits(*a, layout::pile(p)), "{a:?} covers {p:?}");
            }
        }
    }
}
