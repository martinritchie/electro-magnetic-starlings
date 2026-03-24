//! Spatial hash grid for O(n) expected-time neighbour lookups.
//!
//! Divides the screen into cells of size `CELL_SIZE`. Each cell stores
//! the indices of the starlings it contains. To find neighbours within a radius,
//! only the 3×3 block of surrounding cells needs to be checked.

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

    /// Return all starling indices within `radius` of `pos`, excluding `index` itself.
    ///
    /// Only checks the 3×3 neighbourhood of cells around the query position.
    pub fn find_within_radius(
        &self,
        index: usize,
        pos: Vec2,
        positions: &[Vec2],
        radius: f32,
    ) -> Vec<usize> {
        let r_sq = radius * radius;
        let (col, row) = self.cell_coords(pos);
        let mut result: Vec<usize> = Vec::new();

        for dr in -1..=1 {
            for dc in -1..=1 {
                let r: i32 = row as i32 + dr;
                let c: i32 = col as i32 + dc;

                if r < 0 || r >= self.rows as i32 || c < 0 || c >= self.cols as i32 {
                    continue;
                }

                let cell_index = r as usize * self.cols + c as usize;
                for idx in &self.cells[cell_index] {
                    if *idx != index && pos.distance_squared(positions[*idx]) < r_sq {
                        result.push(*idx);
                    }
                }
            }
        }

        return result;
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
