//! Colour mapping — starlings flying in the same direction share colours.

use macroquad::prelude::*;

/// Map velocity direction to a hue-based colour so coordinated flocks are visually distinct.
pub fn direction_to_color(vel: Vec2) -> Color {
    let hue = vel.y.atan2(vel.x) / std::f32::consts::TAU + 0.5;
    let r = (hue * 6.0).sin().abs() * 0.8 + 0.2;
    let g = ((hue * 6.0) + 2.0).sin().abs() * 0.8 + 0.2;
    let b = ((hue * 6.0) + 4.0).sin().abs() * 0.8 + 0.2;
    return Color::new(r, g, b, 1.0);
}
