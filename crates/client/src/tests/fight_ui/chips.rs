//! The chips on the cards: the tribute badge, the state mark, and the frame's paint.

use super::*;
use crate::fight::badge::{Mark, TributeChip};
use crate::fight::chain_mark::{self, At, ChainChips, Number};
use crate::fight::state_mark::{StateMark, mark};
use crate::fight::sync::{Look, Staged};
use crate::input::Hover;
use crate::look::theme;
use crate::motion::effects::Acts;
use presenter::{LinkMark, Spot};

/// Hovering a picked tribute turns its chip's count into a cross, and back.
#[test]
fn a_hovered_tribute_chip_swaps_its_count_for_a_cross() {
    let mut app = started_app();
    let t = Target::Field(Who::Player, Zone::Monster(0));
    let (count, cross) = {
        let w = app.world_mut();
        let card = w.spawn(Slot {
            area: Area::Field,
            n: 0,
            target: t,
        });
        let card = card.id();
        let chip = w.spawn((TributeChip, ChildOf(card))).id();
        let count = w
            .spawn((Mark::Count, Visibility::Inherited, ChildOf(chip)))
            .id();
        let cross = w
            .spawn((Mark::Cross, Visibility::Hidden, ChildOf(chip)))
            .id();
        (count, cross)
    };
    app.world_mut().resource_mut::<Hover>().0 = Some(t);
    app.update();
    let w = app.world();
    assert_eq!(w.get::<Visibility>(count), Some(&Visibility::Hidden));
    assert_eq!(w.get::<Visibility>(cross), Some(&Visibility::Inherited));
    app.world_mut().resource_mut::<Hover>().0 = None;
    app.update();
    let w = app.world();
    assert_eq!(w.get::<Visibility>(count), Some(&Visibility::Inherited));
    assert_eq!(w.get::<Visibility>(cross), Some(&Visibility::Hidden));
}

/// The state mark's chip shows the look's shape beside the card, lifted above its row.
#[test]
fn the_state_mark_shows_the_look() {
    let mut app = started_app();
    let (card, chip, icon) = {
        let w = app.world_mut();
        let card = w
            .spawn((
                Slot {
                    area: Area::Hand,
                    n: 0,
                    target: Target::Hand(0),
                },
                Look::default(),
                GlobalZIndex(5),
            ))
            .id();
        let chip = w
            .spawn((
                StateMark,
                Visibility::Hidden,
                BorderColor::all(theme::PANEL_EDGE),
                GlobalZIndex(0),
                ChildOf(card),
            ))
            .id();
        let icon = w
            .spawn((ImageNode::new(Handle::default()), ChildOf(chip)))
            .id();
        (card, chip, icon)
    };
    // No state in the look: the chip stays hidden.
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(chip),
        Some(&Visibility::Hidden)
    );
    // Selected: a check. Attack over glow: crossed swords.
    for look in [
        Look {
            selected: true,
            ..Look::default()
        },
        Look {
            attack: true,
            glow: true,
            ..Look::default()
        },
    ] {
        *app.world_mut().get_mut::<Look>(card).unwrap() = look;
        app.update();
        let (shape, color) = mark(&look).expect("a shape");
        assert_mark(&mut app, chip, icon, shape, color);
    }
    // Dimmed: hidden again.
    *app.world_mut().get_mut::<Look>(card).unwrap() = Look {
        dim: true,
        ..Look::default()
    };
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(chip),
        Some(&Visibility::Hidden)
    );
}

/// Every card's frame paints its look: act, selected, target, glow, focus, or its kind's color.
#[test]
fn the_card_frames_paint_the_look() {
    let mut app = started_app();
    app.world_mut().resource_mut::<Hover>().0 = None;
    let w = app.world_mut();
    let mut cards = Vec::new();
    {
        let mut q = w.query::<(
            &Slot,
            &Face,
            &Look,
            &BorderColor,
            &BackgroundColor,
            Option<&Staged>,
        )>();
        for (slot, face, look, border, back, staged) in q.iter(w) {
            cards.push((
                slot.target,
                face.0.kind,
                *look,
                staged.map(|s| s.0),
                *border,
                *back,
            ));
        }
    }
    assert!(!cards.is_empty());
    let acts = w.resource::<Acts>();
    let mut plain = None;
    for (target, kind, look, staged, border, back) in &cards {
        let (color, _) = if let Some(c) = staged.and_then(|id| acts.color(id)) {
            (c, true)
        } else if look.selected {
            (theme::selected(), true)
        } else if look.target {
            (theme::target(), true)
        } else if look.glow {
            (theme::GLOW, true)
        } else if look.focused {
            (theme::FOCUS, true)
        } else {
            if plain.is_none() {
                plain = Some(*target);
            }
            (
                theme::kind_color(*kind).with_alpha(if look.dim { 0.18 } else { 0.45 }),
                false,
            )
        };
        assert_eq!(border, &BorderColor::all(color), "{target:?}");
        let dim = look.dim && !look.focused;
        assert_eq!(
            back,
            &BackgroundColor(if dim { theme::CARD_DIM } else { theme::CARD }),
            "{target:?}"
        );
    }
    // Hovering a plain card lights its border without a glow, and undims its back.
    let Some(target) = plain else {
        panic!("no plain card on the board")
    };
    app.world_mut().resource_mut::<Hover>().0 = Some(target);
    app.update();
    let w = app.world_mut();
    let mut q = w.query::<(&Slot, &BorderColor, &BackgroundColor)>();
    let (border, back) = q
        .iter(w)
        .find(|(s, _, _)| s.target == target)
        .map(|(_, b, k)| (*b, *k))
        .expect("the card");
    assert_eq!(border, BorderColor::all(theme::TEXT), "{target:?}");
    assert_eq!(back, BackgroundColor(theme::CARD), "{target:?}");
}

/// A chain's numbers: one chip per link, two on the same card side by side, none once it is over.
#[test]
fn the_chain_numbers_its_links_where_their_cards_are() {
    let mut app = started_app();
    app.update();
    let link = |spot, negated| LinkMark {
        who: Who::Player,
        card: None,
        spot,
        negated,
    };
    let zone = Some(Spot::Monster(0));
    let chain = vec![link(zone, true), link(None, false), link(zone, false)];
    let groups = {
        let mut f = fight(&mut app);
        let stage = f.playback.stage_mut();
        stage.chain = chain;
        stage.resolving = true;
        chain_mark::marks(f.playback.stage(), f.layout)
    };
    let number = |number, now, cancelled| Number {
        number,
        now,
        cancelled,
    };
    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups[0].1,
        [number(1, false, true), number(3, true, false)]
    );
    assert_eq!(groups[1], (At::Power, vec![number(2, false, false)]));
    app.update();
    assert_eq!(count::<ChainChips>(&mut app), 2);
    fight(&mut app).playback.stage_mut().chain.clear();
    app.update();
    assert_eq!(count::<ChainChips>(&mut app), 0);
}

fn count<T: Component>(app: &mut App) -> usize {
    let w = app.world_mut();
    w.query::<&T>().iter(w).count()
}
