//! The flock and its per-frame update: neighbours → forces → integrate.

use macroquad::prelude::*;
use rayon::prelude::*;

use crate::boundary::{boundary_steer, clamp_to_screen};
use crate::config::{
    DT, NUM_NEIGHBOURS, SORT_INTERVAL, SPAWN_SPREAD, SPEED_DAMPING, STARLINGS_PER_CELL,
    VORTEX_INNER, VORTEX_OUTER,
};
use crate::flocking::compute_flocking_forces;
use crate::grid::SpatialGrid;
use crate::starling::Starling;

/// A flock of starlings, advanced one fixed timestep at a time.
pub struct Simulation {
    starlings: Vec<Starling>,
    /// `neighbours[i]` holds the indices of the starlings that `i` follows.
    neighbours: Vec<Vec<usize>>,
    steps: usize,
}

impl Simulation {
    /// Spawn `count` starlings as a cluster in the middle of a `width × height` screen,
    /// with velocities pointing inward.
    pub fn new(count: usize, width: f32, height: f32) -> Simulation {
        let center = vec2(width * 0.5, height * 0.5);
        let starlings = (0..count)
            .map(|_| Starling::new_in_flock(center, SPAWN_SPREAD, center, width, height))
            .collect();
        return Simulation::from_starlings(starlings);
    }

    /// Spawn `count` starlings in a ring around the middle of a `width × height` screen,
    /// all circling the same way.
    pub fn new_vortex(count: usize, width: f32, height: f32) -> Simulation {
        let center = vec2(width * 0.5, height * 0.5);
        let (inner, outer) = (VORTEX_INNER * height, VORTEX_OUTER * height);
        let starlings = (0..count)
            .map(|_| {
                let outward = Vec2::from_angle(rand::gen_range(0.0, std::f32::consts::TAU));
                // Square root of a uniform squared radius spreads starlings evenly over the ring
                let radius = rand::gen_range(inner * inner, outer * outer).sqrt();
                Starling::new(center + outward * radius, outward.perp())
            })
            .collect();
        return Simulation::from_starlings(starlings);
    }

    /// Start from an existing set of starlings.
    pub fn from_starlings(starlings: Vec<Starling>) -> Simulation {
        let neighbours = vec![Vec::new(); starlings.len()];
        return Simulation { starlings, neighbours, steps: 0 };
    }

    /// The current state of every starling. Their order changes as the simulation runs.
    pub fn starlings(&self) -> &[Starling] {
        return &self.starlings;
    }

    /// Advance by one timestep [`DT`] within a `width × height` screen.
    ///
    /// All flocking forces are computed before any starling moves.
    pub fn step(&mut self, width: f32, height: f32) {
        if self.steps % SORT_INTERVAL == 0 {
            self.sort_by_position(width, height);
        }
        self.steps += 1;

        self.find_neighbours(width, height);
        let flocking_forces = compute_flocking_forces(&self.starlings, &self.neighbours);
        self.integrate(&flocking_forces, width, height);
    }

    /// Reorder the flock by grid cell, so starlings that are close on screen are close in memory.
    ///
    /// Neighbour searches then mostly read data that is already in the CPU cache.
    fn sort_by_position(&mut self, width: f32, height: f32) {
        let cell_size = cell_size(self.starlings.len(), width, height);
        self.starlings.par_sort_by_key(|s| {
            ((s.pos.y / cell_size) as u32, (s.pos.x / cell_size) as u32)
        });
    }

    /// Rebuild the grid and find every starling's [`NUM_NEIGHBOURS`] nearest neighbours.
    fn find_neighbours(&mut self, width: f32, height: f32) {
        let positions: Vec<Vec2> = self.starlings.iter().map(|s| s.pos).collect();

        let mut grid = SpatialGrid::new(width, height, cell_size(positions.len(), width, height));
        for (i, pos) in positions.iter().enumerate() {
            grid.insert(i, *pos);
        }
        self.neighbours.par_iter_mut().enumerate().for_each(|(i, neighbours)| {
            *neighbours = grid.find_nearest(i, positions[i], &positions, NUM_NEIGHBOURS);
        });
    }

    /// Add boundary and speed forces to the flocking forces, then update velocity and position.
    fn integrate(&mut self, flocking_forces: &[Vec2], width: f32, height: f32) {
        for (starling, flocking) in self.starlings.iter_mut().zip(flocking_forces) {
            let boundary = boundary_steer(starling, width, height);
            let total_force = *flocking + boundary + speed_force(starling);

            starling.vel += total_force * DT;
            starling.pos += starling.vel * DT;
            clamp_to_screen(starling, width, height);
        }
    }
}

/// Grid cell size (px) that averages [`STARLINGS_PER_CELL`] over the screen.
///
/// Crowded screens get smaller cells, so each neighbour search checks a similar
/// number of starlings however many there are.
fn cell_size(count: usize, width: f32, height: f32) -> f32 {
    let area_per_starling = width * height / count.max(1) as f32;
    // At least 1px, so a zero-sized window can't give zero-sized cells
    return (STARLINGS_PER_CELL * area_per_starling).sqrt().max(1.0);
}

/// Speed regulation: a force that steers toward the starling's preferred speed.
fn speed_force(starling: &Starling) -> Vec2 {
    let speed = starling.vel.length();
    if speed > 0.001 {
        starling.vel / speed * (starling.preferred_speed - speed) * SPEED_DAMPING
    } else {
        Vec2::ZERO
    }
}
