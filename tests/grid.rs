//! Checks the grid's nearest-neighbour search against sorting every starling by distance.

use macroquad::prelude::*;
use macroquad::rand::{gen_range, srand};
use rust_boids::grid::SpatialGrid;

const WIDTH: f32 = 800.0;
const HEIGHT: f32 = 450.0;

fn check(positions: &[Vec2], k: usize) {
    for cell_size in [10.0, 50.0, 130.0, 1000.0] {
        let mut grid = SpatialGrid::new(WIDTH, HEIGHT, cell_size);
        for (i, pos) in positions.iter().enumerate() {
            grid.insert(i, *pos);
        }
        for (i, pos) in positions.iter().enumerate() {
            let mut expected: Vec<usize> = (0..positions.len()).filter(|j| *j != i).collect();
            // Stable sort, so ties stay in index order.
            expected.sort_by(|a, b| {
                let (a, b) = (positions[*a], positions[*b]);
                pos.distance_squared(a).total_cmp(&pos.distance_squared(b))
            });
            expected.truncate(k);
            let found = grid.find_nearest(i, *pos, positions, k);
            assert_eq!(found, expected, "starling {i} at {pos}, cell size {cell_size}, k {k}");
        }
    }
}

fn scatter(count: usize, min: Vec2, max: Vec2) -> Vec<Vec2> {
    (0..count).map(|_| vec2(gen_range(min.x, max.x), gen_range(min.y, max.y))).collect()
}

#[test]
fn finds_nearest_when_evenly_spread() {
    srand(1);
    for k in [0, 1, 7, 20] {
        check(&scatter(300, Vec2::ZERO, vec2(WIDTH, HEIGHT)), k);
    }
}

#[test]
fn finds_nearest_across_empty_space() {
    srand(2);
    let mut positions = scatter(100, Vec2::ZERO, vec2(20.0, 20.0));
    positions.extend(scatter(3, vec2(780.0, 430.0), vec2(WIDTH, HEIGHT)));
    check(&positions, 7);
}

#[test]
fn handles_small_flocks_and_ties() {
    check(&[], 7);
    check(&[vec2(5.0, 5.0)], 7);
    check(&[vec2(5.0, 5.0), vec2(700.0, 400.0), vec2(5.0, 5.0)], 7);
    check(&vec![vec2(100.0, 100.0); 20], 7);
}

/// Shrinking the window leaves starlings outside the grid until they are next clamped.
#[test]
fn finds_nearest_outside_the_grid() {
    srand(3);
    check(&scatter(300, vec2(-200.0, -200.0), vec2(WIDTH + 400.0, HEIGHT + 400.0)), 7);
}
