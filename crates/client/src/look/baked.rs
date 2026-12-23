//! Cards built by `cardgen` (frame, picture or icon, name in its rarity's ink) as textures.
//! Every card is built at the normal width when the game starts and again when the language changes (`preload`);
//! the big width is built on demand, when a card is drawn big. A face asks for its card and gets a handle at once
//! (`&Icons` is all it has); `bake` fills the handle a few cards per frame, so no frame stalls. A big card waits
//! with its normal texture (`lent`) until its own is built.

use crate::look::{frames, theme, z};
use bevy::asset::{AssetHandleProvider, RenderAssetUsages};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use cardgen::{CardSpec, compose};
use presenter::Lang;
use presenter::Rarity;
use presenter::view::CardView;
use std::collections::HashMap;
use std::sync::Mutex;

/// How long a frame may spend building cards, in milliseconds (at least one card is built).
const BUDGET: std::time::Duration = std::time::Duration::from_millis(12);
/// More cards than this waiting: the screen is covered until they are built.
const VEIL_FROM: usize = 6;
/// The width every card is built at, up front.
pub const NORMAL: u32 = 400;
/// The width of a card drawn bigger than `NORMAL`, built when asked for.
pub const BIG: u32 = 600;
/// How many big cards are kept.
const BIG_KEPT: usize = 16;

/// The width to build a card at for one drawn `x` pixels wide.
pub fn width_for(x: f32) -> u32 {
    if x <= NORMAL as f32 { NORMAL } else { BIG }
}

type Key = (String, Lang, Option<Rarity>, u32);

/// What `compose` needs, owned until the card is built.
struct Job {
    name: String,
    view: CardView,
    width: u32,
    lang: Lang,
}

pub struct Baked {
    provider: AssetHandleProvider,
    made: Mutex<HashMap<Key, Handle<Image>>>,
    queue: Mutex<Vec<(Handle<Image>, Job)>>,
    /// The big cards kept, oldest first.
    bigs: Mutex<Vec<Key>>,
    /// (big, normal): the big handle shows the normal texture until its own is built.
    lent: Mutex<Vec<(Handle<Image>, Handle<Image>)>>,
}

/// What a card is for `Baked::get`, from its view.
pub struct Ask<'a> {
    pub name: String,
    pub lang: Lang,
    pub width: u32,
    pub view: &'a CardView,
}

impl Baked {
    pub fn new(images: &Assets<Image>) -> Baked {
        Baked {
            provider: images.get_handle_provider(),
            made: Mutex::default(),
            queue: Mutex::default(),
            bigs: Mutex::default(),
            lent: Mutex::default(),
        }
    }

    /// The texture of a card: at once if already asked for, else an empty handle that `bake` fills soon.
    pub fn get(&self, a: Ask) -> Handle<Image> {
        let key = (a.view.id.clone(), a.lang, a.view.rarity, a.width);
        let Ok(mut made) = self.made.lock() else {
            return Handle::default();
        };
        if let Some(h) = made.get(&key) {
            return h.clone();
        }
        // Another language: the old cards are not shown again, so they and their jobs are let go.
        made.retain(|k, _| k.1 == a.lang);
        if let Ok(mut queue) = self.queue.lock() {
            queue.retain(|(_, job)| job.lang == a.lang);
        }
        let handle: Handle<Image> = self.provider.reserve_handle().typed();
        let big = a.width == BIG;
        if big {
            self.keep_big(&mut made, &key, &handle);
        }
        made.insert(key, handle.clone());
        if let Ok(mut queue) = self.queue.lock() {
            let at = if big { 0 } else { queue.len() };
            queue.insert(
                at,
                (
                    handle.clone(),
                    Job {
                        name: a.name,
                        view: a.view.clone(),
                        width: a.width,
                        lang: a.lang,
                    },
                ),
            );
        }
        handle
    }

    /// A big card is lent its normal texture, and only `BIG_KEPT` of them are kept.
    fn keep_big(&self, made: &mut HashMap<Key, Handle<Image>>, key: &Key, handle: &Handle<Image>) {
        let normal = (key.0.clone(), key.1, key.2, NORMAL);
        if let (Some(n), Ok(mut lent)) = (made.get(&normal), self.lent.lock()) {
            lent.push((handle.clone(), n.clone()));
        }
        let Ok(mut bigs) = self.bigs.lock() else {
            return;
        };
        bigs.retain(|k| k.1 == key.1);
        bigs.push(key.clone());
        if bigs.len() > BIG_KEPT {
            let old = bigs.remove(0);
            made.remove(&old);
        }
    }

    fn take(&self) -> Option<(Handle<Image>, Job)> {
        let mut queue = self.queue.lock().ok()?;
        (!queue.is_empty()).then(|| queue.remove(0))
    }

    /// Gives each big card the normal texture of its card, once that is built.
    fn lend(&self, images: &mut Assets<Image>) {
        let Ok(mut lent) = self.lent.lock() else {
            return;
        };
        lent.retain(|(big, normal)| {
            if images.contains(big.id()) {
                return false;
            }
            let Some(image) = images.get(normal.id()).cloned() else {
                return true;
            };
            let _ = images.insert(big.id(), image);
            false
        });
    }

    /// How many cards are waiting to be built.
    pub fn pending(&self) -> usize {
        self.queue.lock().map_or(0, |q| q.len())
    }
}

