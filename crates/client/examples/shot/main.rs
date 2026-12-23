//! Offscreen pictures of the game (a fight or any other screen), without a window.
//! cargo run -p client --example shot -- out.png 1920 1080 [bot actions] [enemy] [hold|click|drawer|deck|menu|newrun|reset|setup|map|loadout|reward|deckpanel|chest|rest|prepare|rested|event|remove|staple|result|upgrade|over|options|pause|collection|help|maphelp|touchhint|tools|notes|news|rundeck|fightdeck|error|log|fightlog|picker|window|target|shelf|attack|anim] [ms]
//! A language code (`fr`) anywhere among them: in that language; `nohover`: nothing pointed at;
//! `pad` or `pad:rra`: a controller's focus, after these pushes (`pad.rs`).
//! `guide<n>.<p>`: the help's n-th section, at its p-th page (both from 0).
//! `relics`: a run's first fight with two relics, the first pointed at.
//! `attack` / `anim`: that long after an attack, or the bot's next action, has started.

use bevy::app::ScheduleRunnerPlugin;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use client::input::Hover;
use client::layout::Layout;
use client::state::{Fight, Start};
use client::target::{Go, OverGo, Pile, RunGo, SetupGo, Target};
use client::{FightScreen, Playing};
use duel_core::Zone;
use duel_core::{Lang, Who};
use std::time::Duration;

mod pad;
mod screens;
use screens::screen;

#[derive(Resource)]
struct Picture(Handle<Image>);

/// What the picture was asked for.
struct Asked {
    args: Vec<String>,
    lang: Lang,
    /// Nothing is pointed at.
    nohover: bool,
    pad: Option<pad::Script>,
}

impl Asked {
    fn read() -> Asked {
        let mut args: Vec<String> = std::env::args().collect();
        let coded = |a: &String| Lang::ALL.into_iter().find(|l| l.code() == a);
        let lang = args.iter().find_map(coded).unwrap_or_default();
        args.retain(|a| coded(a).is_none());
        // `nohover` anywhere: nothing is pointed at.
        let nohover = args.iter().any(|a| a == "nohover");
        args.retain(|a| a != "nohover");
        let pad = pad::asked(&mut args);
        Asked {
            args,
            lang,
            nohover,
            pad,
        }
    }

    fn number(&self, i: usize, or: u32) -> u32 {
        let arg = self.args.get(i).and_then(|s| s.parse().ok());
        arg.unwrap_or(or)
    }

    fn mode(&self) -> Option<&str> {
        self.args.get(6).map(String::as_str)
    }
}

/// A new fight with the bot's first actions played, then what `mode` holds or opens.
fn scene(asked: &Asked) -> Fight {
    let content = duel_core::Content::load_default().expect("data/ loads");
    let start = Start {
        seed: 42,
        archetype: None,
        enemy: asked.args.get(5).cloned(),
        setup: duel_core::Setup::default(),
    };
    let mut fight = Fight::new(content, start, true).instant();
    while fight.session.lang() != asked.lang {
        fight.session.switch_language();
    }
    let mode = asked.mode();
    play_bot(&mut fight, asked.number(4, 0), mode);
    pose(&mut fight, mode);
    fight
}

/// At most `actions` of the bot, stopping at what `mode` is a picture of.
fn play_bot(fight: &mut Fight, actions: u32, mode: Option<&str>) {
    for _ in 0..actions {
        if mode == Some("picker") && !fight.picker().is_empty() {
            break;
        }
        while fight.session.bout.busy() {
            fight.click(Target::Next);
        }
        let window = fight
            .session
            .bout
            .game()
            .is_some_and(|g| g.window().is_some());
        if (mode == Some("window") && window) || (mode == Some("target") && aim(fight)) {
            break;
        }
        let Some(g) = fight.session.bout.game().filter(|g| g.outcome().is_none()) else {
            break;
        };
        let i = duel_core::bot::pick(g);
        // The bot's actions only set the scene: straight to the session.
        fight.session.apply(i);
        fight.cancel();
        fight.resync();
    }
    while fight.session.bout.busy() {
        fight.click(Target::Next);
    }
}

/// What `mode` holds, clicks or opens over the fight.
fn pose(fight: &mut Fight, mode: Option<&str>) {
    match mode {
        Some("hold") => {
            let n = fight
                .session
                .bout
                .game()
                .map_or(0, |g| g.player().hand.len());
            for i in 0..n {
                if fight.glows(Target::Hand(i)) {
                    fight.drag_start(Target::Hand(i));
                    fight.drag_move(100.0);
                    break;
                }
            }
        }
        Some("shelf") => {
            if let Some(s) = fight.shelf().first() {
                fight.click(Target::Card(s.item));
            }
        }
        Some("drawer") => fight.click(Target::Pile(Pile::Graveyard)),
        Some("deck") => fight.click(Target::Pile(Pile::Deck)),
        Some("click") => {
            let n = fight
                .session
                .bout
                .game()
                .map_or(0, |g| g.player().hand.len());
            if let Some(i) = (0..n).find(|&i| fight.glows(Target::Hand(i))) {
                fight.click(Target::Hand(i));
            }
        }
        Some("log") => fight.click(Target::Screen(Go::Over(OverGo::Log))),
        _ => {}
    }
}

