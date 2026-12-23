//! Check the exact packed offsets and the output of a translucent group
//! straddling a tile boundary, including the final partial tile.
use super::grid::tiling as grid;
#[path = "../../src/variants/tiled.rs"]
pub(super) mod direct;
use super::lists::compact as lists;
use bevy_math::{Rect, UVec2, Vec2, Vec4};
use bevy_sdf_ui_render::diagnostics::Experiment;

#[test]
fn transparent_layer_crosses_tiles_in_paint_order() {
    let grid = grid::Grid::new(UVec2::new(67, 35), grid::Side::new(32).unwrap()).unwrap();
    let bounds = vec![
        None, // Open layer.
        Some(Rect::new(2., 2., 45., 35.)),
        Some(Rect::new(28., 6., 66., 34.)),
        Some(Rect::new(28., 6., 66., 34.)), // A distinct second coat.
        None,                               // Close layer.
    ];
    // Leading point and clip payloads must never become instructions.
    let starts = [0, 1, 7, 9, 10];
    let packed = direct::build(grid, Vec2::ZERO, &bounds, &starts, 1024).unwrap();
    let word = |i: usize| packed.words[i / 4][i % 4] as usize;
    let mut skipped = false;
    for y in 0..35 {
        for x in 0..67 {
            let cell = (y / 32) * 3 + x / 32;
            let ids: Vec<_> = (word(cell)..word(cell + 1)).map(word).collect();
            skipped |= ids.len() < starts.len();
            let paint = |offsets: &[usize]| {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let mut color = Vec4::ZERO;
                for &offset in offsets {
                    let i = starts.iter().position(|&s| s == offset).expect("payload");
                    if i == 0 {
                        color = Vec4::ZERO;
                    } else if i == 4 {
                        color *= 0.5;
                    } else if bounds[i].unwrap().contains(p) {
                        let coat = [Vec4::X, Vec4::Y, Vec4::Z][i - 1] + Vec4::W;
                        color = (coat + color) * 0.5;
                    }
                }
                color
            };
            assert_eq!(paint(&ids), paint(&starts), "at {x},{y}");
        }
    }
    assert!(skipped);
    assert!(direct::build(grid, Vec2::ZERO, &bounds, &starts, packed.words.len() - 1).is_none());
}
#[test]
fn offsets_survive_split_draws_and_empty_tiles() {
    let grid = grid::Grid::new(UVec2::new(65, 32), grid::Side::new(32).unwrap()).unwrap();
    let bounds = [Some(Rect::new(0., 0., 20., 20.)); 3];
    let packed = direct::build(grid, Vec2::ZERO, &bounds, &[0, 4095, 8194], 100).unwrap();
    assert_eq!(packed.words[0].to_array(), [4., 7., 7., 7.]);
    assert_eq!(&packed.words[1].to_array()[..3], &[0., 4095., 8194.]);
    assert!(direct::build(grid, Vec2::ZERO, &bounds, &[0, 1, 16_777_217], 100).is_none());
    assert!(direct::build(grid, Vec2::ZERO, &bounds, &[1, 2], 100).is_none());
}
#[test]
fn traversal_is_explicit() {
    let mut e = Experiment::select("o06-tiled").unwrap();
    assert_eq!(e.requested(), "o06-tiled");
    e.restore();
    assert_eq!(e.actual(), "untuned");
}
