//! The starling: position, velocity, and per-bird personality.

use macroquad::prelude::*;
use crate::config::{SEPARATION, COHESION, ALIGNMENT_STR, PREFERRED_SPEED, JITTER};

/// Apply uniform jitter to a base value: `base * U(1 - JITTER, 1 + JITTER)`.
fn jitter(base: f32) -> f32 {
    base * rand::gen_range(1.0 - JITTER, 1.0 + JITTER)
}

/// A single starling with its own jittered behavioural parameters.
#[derive(Clone, Copy)]
pub struct Starling {
    pub pos: Vec2,
    pub vel: Vec2,
    pub separation: f32,
    pub cohesion: f32,
    pub alignment: f32,
    pub preferred_speed: f32,
}

impl Starling {
    /// Create a starling near `center` with velocity pointing inward toward `screen_center`,
    /// with per-bird noise in both position and velocity.
    pub fn new_in_flock(center: Vec2, spread: f32, screen_center: Vec2, width: f32, height: f32) -> Starling {
        let pos = vec2(
            (center.x + rand::gen_range(-spread, spread)).clamp(0.0, width),
            (center.y + rand::gen_range(-spread, spread)).clamp(0.0, height),
        );
        let to_center = screen_center - pos;
        return Starling::new(pos, to_center);
    }

    /// Create a starling at `pos` flying roughly along `direction`,
    /// with per-bird noise in its heading, speed, and behaviour.
    pub fn new(pos: Vec2, direction: Vec2) -> Starling {
        let speed = jitter(PREFERRED_SPEED) * 0.5;
        let angle = direction.y.atan2(direction.x) + rand::gen_range(-0.3, 0.3);
        let vel = vec2(angle.cos(), angle.sin()) * speed;

        return Starling {
            pos,
            vel,
            separation: jitter(SEPARATION),
            cohesion: jitter(COHESION),
            alignment: jitter(ALIGNMENT_STR),
            preferred_speed: speed,
        };
    }
}
