#[path = "../../src/variants/grid.rs"]
pub(super) mod tiling;
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;
use tiling::{Grid, Side};

#[test]
fn all_sizes_cover_partial_edges_and_one_pixel_views() {
    for side in [8, 16, 32, 64] {
        let side = Side::new(side).unwrap();
        for size in [UVec2::ONE, UVec2::new(193, 129), UVec2::new(1920, 1080)] {
            let grid = Grid::new(size, side).unwrap();
            let mut area = 0;
            for y in 0..grid.rows {
                for x in 0..grid.cols {
                    let tile = grid.tile(x, y);
                    assert!(tile.max.cmple(size).all());
                    assert!(tile.size().cmple(UVec2::splat(side.pixels())).all());
                    area += tile.width() * tile.height();
                }
            }
            assert_eq!(area, size.x * size.y);
            assert_eq!(grid.tile(grid.cols - 1, grid.rows - 1).max, size);
        }
    }
    assert!(Grid::new(UVec2::ZERO, Side::new(8).unwrap()).is_none());
    for invalid in [0, 4, 12, 128] {
        assert!(Side::new(invalid).is_none());
    }
}

#[test]
fn masks_match_exhaustive_inclusive_intersection() {
    let origin = Vec2::new(13., 7.);
    let size = UVec2::new(131, 67);
    let mut list = vec![
        None,
        Some(Rect::new(-100., -40., -2., -3.)),
        Some(Rect::new(0., 0., 8., 8.)),
        Some(Rect::new(128., 64., 150., 90.)),
    ];
    for i in 0..134 {
        let x = (i * 17 % 150) as f32;
        list.push(Some(Rect::new(x, -3., x + 5., (i * 7 % 80) as f32)));
    }
    let list: Vec<_> = list
        .into_iter()
        .map(|b| {
            b.map(|r| Rect {
                min: r.min + origin,
                max: r.max + origin,
            })
        })
        .collect();
    for n in [8, 16, 32, 64] {
        let g = Grid::new(size, Side::new(n).unwrap()).unwrap();
        let mask = g.build(origin, &list, usize::MAX).unwrap();
        let mut total = 0;
        for y in 0..g.rows {
            for x in 0..g.cols {
                let t = g.tile(x, y);
                let lo = t.min.as_vec2() + origin;
                let hi = t.max.as_vec2() + origin;
                for (i, b) in list.iter().enumerate() {
                    let hit = b.is_none_or(|r| r.min.cmple(hi).all() && r.max.cmpge(lo).all());
                    total += usize::from(hit);
                    let word =
                        mask.words[(y * g.cols + x) as usize * list.len().div_ceil(64) + i / 64];
                    let bit = (word[(i / 16) % 4] as u32 >> (i % 16)) & 1;
                    assert_eq!(bit, u32::from(hit), "size={n} tile={x},{y} entry={i}");
                }
            }
        }
        assert_eq!(mask.memberships, total);
        assert!(g.build(origin, &list, mask.words.len() - 1).is_none());
    }
}

#[test]
fn selectable_tiles_reset_to_control() {
    for id in ["o04-8", "o04-16", "o04-32", "o04-64"] {
        let mut experiment = Experiment::select(id).expect("missing tile mode");
        assert_eq!(experiment.requested(), id);
        experiment.restore();
        assert_eq!(experiment.requested(), "untuned");
    }
    assert!(Experiment::select("o04-12").is_err());
}
