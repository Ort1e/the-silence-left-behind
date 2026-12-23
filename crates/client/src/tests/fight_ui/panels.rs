//! The bars and panels around the cards: the phases, the piles, the question bar, the preview.

use super::super::kit;
use super::*;
use crate::fight::hud::preview_text;
use crate::fight::piles::{self, Count};
use crate::fight::prompt::Panel;
use crate::input::Hover;
use crate::target::Pile;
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
    let touch = kit::targets(&mut app);
    for (p, _, _) in &labels {
        assert!(touch.contains(&Target::Pile(*p)), "{p:?}");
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
    assert_eq!(fight(&mut app).nav.drawer(), Some(p));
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
    assert!(fight(&mut app).nav.drawer().is_none());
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

/// The preview panel shows the pointed card's text, and hides when the pointer leaves.
#[test]
fn the_preview_panel_follows_the_pointer() {
    let mut app = started_app();
    let t = Target::Hand(0);
    let told = preview_text(&fight(&mut app), t).expect("the hand card is told");
    app.world_mut().resource_mut::<Hover>().0 = Some(t);
    app.update();
    let (vis, texts) = preview_state(&mut app);
    assert_eq!(vis, Visibility::Inherited);
    assert!(texts.contains(&told.name), "{}", told.name);
    if !told.body.is_empty() {
        assert!(texts.contains(&told.body));
    }
    if let Some(flavor) = &told.flavor {
        assert!(texts.contains(flavor));
    }
    app.world_mut().resource_mut::<Hover>().0 = None;
    app.update();
    let (vis, _) = preview_state(&mut app);
    assert_eq!(vis, Visibility::Hidden);
}
