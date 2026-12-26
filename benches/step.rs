//! Headless timing of `Simulation::step`.
//!
//! Run with `cargo bench`, or `cargo bench -- 2000 5000` to choose flock sizes.

use std::time::Instant;

use macroquad::math::vec2;
use macroquad::rand::{gen_range, srand};
use rust_boids::config::{PERCEPTION_RADIUS, SPAWN_SPREAD};
use rust_boids::simulation::Simulation;
use rust_boids::starling::Starling;

const WIDTH: f32 = 1920.0;
const HEIGHT: f32 = 1080.0;
/// Starling-steps to spend on each of warm-up and timing, so large flocks run fewer steps.
///
/// Step counts depend only on flock size, never on elapsed time, so that a faster
/// version of the code is timed over the same part of the simulation.
const STARLING_STEPS: usize = 1_000_000;

fn main() {
    // Cargo passes flags such as `--bench`; only the numbers are flock sizes.
    let mut counts: Vec<usize> = std::env::args().filter_map(|a| a.parse().ok()).collect();
    if counts.is_empty() {
        counts = vec![1_000, 10_000, 50_000];
    }

    println!("{WIDTH}x{HEIGHT}");
    println!(
        "{:>10} {:>12} {:>12} {:>12} {:>8} {:>12}",
        "starlings", "median ms", "min ms", "max ms", "steps", "neighbours"
    );
    for count in counts {
        bench(count);
    }
}

/// Spawn a flock spread over the middle half of each axis.
///
/// The normal spawn cluster is unrealistically dense for large flocks, and slow to
/// disperse. This starts close to the density that 10,000 starlings settle at.
fn spread_out_flock(count: usize) -> Simulation {
    let center = vec2(WIDTH * 0.5, HEIGHT * 0.5);
    let starlings = (0..count)
        .map(|_| {
            let mut s = Starling::new_in_flock(center, SPAWN_SPREAD, center, WIDTH, HEIGHT);
            s.pos = vec2(
                gen_range(WIDTH * 0.25, WIDTH * 0.75),
                gen_range(HEIGHT * 0.25, HEIGHT * 0.75),
            );
            s
        })
        .collect();
    Simulation::from_starlings(starlings)
}

fn bench(count: usize) {
    srand(0);
    let warmup_steps = (STARLING_STEPS / count).clamp(10, 300);
    let timed_steps = (STARLING_STEPS / count).clamp(20, 1000);

    let mut simulation = spread_out_flock(count);
    for _ in 0..warmup_steps {
        simulation.step(WIDTH, HEIGHT);
    }

    let mut times: Vec<f64> = Vec::new();
    for _ in 0..timed_steps {
        let start = Instant::now();
        simulation.step(WIDTH, HEIGHT);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);

    println!(
        "{:>10} {:>12.3} {:>12.3} {:>12.3} {:>8} {:>12.1}",
        count,
        times[times.len() / 2],
        times[0],
        times[times.len() - 1],
        times.len(),
        mean_neighbours(&simulation),
    );
}

/// Average number of starlings within perception radius: the main driver of step cost.
fn mean_neighbours(simulation: &Simulation) -> f64 {
    let flock = simulation.starlings();
    let r_sq = PERCEPTION_RADIUS * PERCEPTION_RADIUS;
    // Sampled, since checking every pair is slow for large flocks.
    let sample = flock.iter().step_by((flock.len() / 1000).max(1));
    let (mut total, mut sampled) = (0, 0);
    for a in sample {
        let seen = flock.iter().filter(|b| a.pos.distance_squared(b.pos) < r_sq).count();
        total += seen - 1; // exclude itself
        sampled += 1;
    }
    total as f64 / sampled as f64
}
