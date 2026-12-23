use bevy_sdf_ui_render::diagnostics::Experiment;

#[test]
fn explicit_and_pattern_controls_start_independently() {
    let explicit = Experiment::select("o06-tiled").unwrap();
    let pattern = Experiment::select("o13-patterns").unwrap();
    assert_ne!(explicit.requested(), pattern.requested());
    assert_eq!(pattern.requested(), "o13-patterns");
    assert!(!pattern.engaged());
}

#[path = "../../src/variants/patterns.rs"]
mod layout;
use bevy_math::Vec2;
use bevy_sdf::{
    modifiers::{CopyTransform, Repetition},
    Shape,
};

fn explicit_grid(
    pitch: [f32; 2],
    xs: [i32; 2],
    ys: [i32; 2],
    perimeter: bool,
    mirror: [bool; 2],
) -> Result<Repetition, &'static str> {
    let mut list = Vec::new();
    for y in ys[0]..=ys[1] {
        for x in xs[0]..=xs[1] {
            if perimeter && !xs.contains(&x) && !ys.contains(&y) {
                continue;
            }
            list.push(CopyTransform::new(
                [pitch[0] * x as f32, pitch[1] * y as f32],
                0.,
                1.,
                mirror[0] && x % 2 != 0,
            )?);
        }
    }
    Ok(Repetition::new(list))
}

fn compare(shape: &Shape, placements: &Repetition, kind: usize, p: Vec2) -> f32 {
    let (params, group) = layout::recognize(shape, placements.copies().unwrap()).unwrap();
    assert_eq!(group, kind);
    let first = usize::from(params.w == 2.);
    let count = placements.copies().unwrap().len() - usize::from(params.w != 1.);
    let cols = params.z as usize;
    let pitch = Vec2::new(params.x, params.y);
    let origin = -placements.copies().unwrap()[first]
        .parameters()
        .0
        .translation;
    let last = Vec2::new((cols - 1) as f32, (count / cols - 1) as f32);
    let lo = ((p - origin) / pitch).floor().clamp(Vec2::ZERO, last);
    let hi = (lo + Vec2::ONE).min(last);
    let a = p - (origin + lo * pitch);
    let b = p - (origin + hi * pitch);
    let dxy = Vec2::select(a.abs().cmple(b.abs()), a, b);
    let mut d = shape.distance(dxy.to_array()).unwrap();
    if params.w != 1. {
        let (transform, scale) =
            placements.copies().unwrap()[if first == 1 { 0 } else { count }].parameters();
        d = d.min(
            scale
                * shape
                    .distance(transform.transform_point2(p).to_array())
                    .unwrap(),
        );
    }
    assert_eq!(Some(d), placements.distance(shape, p), "{p:?}");
    d
}

#[test]
fn contours_match_explicit_copies_across_seams_and_finite_ends() {
    for (shape, kind, rows) in [
        (Shape::rectangle(2., 200.).unwrap(), 0, [0, 0]),
        (Shape::rectangle(200., 2.).unwrap(), 0, [-2, 2]),
        (Shape::circle(3.).unwrap(), 1, [-2, 2]),
        (Shape::rectangle(4., 12.).unwrap(), 2, [0, 0]),
        (Shape::capsule([-4., 0.], [4., 0.], 1.).unwrap(), 3, [0, 0]),
    ] {
        let cols = if kind == 0 && rows != [0, 0] {
            [0, 0]
        } else {
            [-2, 2]
        };
        let repeated = explicit_grid([16., 16.], cols, rows, false, [false; 2]).unwrap();
        for scale in [0.5, 1., 2.] {
            for x in -120..121 {
                for y in [-42., -8., 0., 8., 42.] {
                    compare(
                        &shape,
                        &repeated,
                        kind,
                        Vec2::new(x as f32 * 0.5, y) / scale,
                    );
                }
            }
        }
    }
}

fn variable(scales: [f32; 3]) -> Repetition {
    Repetition::new(
        scales
            .into_iter()
            .enumerate()
            .map(|(i, s)| CopyTransform::new([10. * i as f32, 0.], 0., s, false).unwrap())
            .collect(),
    )
}

#[test]
fn non_adjacent_copies_win_in_both_directions_and_small_copies_replace_the_regular_cell() {
    let shape = Shape::circle(1.).unwrap();
    for (scales, x) in [
        ([1., 1., 14.], 4.),
        ([14., 1., 1.], 16.),
        ([1., 1., 0.25], 20.),
    ] {
        let placements = variable(scales);
        let d = compare(&shape, &placements, 4, Vec2::new(x, 0.));
        assert!((d - if x == 20. { -0.25 } else { 2. }).abs() < 0.00001);
        for i in -32..=80 {
            compare(&shape, &placements, 4, Vec2::new(i as f32 * 0.5, 1.));
        }
    }
}

#[test]
fn irregular_or_transformed_layouts_require_exhaustive_evaluation() {
    let shape = Shape::circle(1.).unwrap();
    for placements in [
        variable([1., 14., 1.]),
        explicit_grid([10.; 2], [0, 2], [0, 2], true, [false; 2]).unwrap(),
        explicit_grid([10.; 2], [0, 2], [0, 2], false, [true, false]).unwrap(),
        Repetition::default(),
    ] {
        assert!(layout::recognize(&shape, placements.copies().unwrap()).is_none());
    }
}

#[test]
fn rounding_relative_to_far_origin_does_not_cross_a_seam() {
    // At one ULP below the seam the offset from -4096 rounds to 6144.
    // Residuals from the actual centers still distinguish the nearer disk.
    let row = explicit_grid([4096., 1.], [-1, 1], [0, 0], false, [false; 2]).unwrap();
    let x = f32::from_bits(2048_f32.to_bits() - 1);
    compare(&Shape::circle(2048.).unwrap(), &row, 1, Vec2::new(x, 0.));

    let row = Repetition::new(
        [-65535., -21845., 21845., 65535.]
            .into_iter()
            .map(|x| CopyTransform::new([x, 0.], 0., 1., false).unwrap())
            .collect(),
    );
    let x = -1. / 512.;
    let d = compare(
        &Shape::rectangle(43690., 2.).unwrap(),
        &row,
        2,
        Vec2::new(x, 0.),
    );
    assert_eq!(d, x);
}

#[test]
fn compact_upload_is_independent_of_count() {
    let shape = Shape::circle(3.).unwrap();
    for n in [10, 100, 1000, 10000] {
        let mut repeated =
            Repetition::grid([10.; 2], [0, n - 1], [0, 0], false, [false; 2]).unwrap();
        let mut words = vec![];
        assert_eq!(layout::encode(&mut words, &shape, &repeated), Some(1));
        assert_eq!(words.len() * 16, 64);
        repeated
            .replace([0, 0], CopyTransform::new([0., 0.], 0., 2., false).unwrap())
            .unwrap();
        words.clear();
        assert_eq!(layout::encode(&mut words, &shape, &repeated), Some(4));
        assert_eq!(words.len() * 16, 112);
    }
}
