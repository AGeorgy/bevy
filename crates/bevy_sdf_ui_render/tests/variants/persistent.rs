//! Check retained output against a full draw, including partial edge cells.
use super::grid::tiling as grid;
#[path = "../../src/variants/persistent.rs"]
mod cache;
use bevy_math::UVec2;
use bevy_sdf_ui_render::diagnostics::Experiment;
use grid::{Grid, Side};

#[test]
fn idle_and_local_edits_have_distinct_costs() {
    let g = Grid::new(UVec2::new(65, 35), Side::new(32).unwrap()).unwrap();
    let idle = [false; 6];
    for partial in [true, false] {
        let cold = cache::plan(g, &idle, false, partial);
        assert_eq!(cold.stats.misses, 6);
        assert_eq!(cold.stats.bytes, 65 * 35 * 16);
        let hit = cache::plan(g, &idle, true, partial);
        assert_eq!(hit.stats.saved_pixels, 65 * 35);
        assert!(hit.regions.is_empty());
        let update = cache::plan(g, &[false, false, false, false, false, true], true, partial);
        assert_eq!(update.stats.invalidated, 1);
        assert_eq!(update.stats.misses, if partial { 1 } else { 6 });
        assert_eq!(
            update.stats.saved_pixels,
            if partial { 65 * 35 - 3 } else { 0 }
        );
        assert_eq!(cache::plan(g, &[], true, partial).stats.misses, 6);
    }
}

#[test]
fn refresh_overwrites_old_alpha_without_repainting_clean_tiles() {
    let g = Grid::new(UVec2::new(99, 35), Side::new(32).unwrap()).unwrap();
    let mut pixels = vec![0; 99 * 35];
    for (frame, changes) in [
        [true; 8],
        [false; 8],
        [true, true, false, false, false, false, false, true],
        [false; 8],
    ]
    .iter()
    .enumerate()
    {
        let update = cache::plan(g, changes, frame != 0, true);
        let mut writes = [0; 8];
        let reference = |i: usize| {
            if frame < 2 {
                usize::from(i < 2)
            } else {
                usize::from(i == 7)
            }
        };
        for rect in update.regions {
            for y in rect.min.y..rect.max.y {
                for x in rect.min.x..rect.max.x {
                    let i = (y / 32 * 4 + x / 32) as usize;
                    pixels[(y * 99 + x) as usize] = reference(i);
                    writes[i] += 1;
                }
            }
        }
        for (i, &w) in writes.iter().enumerate() {
            let tile = g.tile(i as u32 % 4, i as u32 / 4);
            assert_eq!(
                w,
                if changes[i] {
                    tile.width() * tile.height()
                } else {
                    0
                }
            );
        }
        for (pos, &a) in pixels.iter().enumerate() {
            assert_eq!(a, reference(pos / 99 / 32 * 4 + (pos % 99) / 32));
        }
    }
}

#[test]
fn reuse_is_opt_in() {
    for name in ["o09-layer", "o09-tiles"] {
        let mut e = Experiment::select(name).unwrap();
        assert!(!e.engaged());
        e.restore();
        assert_eq!(e.actual(), "untuned");
    }
}
