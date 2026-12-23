//! What the game shows now, for the device pass (`packaging/device-pass/`): in a browser whose address has
//! `?probe`, each frame writes it to `window.__probe`. Read only; the script plays with real touches.

pub mod snapshot;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
pub use web::plugin;
