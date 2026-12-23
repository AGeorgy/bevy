//! Independent analytic anchors for field inspection.
use bevy_sdf::Shape;
#[test]
fn normals_and_singularities() {
    let disk = Shape::circle(5.).unwrap();
    assert_eq!(disk.gradient([0., 0.]), None);
    assert_eq!(disk.gradient([3., 4.]), Some([0.6, 0.8]));
    let rect = Shape::rectangle(8., 4.).unwrap();
    assert_eq!(rect.gradient([2., 0.]), None);
    assert_eq!(rect.gradient([0., 3.]), Some([0., 1.]));
}

#[test]
fn polyline_is_one_field_and_open_at_both_ends() {
    let path = Shape::polyline(&[[-3., -3.], [3., 3.], [-3., 3.], [3., -3.]], 1.).unwrap();
    assert_eq!(path.distance([0., 0.]), Some(-1.));
    assert_eq!(path.distance([0., -3.]).unwrap().round(), 1.);
    assert!(Shape::polyline(&[[0., 0.]], 1.).is_err());
    let plane = Shape::half_plane([2., 3.], 0.).unwrap();
    assert_eq!(plane.distance([5., -20.]), Some(3.));
    assert_eq!(
        Shape::corner([0.; 2], 0.).unwrap().distance([3., 4.]),
        Some(5.)
    );
}
#[test]
fn cubic_extrema_are_inside_the_control_hull() {
    let bounds = bevy_sdf::cubic_bounds([[0., 0.], [1., 4.], [2., 4.], [3., 0.]]).unwrap();
    assert_eq!(bounds.max.y, 3.);
    assert_eq!(bounds.max.x, 3.);
}
#[test]
fn corner_normalization_and_dimension_limits() {
    use bevy_sdf::{CornerProfile, Length};
    assert_eq!(
        CornerProfile::Parabolic
            .setback(Length::try_from(4.).unwrap())
            .unwrap()
            .get(),
        8.
    );
    assert!(Shape::chamfer_box(12., 8., 5.).is_err());
    assert!(Shape::egg(4., 2., 6., 0.5).is_err());
    assert!(Shape::oriented_vesica([0.; 2], [1., 0.], 2.).is_err());
    assert_eq!(Shape::cut_disk(5., -5.).unwrap().distance([0.; 2]), None);
    assert_eq!(
        Shape::uneven_capsule([0.; 2], [1., 0.], 8., 1.)
            .unwrap()
            .distance([0.; 2]),
        Some(-8.)
    );
    assert_eq!(
        Shape::horseshoe(10., core::f32::consts::TAU, 4., 2.)
            .unwrap()
            .distance([10., 0.]),
        Some(-1.)
    );
    assert_eq!(
        Shape::parabola_segment(10., 0.).unwrap().distance([0., 2.]),
        Some(2.)
    );
}

#[test]
fn cubic_trace_tracks_both_extrema() {
    let curve = Shape::cubic([[-40., 0.], [-20., -60.], [20., 60.], [40., 0.]], 0.02).unwrap();
    // At t = 1/4 the Bernstein polynomial gives (-21.875, -16.875).
    assert!(curve.distance([-21.875, -16.875]).unwrap() < 0.021);
    assert!(curve.distance([21.875, 16.875]).unwrap() < 0.021);
    assert!(Shape::cubic([[0.; 2]; 4], 0.).is_err());
}

