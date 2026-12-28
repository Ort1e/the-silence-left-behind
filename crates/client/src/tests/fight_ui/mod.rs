//! The fight's UI pieces, checked on screen: the cards the screen wants, the bars and chips that
//! follow the fight, in a headless app (no window, no GPU).

mod chips;
mod panels;
mod wanted;

use super::*;
use crate::fight::hud::Preview;
use crate::fight::phases::Pill;
use crate::fight::piles::DrawerPanel;
use crate::fight::prompt::Panel;
use crate::look::icons::Icons;
use crate::look::theme;
use presenter::text::Hud;
use presenter::{Icon, Phase};

/// A fight as it starts, for the pure `wanted` questions.
fn started_fight() -> Fight {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    Fight::new(c.clone(), start, true).instant()
}

/// A headless app on that fight.
fn started_app() -> App {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    app(Fight::new(c.clone(), start, true).instant())
}

fn assert_pills(app: &mut App) {
    let (phase, turn, labels) = {
        let f = fight(app);
        let stage = f.playback.stage();
        let labels = [
            (Phase::Start, f.session.say(Hud::PhaseStart)),
            (Phase::Main, f.session.say(Hud::PhaseMain)),
            (Phase::Battle, f.session.say(Hud::PhaseBattle)),
        ];
        (stage.phase, stage.turn, labels)
    };
    let side = match turn {
        Some(Who::Enemy) => theme::ENEMY,
        _ => theme::player(),
    };
    let w = app.world_mut();
    let mut texts = std::collections::HashMap::new();
    {
        let mut q = w.query::<(Entity, &Text)>();
        for (e, t) in q.iter(w) {
            texts.insert(e, t.0.clone());
        }
    }
    let mut q = w.query::<(&Pill, &BackgroundColor, &BorderColor, &Children)>();
    let (mut pills, mut lit) = (0, 0);
    for (pill, bg, edge, kids) in q.iter(w) {
        pills += 1;
        let on = phase == Some(pill.0);
        lit += usize::from(on);
        assert_eq!(
            bg.0,
            if on {
                side.with_alpha(0.55)
            } else {
                theme::PANEL
            },
            "{:?}",
            pill.0
        );
        assert_eq!(
            *edge,
            BorderColor::all(if on { side } else { theme::PANEL_EDGE }),
            "{:?}",
            pill.0
        );
        let want = &labels
            .iter()
            .find(|(p, _)| *p == pill.0)
            .expect("a phase")
            .1;
        assert!(
            kids.iter().any(|k| texts.get(&k) == Some(want)),
            "{:?}: {want}",
            pill.0
        );
    }
    assert_eq!(pills, 3);
    assert_eq!(lit, usize::from(phase.is_some()));
}

fn drawer_shown(app: &mut App) -> bool {
    let w = app.world_mut();
    let mut q = w.query_filtered::<Entity, With<DrawerPanel>>();
    q.iter(w).next().is_some()
}

fn panel_shown(app: &mut App, which: Panel) -> bool {
    let w = app.world_mut();
    let mut q = w.query::<&Panel>();
    q.iter(w).any(|p| *p == which)
}

fn panel_texts(app: &mut App, which: Panel) -> Vec<String> {
    let w = app.world_mut();
    let mut roots = Vec::new();
    {
        let mut q = w.query::<(Entity, &Panel)>();
        for (e, p) in q.iter(w) {
            if *p == which {
                roots.push(e);
            }
        }
    }
    let mut out = Vec::new();
    for r in roots {
        texts_under(w, r, &mut out);
    }
    out
}

fn texts_under(w: &World, e: Entity, out: &mut Vec<String>) {
    if w.get::<Text>(e).is_some() {
        out.push(crate::tests::kit::whole(w, e));
    }
    if let Some(kids) = w.get::<Children>(e) {
        for k in kids.iter() {
            texts_under(w, k, out);
        }
    }
}

fn assert_mark(app: &mut App, chip: Entity, icon: Entity, shape: Icon, color: Color) {
    let w = app.world();
    assert_eq!(w.get::<Visibility>(chip), Some(&Visibility::Inherited));
    assert_eq!(w.get::<BorderColor>(chip), Some(&BorderColor::all(color)));
    // Lifted above the card (its z + the mark's lift).
    assert_eq!(w.get::<GlobalZIndex>(chip).map(|z| z.0), Some(5 + 20));
    let image = w.get::<ImageNode>(icon).expect("the icon");
    assert_eq!(image.image, w.resource::<Icons>().get(shape));
    assert_eq!(image.color, color);
}

fn preview_state(app: &mut App) -> (Visibility, Vec<String>) {
    let w = app.world_mut();
    let (vis, kids) = {
        let mut q = w.query_filtered::<(&Visibility, &Children), With<Preview>>();
        let (vis, kids) = q.single(w).expect("one preview panel");
        (*vis, kids.iter().collect::<Vec<_>>())
    };
    let mut texts = Vec::new();
    for k in kids {
        texts_under(w, k, &mut texts);
    }
    (vis, texts)
}
