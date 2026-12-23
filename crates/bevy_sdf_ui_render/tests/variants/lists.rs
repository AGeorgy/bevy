//! Compare packed GPU input to an independent per-tile scan.
use super::grid::tiling as grid;
#[path = "../../src/variants/lists.rs"]
pub(super) mod compact;
use super::grid::tiling::{Grid, Side};
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;

#[test]
fn ordered_lists_match_exhaustive_scan() {
    let origin = Vec2::new(13., 7.);
    let duplicate = Some(Rect::new(15., 10., 46., 26.));
    let mut bounds = vec![
        duplicate,
        None,
        Some(Rect::new(-200., -50., -5., 0.)),
        duplicate,
        Some(Rect::new(45., 7., 45., 75.)),
        Some(Rect::new(141., 71., 145., 77.)),
    ];
    for i in 0..4101 {
        let p = Vec2::new((i * 71 % 215) as f32 - 30., (i * 53 % 117) as f32);
        bounds.push(Some(Rect::from_center_size(p, Vec2::splat(7.))));
    }
    for side in [8, 16, 32, 64] {
        let g = Grid::new(UVec2::new(131, 67), Side::new(side).unwrap()).unwrap();
        let serial = compact::build(g, origin, &bounds, usize::MAX, false).unwrap();
        let parallel = compact::build(g, origin, &bounds, usize::MAX, true).unwrap();
        assert_eq!(serial.words, parallel.words);
        assert_eq!(serial.bands, 1);
        let workers = bevy_tasks::ComputeTaskPool::get().thread_num().max(1);
        let rows = g.rows as usize;
        assert_eq!(parallel.bands, rows.div_ceil(rows.div_ceil(workers)));
        let get = |i: usize| serial.words[i / 4][i % 4] as usize;
        let mut total = 0;
        for y in 0..g.rows {
            for x in 0..g.cols {
                let tile = g.tile(x, y);
                let lo = origin + tile.min.as_vec2();
                let hi = origin + tile.max.as_vec2();
                let expected: Vec<_> = bounds
                    .iter()
                    .enumerate()
                    .filter_map(|(id, b)| {
                        b.filter(|r| r.min.cmple(hi).all() && r.max.cmpge(lo).all())
                            .map(|_| id)
                    })
                    .collect();
                let cell = (y * g.cols + x) as usize;
                let ids: Vec<_> = (get(cell)..get(cell + 1)).map(get).collect();
                assert_eq!(ids, expected, "cell {cell} at {side}px");
                total += expected.len() + 1; // One unrestricted entry evaluated by the outer stream.
            }
        }
        assert_eq!(serial.memberships, total);
        assert_eq!(parallel.memberships, total);
        assert!(compact::build(g, origin, &bounds, serial.words.len() - 1, true).is_none());
    }
}

#[test]
fn empty_and_unrestricted_cells_need_no_indices() {
    let g = Grid::new(UVec2::new(65, 33), Side::new(32).unwrap()).unwrap();
    let empty = compact::build(g, Vec2::ZERO, &[None, None], 2, false).unwrap();
    assert_eq!(empty.memberships, 12);
    assert_eq!(empty.words.len(), 2);
    assert_eq!(empty.words[0].to_array(), [7.; 4]);
    assert!(compact::build(g, Vec2::ZERO, &[], 1, false).is_none());
}

#[test]
fn both_list_builders_are_selectable() {
    for mode in ["o05-serial", "o05-parallel"] {
        let mut e = Experiment::select(mode).unwrap();
        assert_eq!(e.requested(), mode);
        e.restore();
        assert_eq!(e.actual(), "untuned");
    }
}