#[test]
fn edits_keep_order_and_validate_ranges() {
    use bevy_sdf::modifiers::Modifier;
    let disk = Shape::circle(10.).unwrap();
    let offset = Modifier::offset(4.).unwrap();
    let shell = Modifier::shell(1.).unwrap();
    assert_eq!(
        disk.modified_distance([10., 0.], &[offset, shell]),
        Some(3.)
    );
    assert_eq!(
        disk.modified_distance([10., 0.], &[shell, offset]),
        Some(-5.)
    );
    assert_eq!(
        disk.modified_distance([14., 0.], &[offset, Modifier::shell(0.).unwrap()]),
        None
    );
    assert!(Modifier::bands(10., 6., 0.).is_err());
    assert!(Modifier::wave(1., 0., 0.).is_err());
    assert!(Modifier::polar(0, 0.).is_err());
    assert!(Modifier::grid([0., 1.], [0.; 2]).is_err());
}
#[test]
fn domains_repeat_without_moving_the_source() {
    use bevy_sdf::modifiers::Modifier;
    let disk = Shape::circle(10.).unwrap();
    assert_eq!(
        disk.modified_distance([41., 0.], &[Modifier::grid([40., 40.], [1., 0.]).unwrap()]),
        Some(-10.)
    );
    assert_eq!(
        disk.modified_distance(
            [0., 3.],
            &[Modifier::wave(3., 10., core::f32::consts::FRAC_PI_2).unwrap()]
        ),
        Some(-10.)
    );
    assert_eq!(
        disk.modified_distance(
            [3., 4.],
            &[Modifier::twist(0.).unwrap(), Modifier::bend(0.).unwrap()]
        ),
        Some(-5.)
    );
}

use bevy_math::{Affine2, Vec2};
use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
#[test]
fn screen_axes_survive_rotation_and_anisotropic_scale() {
    let square = Shape::rectangle(20., 20.).unwrap();
    let rotation = Affine2::from_angle(FRAC_PI_4);
    let point = rotation.transform_point2(Vec2::new(11., 0.));
    let distance = square.maximum_distance(point, rotation).unwrap();
    assert!((distance - FRAC_1_SQRT_2).abs() < 0.0001, "{distance}");
    assert_eq!(
        square.maximum_distance(Vec2::new(13., 14.), Affine2::IDENTITY),
        Some(4.)
    );
    let ellipse = Shape::circle(5.).unwrap();
    let scale = Affine2::from_scale(Vec2::new(2., 1.));
    assert!((ellipse.maximum_distance(Vec2::ZERO, scale).unwrap() + 20_f32.sqrt()).abs() < 0.001);
    assert_eq!(ellipse.maximum_distance(Vec2::ONE, Affine2::ZERO), None);
}
#[test]
fn quadratic_tie_and_zero_have_no_direction() {
    let q = Shape::quadratic([-1., 0.], [0., 2.], [1., 0.], 0.).unwrap();
    assert!((q.distance([0.; 2]).unwrap() - 3_f32.sqrt() / 2.).abs() < 1e-5);
    assert_eq!(q.gradient([0.; 2]), None);
    assert_eq!(q.gradient([0., 1.]), None);
    let a = q.gradient([-0.01, 0.]).unwrap();
    let b = q.gradient([0.01, 0.]).unwrap();
    assert!((a[0] + b[0]).abs() < 0.001 && (a[1] - b[1]).abs() < 0.001);
}
#[test]
fn tight_curve_and_sweep_bounds() {
    let curve = Shape::quadratic([0., 0.], [50., 100.], [100., 0.], 0.).unwrap();
    let b = curve.geometric_bounds(Affine2::IDENTITY).unwrap();
    assert_eq!(b.min, Vec2::ZERO);
    assert_eq!(b.max, Vec2::new(100., 50.));
    let pie = Shape::pie(10., 0., FRAC_PI_4).unwrap();
    let b = pie.geometric_bounds(Affine2::IDENTITY).unwrap();
    assert!((b.max.y - 10. * FRAC_1_SQRT_2).abs() < 0.001);
    assert!(Shape::parabola(0.02)
        .unwrap()
        .geometric_bounds(Affine2::IDENTITY)
        .is_none());
}
#[test]
fn analytic_normals_match_independent_slopes() {
    for s in [
        Shape::ellipse(6., 4.).unwrap(),
        Shape::triangle([[-4., -4.], [4., -4.], [0., 6.]]).unwrap(),
        Shape::pie(5., 0., 2.).unwrap(),
        Shape::arc(5., 1., 0., 2.).unwrap(),
        Shape::segment([0., 0.], [1., 1.], 0.).unwrap(),
        Shape::moon(6., 4., [4., 0.]).unwrap(),
        Shape::vesica(10., 5.).unwrap(),
        Shape::parabola(0.1).unwrap(),
        Shape::cross(9., 2., 0.).unwrap(),
        Shape::heart(9.).unwrap(),
    ] {
        let p = Vec2::new(3.2, 2.1);
        let n = s
            .gradient(p.into())
            .unwrap_or_else(|| panic!("missing normal for {s:?}"));
        for (axis, d) in [(Vec2::X, n[0]), (Vec2::Y, n[1])] {
            let value = |x: f32| s.distance((p + axis * x).into()).unwrap();
            let slope = (value(0.002) - value(-0.002)) / 0.004;
            assert!((slope - d).abs() < 0.001, "{s:?} {d} vs {slope}");
        }
    }
}

