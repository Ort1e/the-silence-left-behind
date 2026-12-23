//! The browser's audio output (WebAudio). A browser only starts sound at a press: the context is
//! made at the first one and woken at the next ones (a phone suspends it after a call, or with the
//! screen off). A cue that comes while it sleeps is dropped, not played late.

use super::{RATE, samples};
use presenter::Cue;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AudioBuffer, AudioContext, AudioContextState, GainNode, Response};

/// The looping track, next to the page (`releaser web`): fetched after the first press, so the page does not wait for it.
const MUSIC: &str = "music.m4a";

/// What counts as a press: a phone's browser takes the end of a touch.
const PRESSES: [&str; 4] = ["pointerdown", "pointerup", "touchend", "keydown"];

#[derive(Default)]
struct State {
    context: Option<AudioContext>,
    /// The music's volume, once the track is playing.
    gain: Option<GainNode>,
    /// The last level asked by `set_music`, kept for a track that arrives later.
    music: f32,
    /// The track is asked for once.
    asked: bool,
}

type Context = Rc<RefCell<State>>;

pub struct Sound {
    context: Context,
}

impl Sound {
    /// Listens for the presses, on the window before the game's canvas.
    pub fn open() -> Sound {
        let context = Context::default();
        if let Some(window) = web_sys::window() {
            for press in PRESSES {
                let held = Rc::clone(&context);
                let woken = Closure::<dyn FnMut()>::new(move || wake(&held));
                let listener = woken.as_ref().unchecked_ref();
                if window
                    .add_event_listener_with_callback_and_bool(press, listener, true)
                    .is_ok()
                {
                    // As long as the page.
                    woken.forget();
                }
            }
        }
        Sound { context }
    }

    /// The music follows the volume setting and the mute: 0 is silence.
    pub fn set_music(&self, loudness: f32) {
        let mut held = self.context.borrow_mut();
        held.music = loudness.clamp(0.0, 1.0);
        if let Some(gain) = &held.gain {
            gain.gain().set_value(super::music_level(held.music));
        }
    }

    /// `loudness`: from 0 (nothing is played) to 1, the volume setting (`Fight::loudness`).
    pub fn play(&self, cue: Cue, loudness: f32) {
        let held = self.context.borrow();
        let Some(context) = held.context.as_ref() else {
            return;
        };
        if loudness <= 0.0 || context.state() != AudioContextState::Running {
            return;
        }
        let mut wave = samples(cue);
        let k = loudness.min(1.0);
        wave.iter_mut().for_each(|v| *v *= k);
        // A browser that refuses stays silent.
        let _ = start(context, &wave);
    }
}

/// Inside a press's handler: the only place a browser lets sound start.
fn wake(context: &Context) {
    let mut held = context.borrow_mut();
    if held.context.is_none() {
        held.context = AudioContext::new().ok();
    }
    let Some(c) = held.context.clone() else {
        return;
    };
    if c.state() != AudioContextState::Running {
        // The answer comes later; the state tells it.
        let _ = c.resume();
    }
    if !held.asked {
        held.asked = true;
        let shared = Rc::clone(context);
        // A track that fails leaves the game without music.
        spawn_local(async move {
            let _ = load_music(&c, &shared).await;
        });
    }
}

/// Fetches and decodes the track, then loops it through a gain node that `set_music` drives.
async fn load_music(context: &AudioContext, shared: &Context) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or(JsValue::NULL)?;
    let answer: Response = JsFuture::from(window.fetch_with_str(MUSIC))
        .await?
        .dyn_into()?;
    if !answer.ok() {
        return Err(JsValue::NULL);
    }
    let bytes = JsFuture::from(answer.array_buffer()?).await?;
    let track: AudioBuffer = JsFuture::from(context.decode_audio_data(&bytes.dyn_into()?)?)
        .await?
        .dyn_into()?;
    let gain = context.create_gain()?;
    let source = context.create_buffer_source()?;
    source.set_buffer(Some(&track));
    source.set_loop(true);
    source.connect_with_audio_node(&gain)?;
    gain.connect_with_audio_node(&context.destination())?;
    let mut held = shared.borrow_mut();
    gain.gain().set_value(super::music_level(held.music));
    held.gain = Some(gain);
    source.start()
}

fn start(context: &AudioContext, wave: &[f32]) -> Result<(), wasm_bindgen::JsValue> {
    let buffer = context.create_buffer(1, wave.len() as u32, RATE as f32)?;
    buffer.copy_to_channel(wave, 0)?;
    let source = context.create_buffer_source()?;
    source.set_buffer(Some(&buffer));
    source.connect_with_audio_node(&context.destination())?;
    source.start()
}
