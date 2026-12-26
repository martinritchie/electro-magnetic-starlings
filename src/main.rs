//! Window, input, and drawing. The simulation itself lives in the library crate.

use macroquad::prelude::*;

use rust_boids::config::{NUM_STARLINGS, STARLING_RADIUS};
use rust_boids::recording::Recorder;
use rust_boids::rendering::direction_to_color;
use rust_boids::simulation::Simulation;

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
    let mut simulation = Simulation::new_vortex(NUM_STARLINGS, screen_width(), screen_height());
    let mut recorder = Recorder::default();

    loop {
        // Graceful exit: finalize the recording before quitting
        if is_quit_requested() {
            recorder.stop();
            break;
        }

        simulation.step(screen_width(), screen_height());
        draw(&simulation, recorder.is_recording());

        if is_key_pressed(KeyCode::R) {
            recorder.toggle();
        }
        recorder.capture_frame();

        next_frame().await;
    }
}

/// Draw the flock and the status line.
fn draw(simulation: &Simulation, recording: bool) {
    clear_background(Color::new(0.05, 0.05, 0.1, 1.0));
    for s in simulation.starlings() {
        draw_circle(s.pos.x, s.pos.y, STARLING_RADIUS, direction_to_color(s.vel));
    }

    let status = format!(
        "Starlings: {}  FPS: {}{}",
        simulation.starlings().len(),
        get_fps(),
        if recording { "  [REC]" } else { "  Press R to record" }
    );
    draw_text(&status, 10.0, 25.0, 20.0, if recording { RED } else { WHITE });
}