/// Builds the cards asked for since the last frame (a few at a time).
pub fn bake(icons: Res<crate::look::icons::Icons>, mut images: ResMut<Assets<Image>>) {
    icons.baked().lend(&mut images);
    let mut slice = crate::slice::Slice::of(BUDGET);
    while let Some((handle, job)) = icons.baked().take() {
        let spec = CardSpec::from_view(&job.view, &job.name, frames::picture_bytes(&job.view.id));
        let Some(card) = compose(&spec, job.width) else {
            continue;
        };
        let image = Image::new(
            Extent3d {
                width: card.width,
                height: card.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            card.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let _ = images.insert(handle.id(), image);
        if slice.spent() {
            break;
        }
    }
}

/// Asks for every card at the normal width, at the start and when the language changes.
pub fn preload(
    icons: Res<crate::look::icons::Icons>,
    fight: Res<crate::Playing>,
    mut seen: Local<Option<Lang>>,
) {
    let session = &fight.0.session;
    let lang = session.lang();
    if *seen == Some(lang) {
        return;
    }
    *seen = Some(lang);
    let voice = session.voice();
    for (card, def) in session.content.cards.cards.iter().enumerate() {
        let v = CardView::of_def(def, card);
        let _ = icons.baked().get(Ask {
            name: voice.card(card),
            lang,
            width: NORMAL,
            view: &v,
        });
    }
}

/// The words of the veil, with how much is done.
#[derive(Component)]
pub struct VeilText;

/// How much of what was waiting at most is built, in percent.
fn percent_done(peak: usize, waiting: usize) -> usize {
    if peak == 0 {
        return 100;
    }
    peak.saturating_sub(waiting) * 100 / peak
}

/// The veil over a screen while many cards are being built: its words and the share built, gone when all are.
pub fn veil(
    mut commands: Commands,
    icons: Res<crate::look::icons::Icons>,
    fight: Res<crate::Playing>,
    mut words: Query<&mut Text, With<VeilText>>,
    mut shown: Local<(Option<Entity>, usize)>,
) {
    let waiting = icons.baked().pending();
    let (entity, peak) = &mut *shown;
    *peak = (*peak).max(waiting);
    let line = || {
        let said = fight.0.session.say(presenter::text::Notice::Preparing);
        let done = percent_done(*peak, waiting);
        [said, done.to_string(), "%".to_owned()].join(" ")
    };
    match *entity {
        None if waiting > VEIL_FROM => {
            *entity = Some(
                commands
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            width: percent(100.0),
                            height: percent(100.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(theme::BACKGROUND.with_alpha(0.92)),
                        GlobalZIndex(z::LOADING),
                        children![(VeilText, theme::text(line(), 28.0, theme::TEXT))],
                    ))
                    .id(),
            );
        }
        Some(e) if waiting == 0 => {
            commands.entity(e).despawn();
            *entity = None;
            *peak = 0;
        }
        Some(_) => {
            let line = line();
            for mut t in &mut words {
                if t.0 != line {
                    t.0 = line.clone();
                }
            }
        }
        None => *peak = 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use presenter::view::CardKind;

    #[test]
    fn a_card_is_built_at_the_smallest_width_that_is_enough() {
        assert_eq!(width_for(80.0), NORMAL);
        assert_eq!(width_for(400.0), NORMAL);
        assert_eq!(width_for(401.0), BIG);
        assert_eq!(width_for(5000.0), BIG);
    }

    fn view(id: &str) -> CardView {
        CardView {
            id: id.to_owned(),
            kind: CardKind::Spell,
            ..CardView::default()
        }
    }

    fn ask(view: &CardView, lang: Lang) -> Ask<'_> {
        Ask {
            name: view.id.clone(),
            lang,
            width: NORMAL,
            view,
        }
    }

    #[test]
    fn a_card_is_asked_once_and_a_new_language_lets_the_old_one_go() {
        let baked = Baked::new(&Assets::<Image>::default());
        let ash = view("ash");
        let a = baked.get(ask(&ash, Lang::En));
        assert_eq!(a, baked.get(ask(&ash, Lang::En)));
        assert_eq!(baked.pending(), 1);
        baked.get(ask(&ash, Lang::Fr));
        assert_eq!(
            baked.pending(),
            1,
            "the English job is dropped, the French one waits"
        );
    }

    #[test]
    fn a_big_card_is_built_first_and_lent_the_normal_one_meanwhile() {
        let baked = Baked::new(&Assets::<Image>::default());
        let (ash, dust) = (view("ash"), view("dust"));
        baked.get(ask(&ash, Lang::En));
        baked.get(ask(&dust, Lang::En));
        let big = baked.get(Ask {
            width: BIG,
            ..ask(&dust, Lang::En)
        });
        assert_eq!(baked.pending(), 3);
        let (first, job) = baked.take().expect("a job waits");
        assert_eq!((first, job.width), (big, BIG), "the big card goes first");
        assert_eq!(baked.lent.lock().map(|l| l.len()).ok(), Some(1));
    }

    #[test]
    fn only_a_few_big_cards_are_kept() {
        let baked = Baked::new(&Assets::<Image>::default());
        for n in 0..=BIG_KEPT {
            let v = view(&format!("card{n}"));
            baked.get(Ask {
                width: BIG,
                ..ask(&v, Lang::En)
            });
        }
        assert_eq!(baked.made.lock().map(|m| m.len()).ok(), Some(BIG_KEPT));
    }

    #[test]
    fn the_veil_counts_what_is_built_of_the_most_that_waited() {
        assert_eq!(percent_done(200, 200), 0);
        assert_eq!(percent_done(200, 50), 75);
        assert_eq!(percent_done(200, 0), 100);
        assert_eq!(percent_done(0, 0), 100);
    }
}
