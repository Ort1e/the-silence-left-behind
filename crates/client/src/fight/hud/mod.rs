//! Bars, power, card preview and the fixed buttons. Spawned once, then only their text changes
//! (a button replaced between press and release would lose its click).

mod focus;
mod preview;
mod spawn;

#[cfg(test)]
pub(crate) use preview::PanelCard;
pub use preview::{CardText, preview_text};
pub(crate) use preview::{at_work, pointing};

use crate::features::relics::hud as relics;
use crate::look::button;
use crate::look::card;
use crate::look::theme;
use crate::state::Fight;
use crate::state::Revision;
use crate::target::Target;
use crate::{Draw, Playing, Step};
use bevy::prelude::*;
use presenter::Who;
use presenter::text::{Help, Hud};
use presenter::view::Table;

/// A text that follows the fight.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
enum Line {
    EnemyName,
    EnemyTurn,
    You,
    Next,
    Skip,
    EndTurn,
    Life(Who),
    Fatigue,
    PowerName,
    PowerText,
    Energy,
    Speed,
    Answers,
    Seed,
    ChangePowers,
    /// Leaves a "Show me".
    Stop,
}

/// The button that leaves a "Show me": there only then.
#[derive(Component)]
struct StopButton;

#[derive(Component)]
struct LifeFill(Who);

#[derive(Component)]
pub struct PowerBox;

#[derive(Component)]
pub(crate) struct Preview;

/// What holds the preview's scroll bar.
#[derive(Component)]
pub(crate) struct PreviewBar;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, spawn::spawn.run_if(run_once).in_set(Step::Lay))
        .add_systems(
            Update,
            (
                stop_button,
                spawn::run_bar,
                lines,
                life,
                button::enabled.in_set(Draw::Buttons),
                power,
                side_buttons,
                relics::chips,
                button::paint,
                preview::take,
                preview::keep,
                preview::preview,
                preview::bar,
                focus::focus,
            )
                .chain()
                .in_set(Step::Draw),
        );
}

fn line(f: &Fight, g: Table, l: Line) -> String {
    let power = || g.power(f.session.voice());
    let say = |h: Hud| f.session.say(h);
    match l {
        Line::EnemyName => g.enemy_name(f.session.voice()),
        Line::You => say(Hud::You),
        Line::Next => say(Hud::Next),
        Line::Skip => say(Hud::Skip),
        Line::ChangePowers => say(Hud::ChangePowers),
        Line::Stop if f.session.tutorialing() => {
            f.session.say(presenter::text::Guide::TutorialSkip)
        }
        Line::Stop => f.session.say(presenter::text::Guide::ShowMeLeave),
        Line::EndTurn => say(Hud::EndTurn),
        Line::EnemyTurn => say(g.enemy_turn()),
        Line::Life(w) => say(Hud::Life {
            n: f.playback.stage().side(w).life.max(0),
        }),
        Line::Fatigue => match g.fatigue() {
            (0, None) => String::new(),
            (n, next_damage) => say(Hud::fatigue(n, next_damage)),
        },
        Line::PowerName => power().map_or_else(|| say(Hud::NoPower), |p| p.name),
        Line::PowerText => power().map_or(String::new(), |p| p.text),
        Line::Energy => power().map_or(String::new(), |p| {
            say(Hud::Energy {
                energy: p.energy,
                max: p.max,
                cost: p.cost,
            })
        }),
        Line::Speed => say(Hud::enemy_speed(f.session.speed)),
        Line::Answers => say(Hud::answers(f.session.settings().answers)),
        Line::Seed => {
            let n = f.session.seed;
            f.session.say(match f.session.flow.run() {
                Some(_) => Help::RunSeed { n },
                None => Help::FightSeed { n },
            })
        }
    }
}

fn lines(fight: Res<Playing>, mut seen: Local<Option<Revision>>, mut q: Query<(&Line, &mut Text)>) {
    if seen.replace(fight.revision()) == Some(fight.revision()) {
        return;
    }
    let Some(g) = fight.session.bout.table() else {
        return;
    };
    for (l, mut t) in &mut q {
        t.set_if_neq(Text::new(line(&fight, g, *l)));
    }
}

/// The bars follow the shown life points smoothly.
fn life(time: Res<Time>, fight: Res<Playing>, mut q: Query<(&LifeFill, &mut Node)>) {
    for (fill, mut node) in &mut q {
        let full = fight.full_life[usize::from(fill.0 == Who::Enemy)].max(1);
        let k = fight.playback.stage().side(fill.0).life.clamp(0, full) as f32 / full as f32;
        let goal = 100.0 * k;
        let now = match node.width {
            Val::Percent(p) => p,
            _ => goal,
        };
        let step = (time.delta_secs() * 8.0).min(1.0);
        let next = now + (goal - now) * step;
        let next = if (goal - next).abs() < 0.2 {
            goal
        } else {
            next
        };
        if node.width != percent(next) {
            node.width = percent(next);
        }
    }
}

/// Watched, the replay's controls take their place (`screens::challenge::watch`).
fn side_buttons(fight: Res<Playing>, mut q: Query<&mut Visibility, With<spawn::SideButtons>>) {
    let shown = match fight.session.mirror.watching() {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    };
    for mut v in &mut q {
        v.set_if_neq(shown);
    }
}

/// In a "Show me" the fight's buttons stay, with the one that leaves it added among them.
fn stop_button(
    fight: Res<Playing>,
    mut commands: Commands,
    side: Query<Entity, With<spawn::SideButtons>>,
    stop: Query<Entity, With<StopButton>>,
) {
    let demo = fight.session.demoing();
    if !demo {
        for e in &stop {
            commands.entity(e).despawn();
        }
        return;
    }
    if !stop.is_empty() {
        return;
    }
    for parent in &side {
        commands.entity(parent).with_children(spawn::stop);
    }
}

/// The power's box beats while the power can be used.
fn power(
    time: Res<Time>,
    fight: Res<Playing>,
    mut q: Query<(&mut BorderColor, &mut BoxShadow), With<PowerBox>>,
) {
    let (color, halo) = if fight.selected(Target::Power) {
        (theme::selected(), card::shadow(Some(theme::selected())))
    } else if fight.glows(Target::Power) {
        let pulse = crate::motion::pulse(time.elapsed_secs());
        (theme::GLOW, card::beat(theme::GLOW, pulse))
    } else {
        (theme::PANEL_EDGE, card::shadow(None))
    };
    for (mut border, mut shadow) in &mut q {
        border.set_if_neq(BorderColor::all(color));
        shadow.set_if_neq(halo.clone());
    }
}
