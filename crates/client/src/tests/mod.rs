//! Headless fights through the screen: no window, no GPU.

use crate::fight::sync::{Area, Face, Slot};
use crate::input::{Clickable, Draggable};
use crate::state::{Fight, Start};
use crate::target::{Go, OverGo, Pile, Row, Target};
use crate::{FightScreen, Playing};
use bevy::input::InputPlugin;
use bevy::prelude::*;
use duel_core::Zone;
pub use duel_core::test_support::test_content;
use duel_core::{Content, PlayerAction, Setup, Who};
use presenter::intent::Button;
use presenter::view::CardKind;
use presenter::view::{CardView, SideView};
use presenter::{Intent, Item, Verb};

mod animation;
mod boss;
mod challenge;
mod classes;
mod collection;
mod console;
mod controls;
mod deck;
mod event;
mod every_screen;
mod fight_ui;
mod flavor;
mod font;
mod frame;
mod french;
mod guide;
mod help;
mod inventory;
mod journal;
mod kit;
mod map;
mod menu;
mod notes;
mod options;
mod pad;
mod phone;
mod pointer;
mod probe;
mod rarity;
mod relics;
mod report;
mod run_menu;
mod screen_fight;
mod screens;
mod terms;
mod touch;
mod tutorial;
mod window;

/// A fight of the first class against `enemy`; `rich`: with reward cards and powers in.
pub fn start(c: &Content, enemy: &str, seed: u64, rich: bool) -> Start {
    start_as(c, 0, enemy, seed, rich)
}

/// A fight of the class at `class` against `enemy`; `rich`: with reward cards and powers in, more kinds of actions than
/// the starter.
pub fn start_as(c: &Content, class: usize, enemy: &str, seed: u64, rich: bool) -> Start {
    let a = &c.archetypes[class];
    let mut setup = Setup::default();
    if rich {
        let rewards = presenter::view::reward_cards(c, &a.id).into_iter();
        setup.add = rewards.map(|r| r.id).take(8).collect();
        setup.powers = a.powers.iter().take(3).map(|p| p.id.clone()).collect();
    }
    Start {
        seed,
        archetype: Some(a.id.clone()),
        enemy: Some(enemy.to_owned()),
        setup,
    }
}

pub fn app(mut fight: Fight) -> App {
    // Mirror Bot plays beside every run: weak here, so tests stay quick.
    fight.session.mirror.set_limits(challenge::small());
    // The tutorial is offered once: tests that are not about it start as a player who has seen it.
    fight.session.keeper.save.progress.tutorial_done = true;
    // The analytics prompt is one-time: tests that are not about it start as a player who declined.
    fight
        .session
        .set_analytics(presenter::save::AnalyticsConsent::Declined);
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::image::ImagePlugin::default(),
        InputPlugin,
    ))
    .insert_resource(Playing(fight))
    // A frame lasts 1/60 s whatever the machine does, so animations take the same frames in every run.
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_micros(16_667),
    ))
    .add_plugins(FightScreen);
    on_this_thread(&mut app);
    app.update();
    app
}

/// Every test app with `FightScreen` goes through this, before its first frame: its systems run on the
/// test's thread, where the display options (`look::flags`) are, and it starts from the wide layout.
fn on_this_thread(app: &mut App) {
    for (_, schedule) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
    }
    // A new fight is wide and only tells of a change: an earlier app of this test may have been a phone.
    crate::look::theme::set_phone(false);
}

pub fn fight(app: &mut App) -> Mut<'_, Playing> {
    app.world_mut().resource_mut::<Playing>()
}

fn cards(app: &mut App) -> Vec<(Slot, CardView)> {
    let w = app.world_mut();
    let mut q = w.query::<(&Slot, &Face)>();
    q.iter(w).map(|(s, f)| (*s, f.0.clone())).collect()
}

