//! Starling murmuration simulation.
//!
//! Everything except the window, input, and drawing lives in this library, so the
//! simulation can be tested and benchmarked without opening a window:
//! - [`config`] — simulation constants
//! - [`starling`] — the [`starling::Starling`] struct
//! - [`simulation`] — the flock and its per-frame update
//! - [`grid`] — spatial hash grid for neighbour lookups
//! - [`flocking`] — separation, alignment, and cohesion forces
//! - [`boundary`] — soft edge boundaries
//! - [`rendering`] — draws the flock on the GPU
//! - [`recording`] — video capture via ffmpeg

pub mod boundary;
pub mod config;
pub mod flocking;
pub mod grid;
pub mod recording;
pub mod rendering;
pub mod simulation;
pub mod starling;
