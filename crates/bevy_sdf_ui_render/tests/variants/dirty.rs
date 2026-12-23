//! Rebuild every frame independently as the membership oracle.
use super::{grid::tiling as grid, tiled::direct};
#[path = "../../src/variants/dirty.rs"]
pub(super) mod tracking;
use bevy_math::{Rect, UVec2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;
use grid::{Grid, Side};
use tracking::Cache;

fn cell(x: f32) -> Option<Rect> {
    Some(Rect::new(x, 2., x + 5., 8.))
}
#[test]
fn edits_keep_exact_draw_order_and_refresh_both_extents() {
    let mut cache = Cache::default();
    let g = Grid::new(UVec2::new(128, 64), Side::new(32).unwrap()).unwrap();
    let a = cell(3.);
    let b = cell(70.);
    let c = cell(105.);
    let mut step = |bounds: &[Option<Rect>], ids: &[usize], changes: &[usize], expected: usize| {
        let full = direct::build(g, Vec2::ZERO, bounds, ids, 256).unwrap();
        let (table, stats) = cache
            .update(g, Vec2::ZERO, bounds, ids, 256, |i| changes.contains(&i))
            .unwrap();
        assert_eq!(table.words, full.words);
        assert_eq!(table.memberships, full.memberships);
        assert_eq!(stats.dirty_tiles, expected);
        assert_eq!(stats.changed == 0, expected == 0);
    };
    step(&[a, c], &[0, 4], &[0, 1], 8);
    step(&[a, c], &[0, 4], &[], 0);
    step(&[b, c], &[0, 4], &[0], 2); // Motion.
    step(&[b, c], &[0, 4], &[1], 1); // Restyle.
    step(&[c, b], &[0, 4], &[0, 1], 2); // Reparent and reorder.
    step(&[c], &[0], &[], 1); // Delete.
    step(&[c, c], &[0, 5], &[1], 1);
    step(&[c, c], &[0, 8], &[], 1); // Changed vertex payload size.
    step(&[c, None], &[0, 8], &[1], 8); // Unbounded lighting.
    step(&[c, None], &[0, 8], &[], 0);
    step(&[c, None], &[0, 8], &[1], 8);
    step(&[c, a], &[0, 8], &[1], 8);
    step(&[], &[], &[], 2);
}

#[test]
fn dependent_groups_clips_and_effect_margins() {
    let mut cache = Cache::default();
    let g = Grid::new(UVec2::new(128, 64), Side::new(32).unwrap()).unwrap();
    let group = Some(Rect::new(1., 1., 62., 30.));
    let clipped = cell(2.);
    let shadow = Some(Rect::new(1., 1., 100., 43.));
    for (bounds, dirty) in [
        (group, 8),
        (group, 2),
        (clipped, 2),
        (shadow, 8),
        (clipped, 8),
    ] {
        let b = [bounds; 4];
        let ids = [0, 1, 3, 4];
        let (data, stats) = cache
            .update(g, Vec2::ZERO, &b, &ids, 128, |i| i == 1)
            .unwrap();
        assert_eq!(stats.dirty_tiles, dirty);
        assert_eq!(
            data.words,
            direct::build(g, Vec2::ZERO, &b, &ids, 128).unwrap().words
        );
    }
    assert!(cache
        .update(g, Vec2::ZERO, &[group], &[0], 1, |_| true)
        .is_none());
    let (_, stats) = cache
        .update(g, Vec2::ZERO, &[group], &[0], 128, |_| false)
        .unwrap();
    assert_eq!(stats.dirty_tiles, 8);
    let (_, stats) = cache
        .update(g, Vec2::ONE, &[group], &[0], 128, |_| false)
        .unwrap();
    assert_eq!(stats.dirty_tiles, 8);
}
#[test]
fn selector_is_opt_in() {
    let mut experiment = Experiment::select("o08-dirty").unwrap();
    assert!(!experiment.engaged());
    experiment.restore();
    assert_eq!(experiment.actual(), "untuned");
}

#[test]
fn edits_across_partial_tiles_and_draw_splits_match_reconstruction() {
    let mut cache = Cache::default();
    let mut bounds: Vec<_> = (0..257)
        .map(|i| {
            let p = Vec2::new((i * 31 % 193) as f32, (i * 7 % 129) as f32);
            Some(Rect::from_center_size(p, Vec2::splat(18.)))
        })
        .collect();
    for frame in 0..96 {
        let side = if frame < 48 { 32 } else { 16 };
        let g = Grid::new(UVec2::new(193, 129), Side::new(side).unwrap()).unwrap();
        let indices: Vec<_> = (0..bounds.len()).map(|i| i * 19).collect();
        let (table, stats) = cache
            .update(g, Vec2::ZERO, &bounds, &indices, 10000, |_| false)
            .unwrap();
        let full = direct::build(g, Vec2::ZERO, &bounds, &indices, 10000).unwrap();
        assert_eq!(table.words, full.words, "frame {frame}");
        assert_eq!(table.memberships, full.memberships);
        if frame == 48 {
            assert_eq!(stats.dirty_tiles, 13 * 9);
        }
        let at = (frame * 17) % bounds.len();
        match frame % 4 {
            0 => bounds[at] = Some(Rect::new(-100., -2., -50., 22.)),
            1 => bounds.swap(at, 0),
            2 => {
                bounds.remove(at);
            }
            _ => bounds.insert(at, cell(32.)),
        }
    }
}
