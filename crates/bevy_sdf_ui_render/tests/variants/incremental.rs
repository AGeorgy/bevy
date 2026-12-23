//! Pixel damage and tile membership are independent decisions.
use super::{
    dirty::tracking::Cache,
    grid::tiling::{Grid, Side},
    tiled::direct,
};
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;

#[test]
fn recolor_and_in_cell_edits_do_not_rebuild_membership() {
    let mut cache = Cache::default();
    cache.selective = true;
    let grid = Grid::new(UVec2::new(128, 64), Side::new(32).unwrap()).unwrap();
    let a = Some(Rect::new(4., 4., 48., 19.));
    let b = Some(Rect::new(6., 4., 54., 21.));
    let c = Some(Rect::new(37., 4., 75., 16.));
    let mut step = |bounds: &[Option<Rect>], ids: &[usize], change: Option<usize>, dirty, edits| {
        let (actual, stats) = cache
            .update(grid, Vec2::ZERO, bounds, ids, 256, |i| change == Some(i))
            .unwrap();
        let full = direct::build(grid, Vec2::ZERO, bounds, ids, 256).unwrap();
        assert_eq!(actual.words, full.words);
        assert_eq!(stats.dirty_tiles, dirty);
        assert_eq!(stats.edits, edits);
    };
    step(&[a, a], &[0, 4], None, 8, 4);
    step(&[a, a], &[0, 4], Some(0), 2, 0); // material
    step(&[b, a], &[0, 4], Some(0), 2, 0); // transform or geometry inside the same cells
    step(&[c, a], &[0, 4], Some(0), 3, 2); // leave one cell and enter one
    step(&[a, c], &[0, 4], None, 3, 4); // reorder
    step(&[a, None], &[0, 4], Some(1), 8, 6); // shading becomes unbounded
    step(&[a, None], &[0, 4], Some(1), 8, 0); // change light intensity
    step(&[a], &[0], None, 8, 8);
    step(&[a], &[0], None, 0, 0);
}

#[test]
fn shifting_addresses_keep_order_and_duplicates() {
    let mut cache = Cache::default();
    cache.selective = true;
    let grid = Grid::new(UVec2::new(129, 97), Side::new(32).unwrap()).unwrap();
    let mut items = vec![Some(Rect::new(2., 2., 89., 96.)); 30];
    for frame in 0..96 {
        let ids: Vec<_> = (0..items.len())
            .map(|i| i * 7 + usize::from(i > frame % 19) * 3)
            .collect();
        let (actual, _) = cache
            .update(grid, Vec2::ONE, &items, &ids, 2048, |_| false)
            .unwrap();
        let full = direct::build(grid, Vec2::ONE, &items, &ids, 2048).unwrap();
        assert_eq!(actual.words, full.words, "frame {frame}");
        let at = (frame * 17) % items.len();
        match frame % 4 {
            0 => items[at] = Some(Rect::new(125., 90., 130., 98.)),
            1 => items.swap(at, 0),
            2 => {
                items.remove(at);
            }
            _ => items.insert(at, None),
        }
    }
}

#[test]
fn membership_mode_is_opt_in() {
    let mut e = Experiment::select("o10-membership").unwrap();
    assert!(!e.engaged());
    e.restore();
    assert_eq!(e.actual(), "untuned");
}