#[test]
fn distant_cell_can_own_the_contour() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let disk = Shape::circle(1.).unwrap();
    for sign in [-1., 1.] {
        let copies = Repetition::new(
            [1., 1., 14.]
                .into_iter()
                .enumerate()
                .map(|(i, r)| {
                    CopyTransform::new([sign * 10. * i as f32, 0.], 0., r, false).unwrap()
                })
                .collect(),
        );
        assert!((copies.distance(&disk, Vec2::new(sign * 4., 0.)).unwrap() - 2.).abs() < 1e-5);
    }
}
#[test]
fn perimeter_does_not_duplicate_corners_or_rows() {
    use bevy_sdf::modifiers::Repetition;
    for (x, y, n) in [
        ([0, 6], [0, 3], 18),
        ([-2, 2], [0, 0], 5),
        ([0, 0], [1, 1], 1),
    ] {
        let copies = Repetition::grid([10.; 2], x, y, true, [true, false]).unwrap();
        assert_eq!(copies.count(), Some(n));
    }
    assert!(Repetition::grid([10.; 2], [3, 1], [0, 0], false, [false; 2]).is_err());
}

#[test]
fn decorative_joins_and_details() {
    use bevy_sdf::composition::{Boolean, Decoration, Treatment::*};
    let d = |kind| {
        Decoration::new(kind, 4., 3., 4)
            .unwrap()
            .distance(Boolean::Union, 0., 0.)
    };
    assert!((d(Chamfer) + 4. * FRAC_1_SQRT_2).abs() < 1e-5);
    assert!((d(Round) + 4. * (core::f32::consts::SQRT_2 - 1.)).abs() < 1e-5);
    assert_eq!(d(Pipe), -4.);
    assert_eq!(d(Groove), 3.);
    assert_eq!(d(Tongue), -3.);
    assert!(Decoration::new(Columns, 1., 0., 1).is_err());
    assert!(Decoration::new(Stairs, 1., 0., 0).is_err());
    for kind in [Round, Chamfer, Soft, Columns, Stairs] {
        let j = Decoration::new(kind, 0., 0., 3).unwrap();
        assert_eq!(j.distance(Boolean::Subtract, -5., -2.), 2.);
    }
}

#[test]
fn one_sided_and_folded_cells() {
    use bevy_sdf::modifiers::Modifier;
    let disk = Shape::circle(2.).unwrap();
    let row = Modifier::row(10., 0., true).unwrap();
    assert_eq!(disk.modified_distance([-10., 0.], &[row]), Some(8.));
    assert_eq!(disk.modified_distance([10., 0.], &[row]), Some(-2.));
    assert_eq!(disk.modified_distance([10., 10.], &[row]), Some(8.));
    let s = Shape::segment([2., 1.], [3., 1.], 0.).unwrap();
    assert!(
        s.modified_distance([1., -2.], &[Modifier::octants()])
            .unwrap()
            < 1e-5
    );
    assert!(
        s.modified_distance([8., 1.], &[Modifier::mirrored_grid([10., 10.]).unwrap()])
            .unwrap()
            < 1e-5
    );
}

