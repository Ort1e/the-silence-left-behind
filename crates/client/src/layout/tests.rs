use super::*;

const BOTH: [Layout; 2] = [Layout::Wide, Layout::Compact];

fn hits(a: Rect, b: Rect) -> bool {
    let i = a.intersect(b);
    i.width() > 0.0 && i.height() > 0.0
}

fn zones(l: Layout) -> Vec<Rect> {
    let mut out = Vec::new();
    for w in [Who::Player, Who::Enemy] {
        for i in 0..3 {
            out.push(l.zone(w, Zone::Monster(i), 3));
            out.push(l.zone(w, Zone::SpellTrap(i), 3));
        }
        out.push(l.zone(w, Zone::Field, 3));
    }
    out
}

#[test]
fn nothing_covers_the_zones() {
    for l in BOTH {
        let t = l.table();
        let mut over = vec![
            t.player_bar,
            t.phases,
            t.side_buttons,
            t.shelf,
            l.prompt_bar(),
            t.hand,
        ];
        // The drawer floats over the board while it is open; on a phone the preview too.
        if !l.compact() {
            over.push(t.preview);
        }
        over.extend(Pile::ALL.map(|p| l.pile(p)));
        over.extend([l.played(Who::Player, 0), l.played(Who::Enemy, 0)]);
        for z in zones(l) {
            for o in &over {
                assert!(!hits(z, *o), "{l:?}: {o:?} covers the zone {z:?}");
            }
        }
    }
}

/// The RunBar is drawn over the top of a fight: nothing of the board is under it.
#[test]
fn the_run_bar_covers_nothing() {
    use crate::layout::run_bar::{self, Action};
    for l in BOTH {
        let t = l.table();
        let mut bar = vec![run_bar::bar(l)];
        bar.extend(run_bar::infos(l, true).iter().map(|&i| run_bar::info(l, i)));
        bar.extend(
            Action::shown(l)
                .iter()
                .filter_map(|&a| run_bar::action(l, a)),
        );
        let mut under = zones(l);
        under.extend(Pile::ALL.map(|p| l.pile(p)));
        under.extend([
            t.phases,
            t.side_buttons,
            t.shelf,
            t.hand,
            t.player_bar,
            l.prompt_bar(),
        ]);
        under.extend([l.played(Who::Player, 0), l.played(Who::Enemy, 0)]);
        for b in &bar {
            for u in &under {
                assert!(!hits(*b, *u), "{l:?}: {b:?} covers {u:?}");
            }
        }
    }
}

#[test]
fn what_closes_an_open_pile_stays_free() {
    for l in BOTH {
        let t = l.table();
        for p in Pile::ALL {
            assert!(!hits(t.drawer, l.pile(p)), "{l:?} {p:?}");
        }
        assert!(!hits(t.drawer, t.side_buttons), "{l:?}");
        // The card pointed at in it is shown beside it.
        if !l.compact() {
            assert!(!hits(t.drawer, t.preview), "{l:?}");
        }
    }
}

#[test]
fn zones_rows_and_piles_are_apart() {
    for l in BOTH {
        let t = l.table();
        let z = zones(l);
        for (i, a) in z.iter().enumerate() {
            assert!(z[i + 1..].iter().all(|b| !hits(*a, *b)), "{l:?}");
        }
        let mut piles: Vec<Rect> = Pile::ALL.map(|p| l.pile(p)).to_vec();
        piles.extend([t.phases, t.side_buttons, t.shelf, l.prompt_bar()]);
        for (i, a) in piles.iter().enumerate() {
            assert!(piles[i + 1..].iter().all(|b| !hits(*a, *b)), "{l:?} {a:?}");
        }
        // The shelf, the drawer and the hand never meet: a shelf card is always free to drag.
        assert!(!hits(t.shelf, t.drawer) && !hits(t.shelf, t.hand));
        assert!(!hits(t.player_bar, t.hand), "{l:?}");
        // A drop on the field zone isn't one on the monsters.
        for w in [Who::Player, Who::Enemy] {
            assert!(!hits(l.row(w, Row::Monsters), l.row(w, Row::Field)));
        }
    }
}

#[test]
fn everything_is_on_the_screen() {
    for l in BOTH {
        let screen = Rect::from_corners(Vec2::ZERO, l.screen());
        let on = |r: Rect| screen.contains(r.min) && screen.contains(r.max);
        let mut all = zones(l);
        all.extend(Pile::ALL.map(|p| l.pile(p)));
        all.extend([l.preview(true), l.preview(false), l.answer_bar()]);
        all.extend(l.note_bar());
        for r in all {
            assert!(on(r), "{l:?}: {r:?}");
        }
        for n in 1..13 {
            assert!(on(l.picker_panel(n)), "{l:?}: picker of {n}");
        }
    }
}

