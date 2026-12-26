//! Simulation constants.

/// Number of starlings in the simulation.
pub const NUM_STARLINGS: usize = 100_000;
/// How many of its nearest neighbours each starling follows, however far away they are.
/// Field studies of starlings suggest six or seven.
pub const NUM_NEIGHBOURS: usize = 7;
/// Average number of starlings per grid cell; the cell size is chosen to match.
/// Affects speed only, not which neighbours are found.
pub const STARLINGS_PER_CELL: f32 = 1.0;
/// Steps between re-sorting the flock by position, which keeps memory access fast.
pub const SORT_INTERVAL: usize = 20;

/// Half-width of the square the flock spawns in (px).
pub const SPAWN_SPREAD: f32 = 200.0;
/// Inner and outer radius of the vortex start, as fractions of the screen height.
pub const VORTEX_INNER: f32 = 0.15;
pub const VORTEX_OUTER: f32 = 0.25;

// --- Flocking forces ---

/// Separation strength — repulsion F ∝ 1/√r.
pub const SEPARATION: f32 = 200.0;
/// Softening to prevent singularity when starlings overlap.
pub const SOFTENING: f32 = 0.00001;
/// Cohesion strength — pull toward neighbour centroid.
pub const COHESION: f32 = 20.0;
/// Alignment strength — match neighbours' velocity.
pub const ALIGNMENT_STR: f32 = 10.0;

/// Target speed each starling regulates toward (px/s).
pub const PREFERRED_SPEED: f32 = 200.0;
/// How strongly starlings regulate toward preferred speed.
pub const SPEED_DAMPING: f32 = 100.0;
/// Maximum magnitude of the combined flocking force.
pub const MAX_FORCE: f32 = 1000.0;
/// Per-starling parameter variation — each starling jitters its own
/// separation, cohesion, alignment, and speed by ±`JITTER`.
pub const JITTER: f32 = 0.4;

// --- Boundary ---

/// Width of the soft boundary margin zone (px).
pub const BOUNDARY_MARGIN: f32 = 300.0;
/// Peak boundary repulsion force.
pub const BOUNDARY_STRENGTH: f32 = 1000.0;
/// Boundary ramp exponent: 1 = linear, 2 = quadratic, etc.
pub const BOUNDARY_DECAY: f32 = 1.0;

// --- Rendering / integration ---

/// Draw radius for each starling (px).
pub const STARLING_RADIUS: f32 = 2.0;
/// Fixed timestep (~60 fps).
pub const DT: f32 = 0.016;
