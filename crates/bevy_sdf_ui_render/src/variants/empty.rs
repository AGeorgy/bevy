//! Count globally empty ranges in the current direct-address table. A
//! draw-local interval can be empty even when another draw paints the tile.
use super::grid::{Grid, TileIndex};

pub(super) fn is_empty(table: &TileIndex, cell: usize) -> bool {
    let offset = |i: usize| table.words[i / 4][i % 4];
    offset(cell) == offset(cell + 1)
}

pub(super) fn count(grid: Grid, table: &TileIndex) -> (usize, usize) {
    let mut cells = 0;
    let mut pixels = 0;
    for y in 0..grid.rows {
        for x in 0..grid.cols {
            if is_empty(table, (y * grid.cols + x) as usize) {
                let tile = grid.tile(x, y);
                cells += 1;
                pixels += tile.width() as usize * tile.height() as usize;
            }
        }
    }
    (cells, pixels)
}
