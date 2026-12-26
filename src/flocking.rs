//! The three classic flocking forces: separation, alignment, cohesion.

use macroquad::prelude::*;
use rayon::prelude::*;
use crate::config::{MAX_FORCE, SOFTENING};
use crate::starling::Starling;

/// Compute the combined flocking force for every starling, in parallel.
pub fn compute_flocking_forces(starlings: &[Starling], neighbours: &[Vec<usize>]) -> Vec<Vec2> {
    return starlings
        .par_iter()
        .zip(neighbours)
        .map(|(me, nbrs)| flocking_force(me, nbrs, starlings))
        .collect();
}

/// Compute the combined flocking force on one starling.
///
/// Sums separation (1/√r repulsion), alignment (velocity matching), and cohesion
/// (centroid attraction) over its neighbours, then clamps to [`MAX_FORCE`].
fn flocking_force(me: &Starling, nbrs: &[usize], starlings: &[Starling]) -> Vec2 {
    if nbrs.is_empty() {
        return Vec2::ZERO;
    }

    let mut separation = Vec2::ZERO;
    let mut avg_vel = Vec2::ZERO;
    let mut avg_pos = Vec2::ZERO;

    for &j in nbrs {
        let diff = me.pos - starlings[j].pos;
        let dist = diff.length();

        // F ∝ 1/√r with softening to prevent blowup at r ≈ 0
        let softened = (dist * dist + SOFTENING * SOFTENING).sqrt();
        separation += diff / dist.max(0.001) * me.separation / softened.sqrt();

        avg_vel += starlings[j].vel;
        avg_pos += starlings[j].pos;
    }

    let n = nbrs.len() as f32;
    avg_vel /= n;
    avg_pos /= n;

    let alignment = (avg_vel - me.vel) * me.alignment;
    let cohesion = (avg_pos - me.pos) * me.cohesion;

    return (separation + alignment + cohesion).clamp_length_max(MAX_FORCE);
}
