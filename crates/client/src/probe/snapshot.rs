//! One frame as JSON: the screen, whether it is still moving, and what can be touched where. `scroll` is
//! each list's position and how far it goes.

use crate::Playing;
use crate::fight::hud::Preview;
use crate::input::scroll::Scrollable;
use crate::input::{Clickable, Hover};
use crate::look::button::Button;
use crate::look::icons::Icons;
use crate::screens::Detail;
use crate::target::{Go, RunGo, Target};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use bevy::window::PrimaryWindow;

type Touchable = (
    Entity,
    &'static Clickable,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
    Option<&'static Button>,
);
type List = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static ScrollPosition,
);
/// A card's text: a screen's box, or the fight's preview.
type Told = Or<(With<Detail>, With<Preview>)>;

/// The laid-out boxes: what can be touched, and what scrolls.
#[derive(SystemParam)]
pub struct Shown<'w, 's> {
    clickables: Query<'w, 's, Touchable>,
    parents: Query<'w, 's, &'static ChildOf>,
    lists: Query<'w, 's, List, With<Scrollable>>,
    texts: Query<'w, 's, &'static InheritedVisibility, Told>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

/// A box in window pixels before the window's scale.
fn rect(n: &ComputedNode, g: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(g.translation, n.size())
}

impl Shown<'_, '_> {
    /// The part of an entity's box that can be touched, in the page's pixels: inside the window and the
    /// lists it scrolls with.
    fn seen(&self, e: Entity, mut at: Rect) -> Option<Rect> {
        for up in self.parents.iter_ancestors(e) {
            if let Ok((n, g, _)) = self.lists.get(up) {
                at = at.intersect(rect(n, g));
            }
        }
        let mut scale = 1.0;
        if let Ok(w) = self.windows.single() {
            scale = w.scale_factor();
            let size = Vec2::new(w.physical_width() as f32, w.physical_height() as f32);
            at = at.intersect(Rect::from_corners(Vec2::ZERO, size));
        }
        (!at.is_empty()).then(|| Rect::from_corners(at.min / scale, at.max / scale))
    }

    fn targets(&self) -> Vec<String> {
        self.clickables
            .iter()
            .filter(|(.., visible, _)| visible.get())
            .filter_map(|(e, c, n, g, _, button)| {
                let r = self.seen(e, rect(n, g))?;
                Some(format!(
                    "{{\"name\":{},\"on\":{},\"x\":{:.0},\"y\":{:.0},\"w\":{:.0},\"h\":{:.0}}}",
                    quoted(c.0),
                    button.is_none_or(|b| b.on),
                    r.min.x,
                    r.min.y,
                    r.width(),
                    r.height()
                ))
            })
            .collect()
    }
}

/// The JSON string of a value's debug text (ASCII names: Rust's escapes are JSON's).
fn quoted(v: impl std::fmt::Debug) -> String {
    format!("{:?}", format!("{v:?}"))
}

/// The snapshot of frame `frame`.
pub fn json(frame: u64, fight: &Playing, icons: &Icons, hover: &Hover, shown: &Shown) -> String {
    let s = &fight.session;
    let run = s.flow.run();
    // The nodes the map lets the player go to, by the name of their target.
    let next: Vec<String> = run
        .map(|r| r.choices())
        .unwrap_or_default()
        .into_iter()
        .map(|n| quoted(Target::Screen(Go::Run(RunGo::Node(n)))))
        .collect();
    let state = run.map(|r| format!("{:?}", r.state));
    let state = state.as_deref().and_then(|s| s.split('(').next());
    let scroll: Vec<String> = shown
        .lists
        .iter()
        .map(|(n, _, p)| {
            let beyond = (n.content_size().y - n.size().y) * n.inverse_scale_factor();
            format!("[{:.0},{:.0}]", p.y, beyond.max(0.0))
        })
        .collect();
    // An event's roll too: nothing can be chosen until it ends.
    let busy = s.bout.busy() || fight.playback.playing() || fight.playback.roll().is_some();
    let fields = [
        format!("\"frame\":{frame}"),
        format!("\"screen\":{}", quoted(s.screen)),
        format!("\"run\":{:?}", state.unwrap_or_default()),
        format!("\"floor\":{}", run.map_or(0, |r| r.path.len())),
        format!("\"deck\":{}", run.map_or(0, |r| r.cards.len())),
        format!("\"compact\":{}", fight.layout.compact()),
        format!("\"journal\":{}", fight.log_over()),
        format!("\"preparing\":{}", icons.baked().pending()),
        format!("\"busy\":{busy}"),
        format!("\"detail\":{}", shown.texts.iter().any(|v| v.get())),
        format!("\"hover\":{}", quoted(hover.0)),
        format!(
            "\"picked\":{}",
            quoted((s.flow.picked(), s.flow.card_pick()))
        ),
        format!("\"scroll\":[{}]", scroll.join(",")),
        format!("\"next\":[{}]", next.join(",")),
        format!("\"targets\":[{}]", shown.targets().join(",")),
    ];
    format!("{{{}}}", fields.join(","))
}
