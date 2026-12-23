//! Analytic reference cases for hard Boolean contours.
use bevy_math::Vec2;
use bevy_sdf::boundary::Span;
use core::f32::consts::TAU;

#[test]
fn simple_projection() {
    let disk = Span::Arc {
        center: Vec2::ZERO,
        radius: 5.,
        start: 0.,
        sweep: TAU,
    };
    assert_eq!(disk.distance(Vec2::new(3., 4.)), 0.);
    let side = Span::Line(Vec2::new(-2., -3.), Vec2::new(-2., 3.));
    assert_eq!(side.distance(Vec2::ZERO), 2.);
    assert_eq!(side.distance(Vec2::new(1., 7.)), 5.);
    let arc = Span::Arc {
        center: Vec2::ZERO,
        radius: 3.,
        start: 0.,
        sweep: TAU * 0.25,
    };
    assert!((arc.distance(Vec2::new(-4., 0.)) - 5.).abs() < 1e-5);
}

use bevy_math::Affine2;
use bevy_sdf::{boundary::Boundary, composition::Boolean, Shape};
fn disk(x: f32, radius: f32) -> Boundary {
    Boundary::new(
        &Shape::circle(radius).unwrap(),
        Affine2::from_translation(Vec2::new(x, 0.)),
    )
    .unwrap()
}
fn nearest(b: &Boundary, p: Vec2) -> f32 {
    b.exposed()
        .iter()
        .map(|s| s.distance(p))
        .fold(f32::INFINITY, f32::min)
}
#[test]
fn compound_contour() {
    let joined = disk(-3., 5.).apply(disk(3., 5.), Boolean::Union);
    assert!((nearest(&joined, Vec2::ZERO) - 4.).abs() < 1e-5);
    let cut = joined.apply(disk(0., 1.), Boolean::Subtract);
    assert!((nearest(&cut, Vec2::ZERO) - 1.).abs() < 1e-5);
    let rect = Boundary::new(&Shape::rectangle(20., 6.).unwrap(), Affine2::IDENTITY).unwrap();
    let composite = rect.apply(disk(0., 5.), Boolean::Union);
    assert!((nearest(&composite, Vec2::ZERO) - 5.).abs() < 1e-5);
}

#[test]
fn tangent_cancellation() {
    let a = disk(-5., 5.);
    let b = disk(5., 5.);
    assert!(a
        .clone()
        .apply(b.clone(), Boolean::Intersection)
        .exposed()
        .is_empty());
    assert!(nearest(&a.clone().apply(b, Boolean::Union), Vec2::ZERO) < 1e-5);
    for op in [Boolean::Xor, Boolean::Subtract] {
        assert!(a.clone().apply(a.clone(), op).exposed().is_empty());
    }
    let rect = |x| {
        Boundary::new(
            &Shape::rectangle(4., 4.).unwrap(),
            Affine2::from_translation(Vec2::new(x, 0.)),
        )
        .unwrap()
    };
    let joined = rect(-2.).apply(rect(2.), Boolean::Union);
    assert_eq!(nearest(&joined, Vec2::ZERO), 2.);
}

#[test]
fn exact_stroke() {
    let joined = disk(-3., 5.).apply(disk(3., 5.), Boolean::Union);
    let center = joined.signed_distance(Vec2::ZERO).unwrap();
    assert!((center + 4.).abs() < 1e-5);
    assert!(center < -3.);
    assert_eq!(
        disk(0., 3.)
            .apply(disk(0., 3.), Boolean::Xor)
            .signed_distance(Vec2::ZERO),
        None
    );
}

#[test]
fn approximate_interior() {
    let joined = disk(-3., 5.).apply(disk(3., 5.), Boolean::Union);
    assert_eq!(joined.approximate_interior(Vec2::ZERO), Some(-2.));
    assert_eq!(joined.approximate_interior(Vec2::new(10., 0.)), Some(2.));
}

#[test]
fn ring_cutter_has_two_closed_contours() {
    let ring = Shape::ring(4., 1., 0., TAU).unwrap();
    let cutter =
        Boundary::new(&ring, Affine2::IDENTITY).expect("a full ring has two analytic circles");
    let result = disk(0., 8.).apply(cutter, Boolean::Subtract);
    assert_eq!(result.signed_distance(Vec2::ZERO), Some(-3.));
    assert_eq!(result.signed_distance(Vec2::new(3.5, 0.)), Some(0.5));
}

