#[path = "../../src/variants/viewport.rs"]
mod spatial;
use bevy_math::{Rect, Vec2};
use spatial::{candidates, Index};

#[test]
fn pans_keep_crossings_unknown_support_and_duplicate_layers() {
    let mut bounds = vec![
        Some(Rect::new(-200., 0., -50., 2.)),
        Some(Rect::new(-40., 40., 200., 42.)),
        Some(Rect::new(-5., 10., -1., 20.).inflate(2.)),
        None,
        Some(Rect::new(100., 50., 102., 60.)),
        Some(Rect::new(-40., 40., 200., 42.)),
        Some(Rect::new(-1e8, -1e8, 1e8, 1e8)),
    ];
    bounds.extend((0..100).map(|i| {
        Some(Rect::from_center_size(
            Vec2::new(i as f32 * 127., 0.),
            Vec2::splat(18.),
        ))
    }));
    for x in [-400., -128., 0., 128., 300., 12000.] {
        let view = Rect::new(x, 0., x + 100., 100.);
        let expected: Vec<_> = bounds
            .iter()
            .map(|b| b.is_none_or(|r| r.min.cmple(view.max).all() && r.max.cmpge(view.min).all()))
            .collect();
        for index in [Index::Grid, Index::Tree] {
            assert_eq!(candidates(index, &bounds, view), expected);
        }
    }
}