#[test]
fn smooth_join_gradient_retains_magnitude() {
    use bevy_sdf::{composition::Join, FieldSample};
    let circle = Shape::circle(1.).unwrap();
    let a = FieldSample::at(&circle, Vec2::X).unwrap();
    let b = FieldSample::at(&circle, Vec2::Y).unwrap();
    let join = Join {
        strength: 0.25_f32.try_into().unwrap(),
        ..Default::default()
    };
    let result = a.union(b, join);
    assert_eq!(result.gradient, Some(Vec2::splat(0.5)));
    assert!((result.gradient.unwrap().length() - FRAC_1_SQRT_2).abs() < 0.001);
    assert!(a.union(b, Join::default()).gradient.is_none());
}

#[test]
fn wave_reaches_beyond_original_bounds() {
    use bevy_sdf::modifiers::Modifier;
    let disk = Shape::circle(10.).unwrap();
    let modified = disk
        .modified_bounds(
            Affine2::IDENTITY,
            &[
                Modifier::shell(2.).unwrap(),
                Modifier::wave(4., 12., 0.).unwrap(),
            ],
        )
        .unwrap();
    assert_eq!(modified.max, Vec2::new(12., 16.));
    assert!(disk
        .modified_bounds(
            Affine2::IDENTITY,
            &[Modifier::grid([30., 30.], [0.; 2]).unwrap()]
        )
        .is_none());
}

#[test]
fn folded_cross_does_not_leave_zeroes_on_detached_axis_tips() {
    let shape = Shape::blobby_cross(50., 0.5).unwrap();
    // In the folded domain the first intersection with y=0 occurs at
    // x = sqrt(2)-1. The continuation to x=1 lies outside the quadrant.
    let tip = (core::f32::consts::SQRT_2 - 1.) * 50.;
    let outside = shape.distance([50., 0.]).unwrap();
    assert!((outside - (50. - tip)).abs() < 0.001, "{outside}");
    assert!(shape.distance([tip, 0.]).unwrap().abs() < 0.001);
}

#[test]
fn regular_zeroes_and_undefined_corners() {
    let s = Shape::rectangle(8., 4.).unwrap();
    assert_eq!(s.gradient([4., 0.]), Some([1., 0.]));
    assert_eq!(s.gradient([4., 2.]), None);
    let p = Shape::triangle([[0., 0.], [8., 0.], [0., 8.]]).unwrap();
    assert_eq!(p.gradient([4., 0.]), Some([0., -1.]));
    assert_eq!(p.gradient([0., 0.]), None);
}

#[test]
fn transformed_bounds_enclose_internal_extrema() {
    let t = Affine2::from_scale_angle_translation(Vec2::new(1.5, 0.75), 0.7, Vec2::new(-8., 3.));
    let circle = Shape::circle(10.).unwrap();
    let bounds = circle.geometric_bounds(t).unwrap();
    let reach = Vec2::new(t.matrix2.row(0).length(), t.matrix2.row(1).length()) * 10.;
    assert!(bounds.min.abs_diff_eq(t.translation - reach, 1e-4));
    assert!(bounds.max.abs_diff_eq(t.translation + reach, 1e-4));
    let egg = Shape::egg(60., 16., 30., 0.8).unwrap();
    let egg_bounds = egg.geometric_bounds(Affine2::IDENTITY).unwrap();
    assert!((egg_bounds.min.y + 46.).abs() < 1e-4);
    assert!((egg_bounds.max.y - 60.).abs() < 1e-4);
    let lens = Shape::oriented_vesica([0., -50.], [0., 50.], 60.).unwrap();
    let l = lens.geometric_bounds(Affine2::IDENTITY).unwrap();
    assert!(l.max.abs_diff_eq(Vec2::new(30., 50.), 1e-4));
    let cut = Shape::cut_disk(5., -3.)
        .unwrap()
        .geometric_bounds(Affine2::IDENTITY)
        .unwrap();
    assert!(cut.max.abs_diff_eq(Vec2::new(4., -3.), 1e-4));
}

