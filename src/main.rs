//! Starling murmuration simulation using macroquad.
//!
//! The game loop lives here. All logic is delegated to modules:
//! - [`config`] — simulation constants
//! - [`starling`] — the [`Starling`] struct
//! - [`grid`] — spatial hash grid for neighbour lookups
//! - [`flocking`] — separation, alignment, and cohesion forces
//! - [`boundary`] — soft edge boundaries
//! - [`rendering`] — colour mapping

mod config;
mod starling;
mod grid;
mod flocking;
mod boundary;
mod rendering;

use macroquad::prelude::*;
use std::io::Write;
use std::process::{Child, Command, Stdio};

use config::{NUM_STARLINGS, PERCEPTION_RADIUS, CELL_SIZE, SPEED_DAMPING, STARLING_RADIUS, DT};
use starling::Starling;
use grid::SpatialGrid;
use flocking::compute_flocking_forces;
use boundary::{boundary_steer, clamp_to_screen};
use rendering::direction_to_color;

fn window_conf() -> Conf {
    return Conf {
        window_title: "Murmuration".to_string(),
        fullscreen: true,
        window_resizable: true,
        ..Default::default()
    };
}

#[macroquad::main(window_conf)]
async fn main() {
    let width = screen_width();
    let height = screen_height();

    // Spawn flock as a cluster with velocities pointing inward toward screen center
    let screen_center = vec2(width * 0.5, height * 0.5);
    let spread = 200.0;

    let mut starlings: Vec<Starling> = Vec::new();
    for _ in 0..NUM_STARLINGS {
        starlings.push(Starling::new_in_flock(screen_center, spread, screen_center, width, height));
    }

    let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); NUM_STARLINGS];
    let mut ffmpeg: Option<Child> = None;
    let mut recording_size: (u32, u32) = (0, 0);

    loop {
        // Graceful exit: finalize ffmpeg before quitting
        if is_quit_requested() {
            if let Some(mut proc) = ffmpeg.take() {
                drop(proc.stdin.take());
                proc.wait().ok();
            }
            break;
        }

        let width = screen_width();
        let height = screen_height();

        // Rebuild spatial grid with current screen dimensions
        let mut grid = SpatialGrid::new(width, height, CELL_SIZE);
        for i in 0..starlings.len() {
            grid.insert(i, starlings[i].pos);
        }

        // Find neighbours within perception radius
        let positions: Vec<Vec2> = starlings.iter().map(|s| s.pos).collect();
        for i in 0..starlings.len() {
            neighbours[i] =
                grid.find_within_radius(i, starlings[i].pos, &positions, PERCEPTION_RADIUS);
        }

        // Compute forces
        let flocking_forces = compute_flocking_forces(&starlings, &neighbours);

        // Update physics — all interactions are forces, then integrate
        for i in 0..starlings.len() {
            let boundary = boundary_steer(&starlings[i], width, height);

            // Speed regulation: a force that steers toward preferred speed
            let speed = starlings[i].vel.length();
            let speed_force = if speed > 0.001 {
                starlings[i].vel / speed * (starlings[i].preferred_speed - speed) * SPEED_DAMPING
            } else {
                Vec2::ZERO
            };

            let total_force = flocking_forces[i] + boundary + speed_force;
            starlings[i].vel += total_force * DT;
            let displacement = starlings[i].vel * DT;
            starlings[i].pos += displacement;
            clamp_to_screen(&mut starlings[i], width, height);
        }

        // Draw
        clear_background(Color::new(0.05, 0.05, 0.1, 1.0));
        for i in 0..starlings.len() {
            let s = &starlings[i];
            draw_circle(s.pos.x, s.pos.y, STARLING_RADIUS, direction_to_color(s.vel));
        }
        let recording = ffmpeg.is_some();
        let status = format!(
            "Starlings: {}  FPS: {}{}",
            NUM_STARLINGS,
            get_fps(),
            if recording { "  [REC]" } else { "  Press R to record" }
        );
        draw_text(&status, 10.0, 25.0, 20.0, if recording { RED } else { WHITE });

        // Toggle recording with R
        if is_key_pressed(KeyCode::R) {
            if let Some(mut proc) = ffmpeg.take() {
                drop(proc.stdin.take());
                proc.wait().ok();
            } else {
                let w = screen_width() as u32;
                let h = screen_height() as u32;
                recording_size = (w, h);
                ffmpeg = Command::new("ffmpeg")
                    .args([
                        "-y",
                        "-f", "rawvideo",
                        "-pix_fmt", "rgba",
                        "-s", &format!("{w}x{h}"),
                        "-r", "60",
                        "-i", "-",
                        "-vf", "vflip",
                        "-c:v", "libx264",
                        "-pix_fmt", "yuv420p",
                        "-crf", "23",
                        "-preset", "fast",
                        "-movflags", "+faststart",
                        "boids.mp4",
                    ])
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .ok();
            }
        }

        // Pipe frame to ffmpeg (skip if window resized mid-recording)
        if let Some(ref mut proc) = ffmpeg {
            let image = get_screen_data();
            let expected = recording_size.0 as usize * recording_size.1 as usize * 4;
            if image.bytes.len() == expected {
                if let Some(ref mut stdin) = proc.stdin {
                    if stdin.write_all(&image.bytes).is_err() {
                        ffmpeg = None;
                    }
                }
            }
        }

        next_frame().await;
    }
}
