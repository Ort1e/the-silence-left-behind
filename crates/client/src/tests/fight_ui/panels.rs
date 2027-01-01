//! The bars and panels around the cards: the phases, the piles, the question bar, the preview.

use super::super::kit;
use super::super::pad::laid_out_in;
use super::*;
use crate::fight::hud::PreviewBar;
use crate::fight::hud::{PanelCard, preview_text};
use crate::fight::piles::{self, Count};
use crate::fight::prompt::Panel;
use crate::input::Hover;
use crate::target::Key;
use crate::target::Pile;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use duel_core::CardId;
use presenter::text::Hud;

/// The phase pills: one lit, in the color of whose turn it is, labelled in the session's words.
#[test]
fn the_phase_pills_light_the_current_phase() {
    let mut app = started_app();
    assert_pills(&mut app);
    // Into the enemy's turn: the lit pill takes the enemy's color.
    fight(&mut app).click(Target::EndTurn);
    app.update();
    let mut enemy = false;
    for _ in 0..200 {
        let mut f = fight(&mut app);
        if f.playback.stage().turn == Some(Who::Enemy) {
            enemy = true;
            break;
        }
        if f.session.bout.busy() {
            f.click(Target::Next);
        }
        app.update();
    }
    assert!(enemy, "the enemy never took its turn");
    assert_pills(&mut app);
}

/// Every pile's chip shows its name and how many cards are in it, and every pile can be clicked.
#[test]
fn every_pile_chip_shows_its_name_and_count() {
    let mut app = started_app();
    let labels = {
        let f = fight(&mut app);
        let stage = f.playback.stage();
        Pile::ALL
            .iter()
            .map(|&p| {
                let name = f.session.say(Hud::pile_count(p.name()));
                let n = stage.pile(p);
                (p, f.session.say(Hud::PileCount { name, n }), n)
            })
            .collect::<Vec<_>>()
    };
    let clickable = kit::targets(&mut app);
    for (p, _, _) in &labels {
        assert!(clickable.contains(&Target::Pile(*p)), "{p:?}");
    }
    let w = app.world_mut();
    let mut q = w.query::<(&Count, &Text)>();
    let mut shown: Vec<(Pile, String)> = Vec::new();
    for (Count(p), t) in q.iter(w) {
        shown.push((*p, t.0.clone()));
    }
    assert_eq!(shown.len(), Pile::ALL.len());
    for (p, label, n) in &labels {
        let found = shown.iter().find(|(q, _)| q == p).map(|(_, t)| t);
        assert_eq!(found, Some(label), "{p:?}");
        assert!(label.contains(&n.to_string()), "{p:?}: {label}");
    }
}

/// Clicking a pile opens its drawer of cards; clicking it again closes the drawer.
#[test]
fn clicking_a_pile_opens_and_closes_its_drawer() {
    let mut app = started_app();
    let p = Pile::Deck;
    assert!(!drawer_shown(&mut app));
    fight(&mut app).click(Target::Pile(p));
    app.update();
    assert!(drawer_shown(&mut app));
    assert_eq!(fight(&mut app).session.nav.drawer(), Some(p));
    // The drawer's cards are wanted on screen, in order, with their copy counts.
    let f = fight(&mut app);
    let cards = f.drawer_cards(p);
    let wants = piles::wanted(&f);
    assert_eq!(wants.len(), cards.len());
    for (i, (w, (c, copies))) in wants.iter().zip(cards).enumerate() {
        assert_eq!(w.slot.area, Area::Drawer);
        assert_eq!(w.slot.n, i);
        assert_eq!(w.slot.target, Fight::drawer_target(p, c));
        assert_eq!(w.view.copies, copies);
    }
    fight(&mut app).click(Target::Pile(p));
    app.update();
    assert!(!drawer_shown(&mut app));
    assert!(fight(&mut app).session.nav.drawer().is_none());
}

/// The question bar shows the fight's prompt, and the verb buttons appear over a held card.
#[test]
fn the_prompt_bar_follows_the_prompt_and_the_held_card() {
    let mut app = started_app();
    let assert_prompt_shown = |app: &mut App| {
        let p = fight(app).prompt();
        if p.text.is_empty() {
            return;
        }
        let shown = panel_texts(app, Panel::Bar);
        assert!(
            shown.contains(&p.text) || panel_texts(app, Panel::Note).contains(&p.text),
            "{}",
            p.text
        );
    };
    assert_prompt_shown(&mut app);
    // Hold a playable card: the prompt changes and the verbs appear over it.
    let t = {
        let mut guard = 0;
        while fight(&mut app).session.bout.busy() {
            guard += 1;
            assert!(guard < 100, "the bout never ends");
            fight(&mut app).click(Target::Next);
            app.update();
        }
        let f = fight(&mut app);
        let item = f
            .next_picks()
            .into_iter()
            .find(|i| matches!(i, Item::Hand(_)))
            .expect("a playable card");
        targets(&f, item)[0]
    };
    fight(&mut app).click(t);
    app.update();
    let (held, verbs) = {
        let f = fight(&mut app);
        (f.picking.held(), !f.held_buttons().is_empty())
    };
    assert_eq!(held, Some(t));
    assert_eq!(panel_shown(&mut app, Panel::Verbs), verbs);
    assert_prompt_shown(&mut app);
}