#[test]
fn maximum_probe_returns_a_point_on_the_contour_in_screen_axes() {
    let frame = Affine2::from_angle(FRAC_PI_4);
    let p = frame.transform_point2(Vec2::new(11., 0.));
    let edges = Shape::rectangle(20., 20.).unwrap().traces(frame).unwrap();
    let hit = bevy_sdf::Trace::maximum_projection(&edges, p).unwrap();
    assert!((hit.distance - FRAC_1_SQRT_2).abs() < 1e-5);
    assert!(hit
        .point
        .abs_diff_eq(frame.transform_point2(Vec2::new(10., 0.)), 1e-5));
    assert!(bevy_sdf::Trace::maximum_projection(&[], p).is_none());
}

#[test]
fn exact_zeroes_on_straight_and_circular_contours() {
    for (shape, p) in [
        (Shape::heart(120.), [28.5, 31.5]),
        (Shape::cool_s(100.), [-38., -62.]),
        (
            Shape::oriented_vesica([-40., 0.], [100., 0.], 40.),
            [18.5, 19.5],
        ),
        (Shape::egg(60., 16., 30., 0.8), [-18., 54.]),
        (Shape::chamfer_box(120., 80., 12.), [50., -38.]),
    ] {
        assert_eq!(shape.unwrap().distance(p), Some(0.), "{p:?}");
    }
}

#[test]
fn compact_layout_storage_and_replacements() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let mut row = Repetition::grid([10.; 2], [0, 9999], [0, 0], false, [false; 2]).unwrap();
    assert!(row.copies().is_none());
    assert_eq!(row.count(), Some(10_000));
    let circle = Shape::circle(1.).unwrap();
    row.replace(
        [2, 0],
        CopyTransform::new([20., 0.], 0., 14., false).unwrap(),
    )
    .unwrap();
    assert_eq!(row.replacements().len(), 1);
    assert!((row.distance(&circle, Vec2::new(4., 0.)).unwrap() - 2.).abs() < 1e-5);
    row.replace(
        [2, 0],
        CopyTransform::new([20., 0.], 0., 0.25, false).unwrap(),
    )
    .unwrap();
    assert_eq!(row.replacements().len(), 1);
    assert_eq!(row.distance(&circle, Vec2::new(20., 0.)), Some(-0.25));
}

#[test]
fn compact_gradient_ties_match_explicit_including_reflection() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let grid = Repetition::grid([10.; 2], [0, 1], [0, 0], false, [true, false]).unwrap();
    let explicit = Repetition::new(vec![
        CopyTransform::new([0., 0.], 0., 1., false).unwrap(),
        CopyTransform::new([10., 0.], 0., 1., true).unwrap(),
    ]);
    for pattern in [grid, explicit] {
        let circle = Shape::circle(2.).unwrap();
        assert_eq!(
            pattern.gradient(&circle, Vec2::new(5., 0.)),
            Some(Vec2::ZERO)
        );
        assert_eq!(pattern.gradient(&circle, Vec2::ZERO), None);
        let wide = Shape::rectangle(24., 2.).unwrap();
        assert_eq!(pattern.gradient(&wide, Vec2::new(5., 2.)), Some(Vec2::Y));
    }
}

#[test]
fn compact_unlimited_rebases_far_queries_and_preserves_a_one_sided_end() {
    use bevy_sdf::modifiers::Repetition;
    let circle = Shape::circle(1.).unwrap();
    let unlimited = Repetition::row(1., false, true).unwrap();
    for x in [-33554432., -8388608., 8388608., 33554432.] {
        assert_eq!(unlimited.distance(&circle, Vec2::new(x, 0.)), Some(-1.));
    }
    let one = Repetition::row(1., true, true).unwrap();
    assert_eq!(one.distance(&circle, Vec2::new(-42., 0.)), Some(41.));
    assert!(one.bounds(&circle, Affine2::IDENTITY, &[]).is_none());
}

