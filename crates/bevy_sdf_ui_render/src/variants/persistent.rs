//! Reuse a transparent UI layer, never the underlying camera image.
use super::grid::Grid;
use bevy_math::{URect, UVec2};

/// Per-frame logical cache costs. Texture bytes exclude driver overhead.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    /// RGBA32F layer allocation.
    pub bytes: usize,
    /// Tiles regenerated, including cold misses.
    pub misses: usize,
    /// Previously valid tiles whose content changed.
    pub invalidated: usize,
    /// Physical pixels where the shape interpreter did not run.
    pub saved_pixels: usize,
}
pub(crate) struct Plan {
    pub regions: Vec<URect>,
    pub stats: Stats,
}

pub(crate) fn plan(g: Grid, dirty: &[bool], valid: bool, partial: bool) -> Plan {
    let size = g.tile(g.cols - 1, g.rows - 1).max;
    let pixels = size.x as usize * size.y as usize;
    let cells = (g.cols * g.rows) as usize;
    let valid = valid && dirty.len() == cells;
    let invalidated = if valid {
        dirty.iter().filter(|&&b| b).count()
    } else {
        0
    };
    let misses = if !valid || (!partial && invalidated > 0) {
        cells
    } else {
        invalidated
    };
    let mut regions = Vec::new();
    let mut saved_pixels = pixels;
    if misses == cells {
        regions.push(URect {
            min: UVec2::ZERO,
            max: size,
        });
        saved_pixels = 0;
    } else if misses != 0 {
        // Coalesce adjacent dirty tiles without covering clean neighbors.
        for y in 0..g.rows {
            let mut x = 0;
            let changed = |x| dirty[(g.cols * y + x) as usize];
            while x < g.cols {
                if !changed(x) {
                    x += 1;
                    continue;
                }
                let mut region = g.tile(x, y);
                x += 1;
                while x < g.cols && changed(x) {
                    region.max = g.tile(x, y).max;
                    x += 1;
                }
                saved_pixels -= region.width() as usize * region.height() as usize;
                regions.push(region);
            }
        }
    }
    Plan {
        regions,
        stats: Stats {
            bytes: pixels * 16,
            misses,
            invalidated,
            saved_pixels,
        },
    }
}