/// The card entities are what `SideView` says, and everything to pick next can be touched.
fn check(app: &mut App, label: &str) {
    let shown = cards(app);
    let at = |t: Target| -> Vec<&CardView> {
        shown
            .iter()
            .filter(|(s, _)| s.target == t && matches!(s.area, Area::Field | Area::Hand))
            .map(|(_, v)| v)
            .collect()
    };
    let mut on_board = 0;
    {
        let f = &app.world().resource::<Playing>().0;
        let g = f.game().expect("a fight");
        for who in [Who::Player, Who::Enemy] {
            let s = SideView::of(g, who);
            let hand = s.hand.iter().cloned().map(Some).enumerate();
            let hand = hand.map(|(i, v)| (Target::Hand(i), v));
            let monsters = s.monsters.iter().cloned().enumerate();
            let monsters = monsters.map(|(i, v)| (Target::Field(who, Zone::Monster(i)), v));
            let spells = s.spell_traps.iter().cloned().enumerate();
            let spells = spells.map(|(i, v)| (Target::Field(who, Zone::SpellTrap(i)), v));
            let field = [(Target::Field(who, Zone::Field), s.field_spell.clone())];
            let hand: Vec<_> = if who == Who::Player {
                hand.collect()
            } else {
                vec![]
            };
            for (t, v) in hand.into_iter().chain(monsters).chain(spells).chain(field) {
                let found = at(t);
                on_board += found.len();
                match v {
                    Some(v) => assert_eq!(found, [&v], "{label}: {t:?}"),
                    None => assert!(found.is_empty(), "{label}: {t:?} is empty"),
                }
            }
        }
    }
    let all = shown.iter();
    let placed = all.filter(|(s, _)| matches!(s.area, Area::Field | Area::Hand));
    assert_eq!(placed.count(), on_board, "{label}: cards that are nowhere");
    for (s, v) in &shown {
        if v.kind == CardKind::Hidden {
            let f = &app.world().resource::<Playing>().0;
            assert!(f.card_at(s.target).is_none() && v.card.is_none(), "{label}");
        }
    }
    let w = app.world_mut();
    let mut q = w.query::<&Clickable>();
    let touch: Vec<Target> = q.iter(w).map(|c| c.0).collect();
    let f = &w.resource::<Playing>().0;
    for item in f.next_picks() {
        let t = targets(f, item);
        assert!(!t.is_empty(), "{label}: no target for {item:?}");
        assert!(
            t.iter().all(|t| touch.contains(t)),
            "{label}: {item:?} can't be touched"
        );
    }
}

/// Every place on screen where `item` can be touched.
fn targets(f: &Fight, item: Item) -> Vec<Target> {
    let g = f.game().expect("a fight");
    match item {
        Item::Hand(c) => (0..g.player().hand.len())
            .filter(|&i| g.player().hand[i] == c)
            .map(Target::Hand)
            .collect(),
        Item::Monster(w, z) => vec![Target::Field(w, Zone::Monster(z))],
        Item::SpellTrap(w, z) => vec![Target::Field(w, Zone::SpellTrap(z))],
        Item::Field(w) => vec![Target::Field(w, Zone::Field)],
        Item::Power => vec![Target::Power],
        Item::Button(Button::EndTurn) => vec![Target::EndTurn],
        Item::Button(b) => vec![Target::Answer(b)],
        _ => vec![Target::Card(item)],
    }
}

/// Where a drag of this action is dropped, if it can be dragged.
fn drop_target(i: &Intent) -> Option<Target> {
    let draggable = !matches!(i.source, Item::Power | Item::Button(_) | Item::PowerSlot(_));
    let onto = match (i.verb, i.picks.first()) {
        (Verb::Attack, Some(&Item::Monster(w, z))) => Target::Field(w, Zone::Monster(z)),
        (Verb::Attack, None) => Target::Life(Who::Enemy),
        (Verb::Activate, Some(&Item::Monster(w, z))) => Target::Field(w, Zone::Monster(z)),
        (Verb::Activate, Some(&Item::SpellTrap(Who::Enemy, z))) => {
            Target::Field(Who::Enemy, Zone::SpellTrap(z))
        }
        (Verb::Activate, Some(&Item::Field(w))) => Target::Field(w, Zone::Field),
        (Verb::Summon, _) | (Verb::Activate, None) => Target::Row(Who::Player, Row::Monsters),
        (Verb::Set, _) => Target::Row(Who::Player, Row::SpellTraps),
        (Verb::Discard, _) => Target::Pile(Pile::Graveyard),
        _ => return None,
    };
    let itself =
        matches!(i.source, Item::Monster(..) | Item::SpellTrap(..)) && i.verb != Verb::Attack;
    (draggable && !itself).then_some(onto)
}

