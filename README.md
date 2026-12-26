## From Coulomb Repulsion to Flocks of Starlings

![Murmuration](docs/murmuration.gif)

When studying I had a worksheet on modelling Coulomb repulsion in C++. I thought it would be interesting to adapt this in an attempt to model starling murmurations. This library, my first Rust project, is the result of a couple of days hacking with Claude. Claude is an invaluable learning aid and until I become more familiar with Rust, a key enabler. 

### Motivation

The force between two electrically charged particles, separated by distance $d$ is proportional to:  $1/\sqrt{d}$. As  $F = ma$ and assuming unit mass one may write:

$$\ddot{\mathbf{x}}_i = \sum_{j \neq i} \frac{\mathbf{x}_i - \mathbf{x}_j}{|\mathbf{x}_i - \mathbf{x}_j|} \cdot \frac{1}{\sqrt{|\mathbf{x}_i - \mathbf{x}_j|}}$$

In practice a softening term $\varepsilon$ prevents the singularity when two particles overlap: the denominator becomes $(d^2 + \varepsilon^2)^{1/4}$.

This repulsive force alone produces an expanding gas of particles — interesting, but not a murmuration. To get flocking behaviour we borrow the three rules from Craig Reynolds' classic Boids model:

- **Separation** — the Coulomb-like repulsion above
- **Alignment** — each starling steers toward the average heading of its neighbours
- **Cohesion** — each starling steers toward the centroid of its neighbours

The balance of these three forces — repulsion pushing apart, alignment synchronising direction, and cohesion pulling together — is what produces the emergent flocking patterns seen in real starling murmurations.

### Running

```bash
cargo run --release
```

Press **R** to start/stop recording to `boids.mp4` (requires `ffmpeg` on PATH). The simulation runs fullscreen with 100,000 starlings, set by `NUM_STARLINGS` in `config.rs`.

### Testing and benchmarking

Neither needs a window:

```bash
cargo test
cargo bench                  # 1,000, 10,000 and 50,000 starlings
cargo bench -- 2000 5000     # choose your own flock sizes
```

### Project structure

| File | Purpose |
|------|---------|
| `config.rs` | All simulation constants in one place |
| `starling.rs` | The `Starling` struct and initial flock spawning |
| `flocking.rs` | Separation, alignment, and cohesion forces |
| `boundary.rs` | Soft edge repulsion + hard clamp |
| `grid.rs` | Spatial hash grid for nearest-neighbour lookups |
| `rendering.rs` | Draws the flock on the GPU in one draw call |
| `simulation.rs` | The `Simulation` struct: neighbours → forces → integrate |
| `recording.rs` | Video capture via `ffmpeg` |
| `main.rs` | Window, input, and drawing |

See [docs/equations.md](docs/equations.md) for the full equations of motion.
