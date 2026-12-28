//! `term`: a marked word is pointed at, a little before the shot, so that its box is in it.

use bevy::camera::NormalizedRenderTarget;
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerOver};
use bevy::picking::pointer::{Location, PointerId};
use bevy::prelude::*;
use client::look::terms::Term;

pub fn point(app: &mut App, shot_at: u32) {
    app.add_systems(
        Update,
        move |mut n: Local<u32>, terms: Query<Entity, With<Term>>, mut c: Commands| {
            *n += 1;
            if *n + 10 != shot_at {
                return;
            }
            let Some(entity) = terms.iter().next() else {
                return;
            };
            let location = Location {
                target: NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            };
            c.trigger(PointerOver {
                entity,
                pointer: Pointer::new(PointerId::Mouse, location),
                hit: HitData::new(entity, 0.0, None, None),
            });
        },
    );
}