/// Clicks, or drags, the bot's action. True if it was dragged.
fn act(app: &mut App, chosen: &PlayerAction, drag: bool, label: &str) -> bool {
    let (intent, before) = {
        let f = fight(app);
        let g = f.game().expect("a fight");
        (Intent::of(g, chosen), g.log().len())
    };
    let source = *targets(&fight(app), intent.source)
        .last()
        .expect("a source");
    let onto = drop_target(&intent).filter(|_| drag);
    let done = |app: &mut App| {
        let f = fight(app);
        let acts = f.game().expect("a fight").legal_actions();
        f.over()
            || f.session.bout.busy()
            || !acts.contains(chosen)
            || f.game().expect("a fight").log().len() > before
    };
    if let Some(onto) = onto {
        fight(app).drag_start(source);
        fight(app).drag_move(200.0);
        app.update();
        fight(app).click(source);
        fight(app).drop_on(onto);
        fight(app).drag_end();
    } else {
        fight(app).click(source);
    }
    app.update();
    if done(app) {
        return onto.is_some();
    }
    if !fight(app).verb_buttons().is_empty() {
        fight(app).click(Target::Verb(intent.verb));
        app.update();
    }
    for p in &intent.picks {
        if done(app) {
            return onto.is_some();
        }
        // Picked by the drop already.
        let picked = fight(app)
            .picking
            .selection()
            .is_some_and(|s| s.picks().contains(p));
        if !picked {
            check(app, label);
            let t = targets(&fight(app), *p)[0];
            fight(app).click(t);
            app.update();
        }
    }
    if !done(app) {
        fight(app).click(Target::Confirm);
        app.update();
    }
    assert!(done(app), "{label}: {chosen:?} isn't played");
    onto.is_some()
}

/// Plays a fight on screen. Returns the number of drags.
fn play(app: &mut App, drag: bool, label: &str) -> usize {
    let (mut steps, mut drags) = (0, 0);
    while !fight(app).over() {
        steps += 1;
        assert!(steps < 5000, "{label}: never ends");
        check(app, label);
        if fight(app).session.bout.busy() {
            fight(app).click(Target::Next);
            app.update();
            continue;
        }
        let chosen = {
            let f = fight(app);
            let g = f.game().expect("a fight");
            duel_core::choose(g, &g.legal_actions())
        };
        drags += usize::from(act(app, &chosen, drag, label));
        assert!(fight(app).session.error.is_none(), "{label}");
        // Piles and the journal open and close over the fight.
        fight(app).click(Target::Pile(Pile::ALL[steps % Pile::ALL.len()]));
        if steps % 7 == 0 {
            fight(app).click(Target::Screen(Go::Over(OverGo::Log)));
            app.update();
            fight(app).click(Target::Screen(Go::Over(OverGo::Log)));
        }
        app.update();
    }
    check(app, label);
    drags
}

#[test]
fn clicks_play_whole_fights() {
    let c = test_content();
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..2 {
            let start = start(c, &enemy, seed, seed % 2 == 1);
            let mut app = app(Fight::new(c.clone(), start, true).instant());
            play(&mut app, false, &format!("{enemy} {seed}"));
        }
    }
}

#[test]
fn drags_play_whole_fights() {
    let c = test_content();
    let mut drags = 0;
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 0..2 {
            let start = start(c, &enemy, seed, seed % 2 == 1);
            let mut app = app(Fight::new(c.clone(), start, true).instant());
            drags += play(&mut app, true, &format!("drag {enemy} {seed}"));
        }
    }
    assert!(drags > 60, "{drags}");
}

/// The dragged card entity lives through a drag, and everything on the board can be dragged.
#[test]
fn a_dragged_card_is_not_respawned() {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 42, false);
    let mut app = app(Fight::new(c.clone(), start, true).instant());
    while fight(&mut app).session.bout.busy() {
        fight(&mut app).click(Target::Next);
        app.update();
    }
    let t = {
        let f = fight(&mut app);
        let source = f
            .next_picks()
            .into_iter()
            .find(|i| matches!(i, Item::Hand(_)));
        targets(&f, source.expect("a playable card"))[0]
    };
    let find = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<(Entity, &Slot), With<Draggable>>();
        q.iter(w).find(|(_, s)| s.target == t).map(|(e, _)| e)
    };
    let e = find(&mut app);
    fight(&mut app).drag_start(t);
    fight(&mut app).drag_move(100.0);
    app.update();
    assert!(e.is_some() && find(&mut app) == e);
    let w = app.world();
    let p = w.get::<Pickable>(e.expect("an entity")).expect("pickable");
    assert!(
        !p.should_block_lower,
        "what is under it must receive the drop"
    );
}
