//! The run's relics: their screen, and their chips on the fight's HUD (registered by `fight::hud`).

mod draw;
pub(crate) mod hud;
mod state;

pub(crate) use draw::draw;
