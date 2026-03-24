//! Soft boundary — pushes starlings back when near screen edges,
//! with a hard clamp as a safety net.

use crate::config::{BOUNDARY_MARGIN, BOUNDARY_STRENGTH, BOUNDARY_DECAY};
use macroquad::prelude::*;
use crate::starling::Starling;

/// Compute a 1D steering force that pushes away from screen edges.
///
/// Within the margin zone, force ramps as `BOUNDARY_STRENGTH * t^BOUNDARY_DECAY`
/// where `t` is the normalised penetration depth (0 at margin edge, 1 at wall).
/// Returns zero outside both margin zones.
pub fn edge_push(pos_on_axis: f32, edge: f32) -> f32 {
    let force: f32 =
        if pos_on_axis <= BOUNDARY_MARGIN {
            let normed: f32 = 1.0 - (pos_on_axis / BOUNDARY_MARGIN);
            BOUNDARY_STRENGTH * normed.powf(BOUNDARY_DECAY)
        }
        else if edge - pos_on_axis <= BOUNDARY_MARGIN {
            let normed: f32  = 1.0 - ((edge - pos_on_axis) / BOUNDARY_MARGIN);
            -BOUNDARY_STRENGTH * normed.powf(BOUNDARY_DECAY)
        }
        else {
            0.0
        };
    return force
    }

/// Combine x and y edge forces into a 2D boundary steering vector.
pub fn boundary_steer(starling: &Starling, width: f32, height: f32) -> Vec2 {
    return vec2(
        edge_push(starling.pos.x, width),
        edge_push(starling.pos.y, height),
    );
}

/// Hard clamp — safety net to keep starlings on screen.
pub fn clamp_to_screen(starling: &mut Starling, width: f32, height: f32) {
    starling.pos.x = starling.pos.x.clamp(0.0, width);
    starling.pos.y = starling.pos.y.clamp(0.0, height);
}
