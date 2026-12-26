//! Spatial hash grid for fast nearest-neighbour lookups.
//!
//! Divides the screen into cells of size `CELL_SIZE`. Each cell stores
//! the indices of the starlings it contains. To find the nearest neighbours,
//! cells are searched in square rings, working outward from the query position
//! until no unsearched cell could hold anything closer.

use macroquad::prelude::*;

/// A uniform grid that maps 2D positions to cell buckets.
pub struct SpatialGrid {
    cell_size: f32,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<usize>>,
}

impl SpatialGrid {
    /// Create a grid covering `width × height` with the given cell size.
    pub fn new(width: f32, height: f32, cell_size: f32) -> SpatialGrid {
        let cols = (width / cell_size).ceil() as usize + 1;
        let rows = (height / cell_size).ceil() as usize + 1;
        let grid = SpatialGrid {
            cell_size,
            cols,
            rows,
            cells: vec![Vec::new(); cols * rows],
        };
        return grid;
    }

    /// Insert a starling index into the cell containing `pos`.
    pub fn insert(&mut self, index: usize, pos: Vec2) {
        let (col, row) = self.cell_coords(pos);
        self.cells[row * self.cols + col].push(index);
    }

    /// Return the `k` starlings nearest to `pos`, closest first, excluding `index` itself.
    ///
    /// Ties are broken by index, so the result doesn't depend on the cell size.
    /// Returns fewer than `k` only if there aren't enough other starlings.
    pub fn find_nearest(
        &self,
        index: usize,
        pos: Vec2,
        positions: &[Vec2],
        k: usize,
    ) -> Vec<usize> {
        if k == 0 {
            return Vec::new();
        }
        let (col, row) = self.cell_coords(pos);
        let (col, row) = (col as i32, row as i32);
        let (cols, rows) = (self.cols as i32, self.rows as i32);

        // The best candidates so far as (squared distance, index), closest first.
        let mut nearest: Vec<(f32, usize)> = Vec::with_capacity(k + 1);

        for ring in 0..cols.max(rows) {
            for r in (row - ring).max(0)..=(row + ring).min(rows - 1) {
                // The top and bottom of the ring are full rows; in between, only the two ends.
                let full_row = (r - row).abs() == ring;
                let step = if full_row { 1 } else { 2 * ring };
                for c in (col - ring..=col + ring).step_by(step as usize) {
                    if c >= 0 && c < cols {
                        let cell = &self.cells[r as usize * self.cols + c as usize];
                        keep_nearest(&mut nearest, k, cell, index, pos, positions);
                    }
                }
            }

            // Everything closer than the edge of the searched block has now been seen.
            let edge = self.distance_to_block_edge(pos, col, row, ring);
            if nearest.len() == k && edge > 0.0 && nearest[k - 1].0 < edge * edge {
                break;
            }
        }

        return nearest.into_iter().map(|(_, idx)| idx).collect();
    }

    /// Distance from `pos` to the closest side of the block of cells reaching `ring` cells
    /// out from (`col`, `row`). Negative if `pos` is outside the block.
    fn distance_to_block_edge(&self, pos: Vec2, col: i32, row: i32, ring: i32) -> f32 {
        let min = vec2((col - ring) as f32, (row - ring) as f32) * self.cell_size;
        let max = vec2((col + ring + 1) as f32, (row + ring + 1) as f32) * self.cell_size;
        return (pos - min).min_element().min((max - pos).min_element());
    }

    /// Map a world position to grid (col, row), clamped to grid bounds.
    fn cell_coords(&self, pos: Vec2) -> (usize, usize) {
        let col = (pos.x / self.cell_size).floor().max(0.0) as usize;
        let row = (pos.y / self.cell_size).floor().max(0.0) as usize;
        let col = col.min(self.cols - 1);
        let row = row.min(self.rows - 1);
        return (col, row);
    }
}

/// Merge the starlings in `cell` into `nearest`, keeping the closest `k` in sorted order.
fn keep_nearest(
    nearest: &mut Vec<(f32, usize)>,
    k: usize,
    cell: &[usize],
    index: usize,
    pos: Vec2,
    positions: &[Vec2],
) {
    for &idx in cell {
        if idx == index {
            continue;
        }
        let candidate = (pos.distance_squared(positions[idx]), idx);
        if nearest.len() == k {
            if candidate >= nearest[k - 1] {
                continue;
            }
            nearest.pop();
        }
        let slot = nearest.partition_point(|other| *other < candidate);
        nearest.insert(slot, candidate);
    }
}
