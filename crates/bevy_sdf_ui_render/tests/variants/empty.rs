//! Exercise consecutive candidate tables on the same simulated target.
use super::grid::tiling as grid;
use super::tiled::direct;
#[path = "../../src/variants/empty.rs"]
mod skip;
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;
use grid::{Grid, Side};

#[test]
fn moving_and_removing_a_shape_reveals_current_backdrop() {
    let grid = Grid::new(UVec2::new(65, 35), Side::new(32).unwrap()).unwrap();
    let mut target = vec![0; 65 * 35];
    for (frame, cell) in [Some(0), Some(5), None].into_iter().enumerate() {
        let items: Vec<_> = cell
            .map(|id| {
                let p = grid.tile(id % 3, id / 3).min.as_vec2() + 0.5;
                Some(Rect::from_center_size(p, Vec2::splat(0.5)))
            })
            .into_iter()
            .collect();
        let table = direct::build(grid, Vec2::ZERO, &items, &[0][..items.len()], 64).unwrap();
        let stats = skip::count(grid, &table);
        let backdrop = frame + 1;
        for y in 0..35 {
            for x in 0..65 {
                let id = (y / 32) * 3 + x / 32;
                let empty = skip::is_empty(&table, id as usize);
                target[(y * 65 + x) as usize] = if empty { backdrop } else { 99 };
            }
        }
        let occupied = [1024, 3, 0][frame];
        assert_eq!(
            target.iter().filter(|&&c| c == backdrop).count(),
            65 * 35 - occupied
        );
        assert_eq!(
            stats,
            (if cell.is_some() { 5 } else { 6 }, 65 * 35 - occupied)
        );
    }
}
#[test]
fn full_and_uncertain_tiles_cannot_claim_an_exit() {
    let g = Grid::new(UVec2::new(33, 65), Side::new(32).unwrap()).unwrap();
    let index = direct::build(g, Vec2::ZERO, &[None], &[0], 64).unwrap();
    assert_eq!(skip::count(g, &index), (0, 0));
    for i in 0..6 {
        assert!(!skip::is_empty(&index, i));
    }
}
#[test]
fn empty_mode_is_opt_in_and_resets() {
    let mut mode = Experiment::select("o07-empty").unwrap();
    assert!(!mode.engaged());
    mode.restore();
    assert_eq!(mode.requested(), "untuned");
}