#[test]
fn hand_and_shelf_stay_in_their_place() {
    for l in BOTH {
        let t = l.table();
        for n in 1..41 {
            for i in 0..n {
                let d = l.drawer(i, n);
                let inside = t.drawer.contains(d.min) && t.drawer.contains(d.max);
                assert!(inside, "{l:?} drawer {i}/{n}");
            }
        }
        for n in 1..15 {
            for i in 0..n {
                let (r, _) = l.hand(i, n);
                let inside = r.min.x >= t.hand.min.x && r.max.x <= t.hand.max.x;
                assert!(inside, "{l:?} {i}/{n}");
                let s = l.shelf(i, n);
                assert!(s.min.x >= t.shelf.min.x && s.max.x <= t.shelf.max.x + 0.01);
                assert!(s.max.y <= l.screen().y);
            }
        }
        for n in 1..15 {
            let panel = l.picker_panel(n);
            assert!((0..n).all(|i| panel.contains(l.picker(i, n).center())));
        }
    }
}

#[test]
fn a_phone_in_landscape_is_compact() {
    let phones = [
        (844.0, 390.0),
        (667.0, 375.0),
        (932.0, 430.0),
        (740.0, 320.0),
    ];
    for (w, h) in phones {
        assert_eq!(Layout::for_window(w, h), Layout::Compact, "{w}x{h}");
    }
    // Desktop windows, a tablet, and a phone held upright (the page asks to turn it).
    let others = [
        (1920.0, 1080.0),
        (1600.0, 900.0),
        (1024.0, 768.0),
        (390.0, 844.0),
    ];
    for (w, h) in others {
        assert_eq!(Layout::for_window(w, h), Layout::Wide, "{w}x{h}");
    }
    // About twice the wide layout's size on the same phone.
    let (wide, phone) = (Layout::Wide, Layout::Compact);
    assert!(phone.scale(844.0, 390.0) > 1.9 * wide.scale(844.0, 390.0));
}

/// The artwork is drawn whole: a card that is not 3:4 stretches it.
#[test]
fn wide_cards_are_three_by_four() {
    let t = Layout::Wide.table();
    let cards = [
        t.field_card,
        t.back_card,
        t.hand_card,
        t.pile_card,
        t.drawer_card,
        t.picker_card,
        t.preview.size(),
        Layout::Compact.table().preview.size(),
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
    for l in [Layout::Wide] {
        let t = l.table();
        for w in [Who::Player, Who::Enemy] {
            let mut cards: Vec<Rect> = (0..3)
                .map(|i| turned(l.sideways(l.zone(w, Zone::Monster(i), 3)), side))
                .collect();
            for a in &cards {
                assert_eq!(a.size(), t.field_card.yx(), "{l:?} shrunk");
            }
            // A field spell stands upright.
            cards.push(l.zone(w, Zone::Field, 3));
            for (i, a) in cards.iter().enumerate() {
                assert!(cards[i + 1..].iter().all(|b| !hits(*a, *b)), "{l:?} {a:?}");
                assert!(!hits(*a, l.prompt_bar()), "{l:?} {a:?}");
                for o in [t.preview, t.phases, t.side_buttons] {
                    assert!(!hits(*a, o), "{l:?} {a:?} covers {o:?}");
                }
                for p in Pile::ALL {
                    assert!(!hits(*a, l.pile(p)), "{l:?} {a:?} covers {p:?}");
                }
            }
        }
    }
}

/// The buttons of the parts together.
mod buttons {
    use super::*;
    use crate::layout::confirm_dialog::{self, Answer};
    use crate::layout::{action_bar, pager, run_bar, sizes};

    /// Everything a finger can hit on the phone frame.
    fn clickable(l: Layout) -> Vec<Rect> {
        let mut out: Vec<Rect> = run_bar::Action::shown(l)
            .iter()
            .filter_map(|&a| run_bar::action(l, a))
            .collect();
        out.extend([action_bar::back(l), action_bar::main(l)]);
        out.extend([pager::older(l), pager::newer(l)]);
        out.extend([Answer::Cancel, Answer::Action].map(|a| confirm_dialog::button(l, a)));
        out
    }

    #[test]
    fn a_finger_hits_every_button_on_the_phone() {
        for r in clickable(Layout::Compact) {
            assert!(
                r.width() >= sizes::TOUCH_MIN && r.height() >= sizes::TOUCH_MIN,
                "{r:?}"
            );
        }
    }

    #[test]
    fn every_part_is_on_the_screen() {
        for l in [Layout::Wide, Layout::Compact] {
            let screen = Rect::from_corners(bevy::math::Vec2::ZERO, l.screen());
            for r in clickable(l) {
                assert!(
                    screen.contains(r.min) && screen.contains(r.max),
                    "{l:?} {r:?}"
                );
            }
        }
    }
}
