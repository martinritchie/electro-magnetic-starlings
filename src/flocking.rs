//! The three classic flocking forces: separation, alignment, cohesion.

use macroquad::prelude::*;
use crate::config::{MAX_FORCE, SOFTENING};
use crate::starling::Starling;

/// Compute the combined flocking force for every starling.
///
/// For each starling, sums separation (1/√r repulsion), alignment (velocity matching),
/// and cohesion (centroid attraction) over its neighbours, then clamps to [`MAX_FORCE`].
pub fn compute_flocking_forces(starlings: &[Starling], neighbours: &[Vec<usize>]) -> Vec<Vec2> {
    let mut forces = vec![Vec2::ZERO; starlings.len()];

    for i in 0..neighbours.len() {
        let nbrs = &neighbours[i];
        if nbrs.is_empty() {
            continue;
        }

        let me = &starlings[i];
        let mut separation = Vec2::ZERO;
        let mut avg_vel = Vec2::ZERO;
        let mut avg_pos = Vec2::ZERO;

        for j_index in 0..nbrs.len() {
            let j = nbrs[j_index];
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

        let total = (separation + alignment + cohesion).clamp_length_max(MAX_FORCE);
        forces[i] = total;
    }

    return forces;
}
