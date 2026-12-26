# Starling Murmuration — Equations of Motion

## State

Each starling $i$ has state:

$$\mathbf{x}_i \in \mathbb{R}^2 \quad \text{(position)}, \qquad \mathbf{v}_i \in \mathbb{R}^2 \quad \text{(velocity)}$$

and per-starling personality parameters $(\sigma_i, \alpha_i, \gamma_i, s_i^*)$ drawn once at initialisation from jittered global defaults:

$$\sigma_i = \sigma_0 \cdot U(1 - J,\; 1 + J), \qquad \text{etc.}$$

where $J$ is the jitter fraction and $U(a,b)$ is uniform on $[a, b]$.

---

## Neighbourhood

Starling $i$ interacts with its $k$ nearest neighbours, however far away they are:

$$\mathcal{N}_i = \text{the } k \text{ starlings } j \neq i \text{ with the smallest } \|\mathbf{x}_j - \mathbf{x}_i\|$$

This is a *topological* neighbourhood: field studies of starlings suggest that each bird tracks its nearest six or seven neighbours, rather than everything within a fixed distance.

Computed via a spatial hash grid, searched in rings outward from starling $i$ until no unsearched cell could hold a closer neighbour.

---

## Flocking Forces

For starling $i$ with $|\mathcal{N}_i| = n_i > 0$:

### Separation

A repulsive force that prevents crowding. Uses a $1/\sqrt{r}$ falloff with a softening parameter $\varepsilon$ to prevent singularities:

$$\mathbf{F}_i^{\text{sep}} = \sigma_i \sum_{j \in \mathcal{N}_i} \frac{\hat{\mathbf{d}}_{ij}}{\left( d_{ij}^2 + \varepsilon^2 \right)^{1/4}}$$

where $\mathbf{d}_{ij} = \mathbf{x}_i - \mathbf{x}_j$, $\;d_{ij} = \|\mathbf{d}_{ij}\|$, and $\hat{\mathbf{d}}_{ij} = \mathbf{d}_{ij} / \max(d_{ij},\, 0.001)$.

> **Note:** The $1/4$ exponent comes from $1 / \sqrt{\sqrt{d^2 + \varepsilon^2}}$, which is the softened form of $1/\sqrt{d}$.

### Alignment

A velocity-matching force that steers starling $i$ toward the mean velocity of its neighbours:

$$\mathbf{F}_i^{\text{align}} = \alpha_i \left( \bar{\mathbf{v}}_i - \mathbf{v}_i \right), \qquad \bar{\mathbf{v}}_i = \frac{1}{n_i} \sum_{j \in \mathcal{N}_i} \mathbf{v}_j$$

### Cohesion

A position-centering force that steers starling $i$ toward the centroid of its neighbours:

$$\mathbf{F}_i^{\text{coh}} = \gamma_i \left( \bar{\mathbf{x}}_i - \mathbf{x}_i \right), \qquad \bar{\mathbf{x}}_i = \frac{1}{n_i} \sum_{j \in \mathcal{N}_i} \mathbf{x}_j$$

### Force clamping

The combined flocking force is clamped to a maximum magnitude:

$$\mathbf{F}_i^{\text{flock}} = \text{clamp}\!\left( \mathbf{F}_i^{\text{sep}} + \mathbf{F}_i^{\text{align}} + \mathbf{F}_i^{\text{coh}},\; F_{\max} \right)$$

where $\text{clamp}(\mathbf{F}, F_{\max}) = \mathbf{F} \cdot \min\!\left(1,\; F_{\max} / \|\mathbf{F}\|\right)$.

---

## Speed Regulation

Rather than hard-normalising velocity (which would discard force accumulation), a damping force steers each starling's speed toward its preferred speed $s_i^*$:

$$\mathbf{F}_i^{\text{speed}} = \lambda \left( s_i^* - \|\mathbf{v}_i\| \right) \hat{\mathbf{v}}_i$$

where $\lambda$ is the speed damping constant and $\hat{\mathbf{v}}_i = \mathbf{v}_i / \|\mathbf{v}_i\|$.

This acts like a 1D spring on the speed axis: it decelerates starlings going too fast and accelerates those going too slow, without altering direction.

---

## Boundary Force

A soft repulsive force near screen edges. Applied independently per axis. For the $x$-axis with screen width $W$ and margin $M$:

$$F_x^{\text{boundary}} = \begin{cases}
+B \left(1 - \dfrac{x}{M}\right)^\beta & \text{if } x \leq M \\[8pt]
-B \left(1 - \dfrac{W - x}{M}\right)^\beta & \text{if } W - x \leq M \\[8pt]
0 & \text{otherwise}
\end{cases}$$

where $B$ is the boundary strength and $\beta$ is the decay exponent ($\beta = 1$ gives linear ramp, $\beta = 2$ quadratic, etc.). The $y$-axis is identical with height $H$.

A hard clamp $\mathbf{x}_i \in [0, W] \times [0, H]$ acts as a safety net after integration.

---

## Integration (Symplectic Euler)

All forces are summed and integrated with a fixed timestep $\Delta t$:

$$\mathbf{v}_i^{n+1} = \mathbf{v}_i^n + \left( \mathbf{F}_i^{\text{flock}} + \mathbf{F}_i^{\text{boundary}} + \mathbf{F}_i^{\text{speed}} \right) \Delta t$$

$$\mathbf{x}_i^{n+1} = \mathbf{x}_i^n + \mathbf{v}_i^{n+1} \, \Delta t$$

> Velocity is updated first, then the *new* velocity is used to advance position. This conserves a shadow Hamiltonian, making it more stable than forward Euler for oscillatory systems like cohesion springs.

---

## Parameter Table

| Symbol | Config name | Default | Description |
|--------|-------------|---------|-------------|
| $N$ | `NUM_STARLINGS` | 100,000 | Number of starlings |
| — | `SPAWN_SPREAD` | 200.0 | Half-width of the cluster start (px) |
| — | `VORTEX_INNER`, `VORTEX_OUTER` | 0.15, 0.25 | Radii of the vortex start (fraction of screen height) |
| $k$ | `NUM_NEIGHBOURS` | 7 | Nearest neighbours each starling follows |
| — | `STARLINGS_PER_CELL` | 1.0 | Average starlings per grid cell, which sets the cell size; affects speed only |
| — | `SORT_INTERVAL` | 20 | Steps between sorting starlings by position in memory; affects speed only |
| $\sigma_0$ | `SEPARATION` | 200.0 | Separation strength |
| $\varepsilon$ | `SOFTENING` | 0.00001 | Softening to prevent $1/0$ |
| $\gamma_0$ | `COHESION` | 20.0 | Cohesion strength |
| $\alpha_0$ | `ALIGNMENT_STR` | 10.0 | Alignment strength |
| $s^*_0$ | `PREFERRED_SPEED` | 200.0 | Target speed (px/s) |
| $\lambda$ | `SPEED_DAMPING` | 100.0 | Speed regulation strength |
| $F_{\max}$ | `MAX_FORCE` | 1000.0 | Flocking force clamp |
| $J$ | `JITTER` | 0.4 | Per-starling parameter variation |
| $M$ | `BOUNDARY_MARGIN` | 300.0 | Edge margin (px) |
| $B$ | `BOUNDARY_STRENGTH` | 1000.0 | Boundary force magnitude |
| $\beta$ | `BOUNDARY_DECAY` | 1.0 | Boundary ramp exponent |
| — | `STARLING_RADIUS` | 2.0 | Draw radius per starling (px) |
| $\Delta t$ | `DT` | 0.016 | Timestep (~60fps) |