/// The card drawn at the top of the panel.
fn panel_card(app: &mut App) -> Option<CardId> {
    let w = app.world_mut();
    let mut q = w.query::<&PanelCard>();
    q.iter(w).next().and_then(|c| c.0)
}

/// The preview panel shows the pointed card's text, stays when the pointer leaves, and Esc closes it.
#[test]
fn the_preview_panel_follows_the_pointer() {
    let mut app = started_app();
    let t = Target::Hand(0);
    let told = preview_text(&fight(&mut app), t).expect("the hand card is told");
    let first = fight(&mut app).card_at(t);
    app.world_mut().resource_mut::<Hover>().0 = Some(t);
    app.update();
    let (vis, texts) = preview_state(&mut app);
    assert_eq!(vis, Visibility::Inherited);
    assert_eq!(panel_card(&mut app), first, "{}", told.name);
    if !told.body.is_empty() {
        assert!(texts.contains(&told.body));
    }
    if let Some(flavor) = &told.flavor {
        assert!(texts.contains(flavor));
    }
    app.world_mut().resource_mut::<Hover>().0 = None;
    app.update();
    let (vis, _) = preview_state(&mut app);
    assert_eq!(vis, Visibility::Inherited);
    assert_eq!(panel_card(&mut app), first, "{}", told.name);
    // Pointing at a button keeps it too; another card takes its place.
    app.world_mut().resource_mut::<Hover>().0 = Some(Target::EndTurn);
    app.update();
    assert_eq!(panel_card(&mut app), first);
    let other = Target::Hand(1);
    let second = fight(&mut app).card_at(other);
    app.world_mut().resource_mut::<Hover>().0 = Some(other);
    app.update();
    app.world_mut().resource_mut::<Hover>().0 = None;
    app.update();
    assert_eq!(panel_card(&mut app), second);
    fight(&mut app).key(Key::Cancel);
    app.update();
    assert_eq!(preview_state(&mut app).0, Visibility::Hidden);
}

/// The kept panel goes when another card takes its card's place.
#[test]
fn the_kept_panel_goes_with_its_card() {
    let mut app = started_app();
    let first = fight(&mut app).card_at(Target::Hand(0));
    assert!(first.is_some(), "a card in hand");
    app.world_mut().resource_mut::<Hover>().0 = Some(Target::Hand(0));
    app.update();
    app.world_mut().resource_mut::<Hover>().0 = None;
    fight(&mut app).picking.keep(Target::Hand(0), None);
    app.update();
    assert_eq!(preview_state(&mut app).0, Visibility::Hidden);
}

/// The tray shows only when a pile has a card to play, and is named after the pile.
#[test]
fn the_tray_names_the_piles_of_its_cards() {
    let mut app = started_app();
    let w = app.world_mut();
    let mut q = w.query_filtered::<Entity, With<piles::Tray>>();
    let shelf = fight(&mut app).shelf();
    assert_eq!(
        piles::tray_piles(&fight(&mut app)).is_empty(),
        shelf.is_empty()
    );
    let w = app.world_mut();
    assert_eq!(q.iter(w).count(), usize::from(!shelf.is_empty()));
}

/// A text longer than the panel keeps its size and scrolls with the wheel, wherever the pointer is.
#[test]
fn a_long_card_text_scrolls_with_the_wheel() {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    let (mut app, _) = laid_out_in(Fight::new(c.clone(), start, true).instant(), (1920, 1080));
    app.world_mut().resource_mut::<Hover>().0 = Some(Target::Hand(0));
    app.update();
    // A low panel stands for a long card.
    let panel = {
        let w = app.world_mut();
        let mut q = w.query_filtered::<(Entity, &mut Node), With<Preview>>();
        let (e, mut node) = q.single_mut(w).expect("one preview panel");
        node.height = px(80.0);
        e
    };
    for _ in 0..3 {
        app.update();
    }
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: -1.0,
        window: Entity::PLACEHOLDER,
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    for _ in 0..2 {
        app.update();
    }
    let w = app.world_mut();
    let at = w.get::<ScrollPosition>(panel).expect("it scrolls").y;
    assert!(at > 0.0, "the wheel moved nothing");
    let mut bars = w.query_filtered::<&Visibility, With<PreviewBar>>();
    assert_eq!(*bars.single(w).expect("one bar"), Visibility::Inherited);
}
