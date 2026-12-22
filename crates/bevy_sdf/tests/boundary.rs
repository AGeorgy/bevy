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
