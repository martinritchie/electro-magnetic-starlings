//! Video recording — pipes raw frames to an `ffmpeg` child process.

use std::io::Write;
use std::process::{Child, Command, Stdio};

use macroquad::prelude::*;

/// File each recording is written to (overwritten if it exists).
const OUTPUT_PATH: &str = "boids.mp4";

/// Records the screen to [`OUTPUT_PATH`] while active.
#[derive(Default)]
pub struct Recorder {
    ffmpeg: Option<Child>,
    size: (u32, u32),
}

impl Recorder {
    /// Whether a recording is in progress.
    pub fn is_recording(&self) -> bool {
        return self.ffmpeg.is_some();
    }

    /// Stop if recording, otherwise start.
    pub fn toggle(&mut self) {
        if self.is_recording() {
            self.stop();
        } else {
            self.start(screen_width() as u32, screen_height() as u32);
        }
    }

    /// Launch ffmpeg for `w × h` frames. Stays stopped if ffmpeg can't be launched.
    fn start(&mut self, w: u32, h: u32) {
        self.size = (w, h);
        self.ffmpeg = Command::new("ffmpeg")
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
                OUTPUT_PATH,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok();
    }

    /// Close ffmpeg's input and wait for it to finalise the file. Does nothing if not recording.
    pub fn stop(&mut self) {
        if let Some(mut proc) = self.ffmpeg.take() {
            drop(proc.stdin.take());
            proc.wait().ok();
        }
    }

    /// Send the current screen to ffmpeg, if recording.
    ///
    /// Skips the frame if the window was resized mid-recording.
    pub fn capture_frame(&mut self) {
        let Some(proc) = &mut self.ffmpeg else {
            return;
        };
        let image = get_screen_data();
        let expected = self.size.0 as usize * self.size.1 as usize * 4;
        if image.bytes.len() != expected {
            return;
        }
        if let Some(stdin) = &mut proc.stdin {
            if stdin.write_all(&image.bytes).is_err() {
                self.ffmpeg = None;
            }
        }
    }
}