/// The app draws into a picture of this size, saved after `shot_at` frames.
fn take_picture(app: &mut App, (w, h): (u32, u32), when: Frames, path: String) {
    let Frames {
        shown_for,
        attack,
        shot_at,
    } = when;
    app.add_systems(
        Startup,
        move |mut c: Commands, mut images: ResMut<Assets<Image>>| {
            let mut img = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
            img.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let handle = images.add(img);
            // Without `IsDefaultUiCamera` the picture is blank.
            c.spawn((
                Camera2d,
                IsDefaultUiCamera,
                RenderTarget::Image(handle.clone().into()),
            ));
            c.insert_resource(Picture(handle));
        },
    )
    .add_systems(
        Update,
        move |mut n: Local<u32>,
              t: Res<Picture>,
              mut c: Commands,
              mut fight: ResMut<Playing>,
              mut exit: MessageWriter<AppExit>| {
            *n += 1;
            if *n == 30 && shown_for > 0 {
                act(&mut fight, attack);
            }
            if *n == shot_at {
                c.spawn(Screenshot::image(t.0.clone()))
                    .observe(save_to_disk(path.clone()));
            }
            if *n == shot_at + 60 {
                exit.write(AppExit::Success);
            }
        },
    );
}

/// When things happen in the picture's run.
struct Frames {
    /// What is left of an attack or an action before the shot, in milliseconds.
    shown_for: u32,
    attack: bool,
    shot_at: u32,
}

fn main() {
    let mut asked = Asked::read();
    let path = asked.args.get(1).cloned().unwrap_or("shot.png".into());
    let (w, h) = (asked.number(2, 1920), asked.number(3, 1080));
    let mut fight = scene(&asked);
    let script = asked.pad.take();
    let mode = asked.mode();
    let nohover = asked.nohover;
    // As in a window of this size.
    let layout = Layout::for_window(w as f32, h as f32);
    fight.set_layout(layout);
    if let Some(m) = mode {
        screen(&mut fight, m);
    }
    let shown_for = match mode {
        Some("attack" | "anim") => {
            fight.animate();
            asked.number(7, 300)
        }
        _ => 0,
    };
    let attack = mode == Some("attack");
    let wait: u32 = std::env::var("SHOT_WAIT_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let shot_at = 30 + shown_for / 16 + pad::frames(script.as_ref()) + wait;
    let pointed = hover(&fight, mode);
    let when = Frames {
        shown_for,
        attack,
        shot_at,
    };
    let mut app = App::new();
    if let Some(script) = script {
        app.insert_resource(script);
    }
    app.add_systems(PreUpdate, pad::push.before(bevy::input::InputSystems))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(16)))
        .insert_resource(UiScale(layout.scale(w as f32, h as f32)))
        .insert_resource(Hover(Some(pointed)))
        .insert_resource(Playing(fight))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            16,
        )))
        .add_plugins(FightScreen)
        .insert_resource(Hover((!nohover).then_some(match mode {
            Some("reward") => Target::Screen(Go::Run(RunGo::Reward(0))),
            Some("upgrade") => Target::Screen(Go::Run(RunGo::Upgrade(0))),
            Some("setup") => Target::Screen(Go::Setup(SetupGo::AddCard(0))),
            Some("map") => Target::Screen(Go::Run(RunGo::Node((0, 0)))),
            Some("collection") => Target::Screen(Go::Over(OverGo::Look(0))),
            Some(m) if m.starts_with("guide") => pointed,
            Some("relics") if h < 520 => Target::Relics,
            Some("relics") => Target::Relic(0),
            _ => Target::Hand(0),
        })));
    take_picture(&mut app, (w, h), when, path);
    app.run();
}

/// What the pointer is on in the picture.
fn hover(fight: &Fight, mode: Option<&str>) -> Target {
    match mode {
        Some("setup") => Target::Screen(Go::Setup(SetupGo::AddCard(0))),
        Some("map") => Target::Screen(Go::Run(RunGo::Node((0, 0)))),
        Some("collection") => Target::Screen(Go::Over(OverGo::Look(0))),
        Some("rundeck" | "fightdeck") => {
            let first = fight.session.run_deck().first().map(|&(id, _)| id);
            first.map_or(Target::Hand(0), |id| {
                Target::Screen(Go::Over(OverGo::Look(id)))
            })
        }
        // The first card the section's page names.
        Some(m) if m.starts_with("guide") => {
            let shown = fight.session.guide_shown();
            let card = shown.and_then(|s| s.lines.iter().find_map(|l| l.cards.first().copied()));
            card.map_or(Target::Hand(0), |id| {
                Target::Screen(Go::Over(OverGo::Look(id)))
            })
        }
        _ => Target::Hand(0),
    }
}

/// Takes a field card that needs a target, if there is one.
fn aim(fight: &mut Fight) -> bool {
    let zones = fight.session.bout.game().map_or(0, |g| g.rules().zones);
    for z in 0..zones {
        let t = Target::Field(Who::Player, Zone::Monster(z));
        if fight.glows(t) {
            fight.click(t);
            if let [(_, verb)] = fight.verb_buttons().as_slice() {
                fight.click(*verb);
            }
            if fight.choosing() && fight.picking.held().is_some() {
                return true;
            }
            fight.cancel();
        }
    }
    false
}

/// Plays an attack if there is one and it is wanted, or the bot's choice.
fn act(fight: &mut Fight, attack: bool) {
    let Some(g) = fight.session.bout.game() else {
        return;
    };
    let acts = g.legal_actions();
    let found = acts
        .iter()
        .position(|a| attack && matches!(a, duel_core::PlayerAction::Attack { .. }));
    let chosen = duel_core::choose(g, &acts);
    let i = found.or_else(|| acts.iter().position(|a| *a == chosen));
    if let Some(i) = i {
        fight.session.apply(i);
        fight.resync();
    }
}