#[test]
fn compact_unlimited_search_finds_displaced_and_oversized_neighbors() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let shape = Shape::capsule([28., -1.], [32., 1.], 1.).unwrap();
    for one_sided in [false, true] {
        let mut row = Repetition::row(10., one_sided, true)
            .unwrap()
            .with_origin([4., -3.])
            .unwrap();
        let changed = CopyTransform::new([-90., -3.], 0., 3., false).unwrap();
        row.replace([100, 0], changed).unwrap();
        let mut list = vec![changed];
        // At |x| <= 40 all ordinary centers outside this range are
        // farther than the closest endpoint plus the 33-unit support.
        for i in (if one_sided { 0 } else { -14 })..=14 {
            list.push(CopyTransform::new([4. + 10. * i as f32, -3.], 0., 1., i % 2 != 0).unwrap());
        }
        let reference = Repetition::new(list);
        for i in -80..=80 {
            let p = Vec2::new(i as f32 * 0.5, -2.);
            assert_eq!(row.distance(&shape, p), reference.distance(&shape, p));
        }
    }
}

#[test]
fn compact_finite_edits_and_bounds_cover_protrusions() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let mut grid = Repetition::grid([10.; 2], [-1, 1], [-1, 1], true, [true, false])
        .unwrap()
        .with_origin([2., 3.])
        .unwrap();
    let shape = Shape::circle(1.).unwrap();
    let edit = CopyTransform::new([300., 0.], 0., 4., false).unwrap();
    assert!(grid.replace([0, 0], edit).is_err());
    assert!(grid.replace([-2, 0], edit).is_err());
    grid.replace([1, 0], edit).unwrap();
    let b = grid
        .bounds(&shape, Affine2::from_scale(Vec2::splat(2.)), &[])
        .unwrap();
    assert!(b.max.x >= 608.);
    assert!(grid.distance(&shape, Vec2::new(12., 3.)).unwrap() > 0.);
    assert!(grid.restore([1, 0]));
    assert_eq!(grid.distance(&shape, Vec2::new(12., 3.)), Some(-1.));
    assert!(grid.bounds(&shape, Affine2::IDENTITY, &[]).unwrap().max.x < 20.);
}

#[test]
fn compact_gradient_includes_distant_plateau_ties() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let finite = Repetition::grid([10.; 2], [0, 4], [0, 0], false, [false; 2]).unwrap();
    let explicit = Repetition::new(
        (0..5)
            .map(|i| CopyTransform::new([10. * i as f32, 0.], 0., 1., false).unwrap())
            .collect(),
    );
    let infinite = Repetition::row(10., true, false).unwrap();
    let shape = Shape::rectangle(92., 20.).unwrap();
    let p = Vec2::new(0., 4.);
    for layout in [explicit, finite, infinite] {
        assert_eq!(layout.distance(&shape, p), Some(-6.));
        assert_eq!(layout.gradient(&shape, p), Some(Vec2::ZERO));
    }
}

#[test]
fn compact_polar_and_perimeter_generate_placements_without_a_table() {
    use bevy_sdf::modifiers::{CopyTransform, Repetition};
    let pivot = Vec2::new(10., 13.);
    let polar = Repetition::polar(8, 0., pivot.into(), true).unwrap();
    assert!(polar.copies().is_none());
    for i in 0..8 {
        let angle = core::f32::consts::TAU * (i as f32 / 8.);
        let rot = Affine2::from_scale_angle_translation(
            Vec2::new(if i % 2 == 1 { -1. } else { 1. }, 1.),
            angle,
            Vec2::ZERO,
        );
        let explicit = CopyTransform::new(
            (pivot - rot.transform_vector2(pivot)).to_array(),
            angle,
            1.,
            i % 2 == 1,
        )
        .unwrap();
        let actual = polar.placement(i).unwrap().parameters().0;
        assert!(actual.abs_diff_eq(explicit.parameters().0, 0.00001));
    }
    let perimeter = Repetition::grid([10.; 2], [-1, 1], [-1, 1], true, [false; 2]).unwrap();
    for (i, key) in [
        [-1, -1],
        [0, -1],
        [1, -1],
        [-1, 0],
        [1, 0],
        [-1, 1],
        [0, 1],
        [1, 1],
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(perimeter.cell(i), Some(key));
    }
}
