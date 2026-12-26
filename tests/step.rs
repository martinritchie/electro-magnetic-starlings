//! Checks one simulation step against a slow reference written straight from
//! `docs/equations.md`: every pair is compared, with no grid.
//!
//! Only single steps are compared, within a tolerance. Optimisations may reorder
//! floating-point sums, and the flock is chaotic, so long runs diverge regardless.

use std::collections::HashMap;

use macroquad::prelude::*;
use rust_boids::config::*;
use rust_boids::simulation::Simulation;
use rust_boids::starling::Starling;

const WIDTH: f32 = 1920.0;
const HEIGHT: f32 = 1080.0;
const COUNT: usize = 500;
/// Allowed velocity error (px/s); typical speeds are around 100.
const VEL_TOLERANCE: f32 = 0.02;
const POS_TOLERANCE: f32 = 0.001;

/// Identifies a starling by its random behaviour parameters, which never change.
fn key(s: &Starling) -> [u32; 4] {
    [s.separation, s.cohesion, s.alignment, s.preferred_speed].map(f32::to_bits)
}

fn edge_force(x: f32, size: f32) -> f32 {
    if x <= BOUNDARY_MARGIN {
        BOUNDARY_STRENGTH * (1.0 - x / BOUNDARY_MARGIN).powf(BOUNDARY_DECAY)
    } else if size - x <= BOUNDARY_MARGIN {
        -BOUNDARY_STRENGTH * (1.0 - (size - x) / BOUNDARY_MARGIN).powf(BOUNDARY_DECAY)
    } else {
        0.0
    }
}

/// Expected (position, velocity) of starling `i` after one step.
fn reference_step(flock: &[Starling], i: usize) -> (Vec2, Vec2) {
    let me = &flock[i];
    let (mut separation, mut vel_sum, mut pos_sum) = (Vec2::ZERO, Vec2::ZERO, Vec2::ZERO);
    let mut n = 0.0;
    let mut others: Vec<&Starling> = flock.iter().enumerate()
        .filter(|(j, _)| *j != i)
        .map(|(_, other)| other)
        .collect();
    others.sort_by(|a, b| {
        me.pos.distance_squared(a.pos).total_cmp(&me.pos.distance_squared(b.pos))
    });
    for other in others.into_iter().take(NUM_NEIGHBOURS) {
        let d = me.pos - other.pos;
        let softened = (d.length_squared() + SOFTENING * SOFTENING).powf(0.25);
        separation += me.separation * d / d.length().max(0.001) / softened;
        vel_sum += other.vel;
        pos_sum += other.pos;
        n += 1.0;
    }

    let mut force = Vec2::ZERO;
    if n > 0.0 {
        force = separation
            + me.alignment * (vel_sum / n - me.vel)
            + me.cohesion * (pos_sum / n - me.pos);
        force = force.clamp_length_max(MAX_FORCE);
    }
    force += vec2(edge_force(me.pos.x, WIDTH), edge_force(me.pos.y, HEIGHT));
    let speed = me.vel.length();
    if speed > 0.001 {
        force += SPEED_DAMPING * (me.preferred_speed - speed) * me.vel / speed;
    }

    let vel = me.vel + force * DT;
    let pos = (me.pos + vel * DT).clamp(Vec2::ZERO, vec2(WIDTH, HEIGHT));
    (pos, vel)
}

#[test]
fn step_matches_brute_force_reference() {
    let mut simulation = Simulation::new(COUNT, WIDTH, HEIGHT);

    // Check along a run, to cover both the dense spawn cluster and the spread-out flock.
    for step in 0..=300 {
        if step % 50 != 0 {
            simulation.step(WIDTH, HEIGHT);
            continue;
        }
        let expected: Vec<(Vec2, Vec2)> = (0..COUNT)
            .map(|i| reference_step(simulation.starlings(), i))
            .collect();
        let keys: Vec<_> = simulation.starlings().iter().map(key).collect();
        simulation.step(WIDTH, HEIGHT);

        // A step can reorder the flock, so match starlings up by their personality.
        let after: HashMap<_, _> = simulation.starlings().iter().map(|s| (key(s), s)).collect();
        assert_eq!(after.len(), COUNT, "personalities must be unique");

        for (i, (key, (pos, vel))) in keys.iter().zip(expected).enumerate() {
            let s = after[key];
            assert!(
                s.vel.distance(vel) < VEL_TOLERANCE,
                "step {step}, starling {i}: velocity {} but expected {vel}", s.vel
            );
            assert!(
                s.pos.distance(pos) < POS_TOLERANCE,
                "step {step}, starling {i}: position {} but expected {pos}", s.pos
            );
        }
    }
}