#[test]
fn maximum_axis_compound_uses_only_exposed_spans() {
    let joined = disk(-3., 5.).apply(disk(3., 5.), Boolean::Union);
    // At the origin the crossings (0,+/-4) attain the minimum L-infinity radius.
    assert!((joined.maximum_distance(Vec2::ZERO).unwrap() + 4.).abs() < 1e-4);
    let cancel = disk(-3., 5.).apply(disk(-3., 5.), Boolean::Xor);
    assert_eq!(cancel.maximum_distance(Vec2::ZERO), None);
    let cut = joined.apply(disk(0., 1.), Boolean::Subtract);
    assert!(
        (cut.maximum_distance(Vec2::ZERO).unwrap() - core::f32::consts::FRAC_1_SQRT_2).abs()
            < 0.0001
    );
}

#[test]
fn refine_warped_contour_and_enclosed_island() {
    use bevy_sdf::{boundary::PrecisionError, modifiers::Modifier};
    let disk = Shape::circle(2.).unwrap();
    let wave = [Modifier::wave(4., 12., core::f32::consts::FRAC_PI_2).unwrap()];
    // The disk lies strictly inside the search box. Corner-only tests miss it.
    let point = Vec2::new(0., 8.);
    let hit = disk.refine_distance(point, &wave, 12., 0.01).unwrap();
    assert!((hit.distance - 2.).abs() < 0.01);
    assert!((hit.point - point).length() > 1.99);
    assert!(
        disk.modified_distance(hit.point.into(), &wave)
            .unwrap()
            .abs()
            < 0.01
    );
    let point = Vec2::new(1.7, 4.);
    let hit = disk.refine_distance(point, &wave, 8., 0.01).unwrap();
    let reference = (0..20000)
        .map(|i| {
            let p = Vec2::from_angle(TAU * i as f32 / 20000.) * 2.;
            point.distance(p + Vec2::Y * 4. * bevy_math::ops::cos(TAU * p.x / 12.))
        })
        .fold(f32::INFINITY, f32::min);
    assert!((hit.distance.abs() - reference).abs() <= 0.01);
    assert_eq!(
        disk.refine_distance(Vec2::splat(100.), &wave, 1., 0.01)
            .unwrap_err(),
        PrecisionError::Unresolved
    );
    assert_eq!(
        disk.refine_distance(
            point,
            &[Modifier::grid([10.; 2], [0.; 2]).unwrap()],
            8.,
            0.01
        )
        .unwrap_err(),
        PrecisionError::Unsupported
    );
}

#[test]
fn no_span_ellipse_intersection_is_not_a_cancellation_witness() {
    let ellipse = Shape::ellipse(10., 5.).unwrap();
    // These controls intentionally exercise geometry without analytic spans.
    assert!(Boundary::new(&ellipse, Affine2::IDENTITY).is_none());
    let field = |x: f32, y: f32| ellipse.distance([x, y]).unwrap();
    assert!(field(6., 4.).abs() < 1e-4);
    assert_eq!(field(6., 4.), field(-6., 4.));
    assert!(field(5.875, 4.) < 0. && field(-6.125, 4.) > 0.);
    assert!(field(-9.875, 0.) < 0. && field(-10.125, 0.) > 0.);
}

#[test]
fn ellipse_union_origin_uses_exposed_boundary_and_bounded_queries_report_limits() {
    use bevy_sdf::{boundary::PrecisionError, modifiers::Modifier};
    let shape = Shape::ellipse(5., 4.).unwrap();
    // On the right ellipse's exposed half x>=0, squared distance to
    // the origin is x² + 16*(1-(x-c)²/25), increasing for x>=0.
    // The global minimum is therefore the intersection on the y axis.
    for c in [2., 3.] {
        let y = 4. * (1_f32 - c * c / 25.).sqrt();
        let raw = shape.distance([c, 0.]).unwrap();
        assert!((raw - (c - 5.)).abs() < 0.00001);
        assert!(y > raw.abs());
        for x in [-c, c] {
            assert!(shape.distance([x, y]).unwrap().abs() < 0.00001);
            assert!(shape.distance([x, y + 0.001]).unwrap() > 0.);
            assert!(shape.distance([x, y - 0.001]).unwrap() < 0.);
        }
        let query = Vec2::new(c, 0.);
        assert_eq!(
            shape.refine_distance(query, &[], 0.25, 0.001).unwrap_err(),
            PrecisionError::Unresolved
        );
        assert_eq!(
            shape
                .refine_distance(
                    query,
                    &[Modifier::grid([512.; 2], [0.; 2]).unwrap()],
                    8.,
                    0.001
                )
                .unwrap_err(),
            PrecisionError::Unsupported
        );
    }
}
