//! Boundary cases for live geometry edits.
use bevy_sdf::{Fraction, Length, RingSize};

#[test]
fn legal_zero_and_invalid_numbers() {
    assert_eq!(Length::try_from(0.).unwrap().get(), 0.);
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.] {
        assert!(Length::try_from(invalid).is_err(), "{invalid}");
        assert!(Fraction::try_from(invalid).is_err(), "{invalid}");
    }
    assert!(Fraction::try_from(1.).is_ok());
    assert!(Fraction::try_from(1.01).is_err());
}

#[test]
fn ring_edits_are_atomic() {
    let mut ring = RingSize::new(50., 10.).unwrap();
    let before = ring;
    assert!(ring.replace(2., 3.).is_err());
    assert_eq!(ring, before);
    ring.replace(2., 2.).unwrap();
    assert_eq!(ring.radius().get(), 2.);
    assert_eq!(ring.thickness().get(), 2.);
    assert!(RingSize::new(0., 0.).is_ok());
}

#[test]
fn signed_distance_at_circle_and_box_edges() {
    use bevy_sdf::Shape;
    let circle = Shape::circle(5.).unwrap();
    assert_eq!(circle.distance([3., 4.]), Some(0.));
    assert_eq!(circle.distance([0., 0.]), Some(-5.));
    assert_eq!(Shape::circle(0.).unwrap().distance([0., 0.]), None);
    let rect = Shape::rectangle(8., 6.).unwrap();
    assert_eq!(rect.distance([7., 7.]), Some(5.));
    assert_eq!(rect.distance([0., 0.]), Some(-3.));
    assert_eq!(Shape::rectangle(0., 6.).unwrap().distance([0., 0.]), None);
}

use bevy_sdf::Shape;
use core::f32::consts::{PI, TAU};

fn near(shape: &Shape, p: [f32; 2], d: f32) {
    let value = shape.distance(p).unwrap();
    assert!(
        (value - d).abs() < 0.0001,
        "{shape:?} at {p:?}: {value} vs {d}"
    );
}

#[test]
fn ellipse_and_asymmetric_corners() {
    let ellipse = Shape::ellipse(6., 3.).unwrap();
    near(&ellipse, [0., 0.], -3.);
    near(&ellipse, [7., 0.], 1.);
    near(&ellipse, [0., 3.], 0.);
    assert_eq!(Shape::ellipse(0., 3.).unwrap().distance([0.; 2]), None);
    let rect = Shape::rounded_box(10., 8., [7., 2., 1., 1.]).unwrap();
    near(&rect, [-5., -4.], 7. * (core::f32::consts::SQRT_2 - 1.));
    near(&rect, [5., 4.], core::f32::consts::SQRT_2 - 1.);
    assert!(Shape::rounded_box(10., 8., [7., 2., 1., 2.]).is_err());
}

#[test]
fn polygon_winding_concavity_and_star() {
    let mut vertices = [[-4., -3.], [4., -3.], [1., 0.], [4., 3.], [-4., 3.]];
    for _ in 0..2 {
        let shape = Shape::polygon(&vertices).unwrap();
        near(&shape, [0., 0.], -1.);
        assert!(shape.distance([3., 0.]).unwrap() > 0.);
        vertices.reverse();
    }
    assert!(Shape::polygon(&vertices[..2]).is_err());
    let triangle = Shape::triangle([[0., 0.], [4., 0.], [0., 4.]]).unwrap();
    near(&triangle, [1., 1.], -1.);
    assert_eq!(
        Shape::triangle([[0., 0.], [1., 1.], [2., 2.]])
            .unwrap()
            .distance([0.; 2]),
        None
    );
    near(&Shape::star(5, 5., 2.).unwrap(), [5., 0.], 0.);
    assert!(Shape::star(2, 5., 2.).is_err());
}

#[test]
fn directed_sweeps_and_empty_bands() {
    let ring = Shape::ring(10., 2., 0., TAU).unwrap();
    near(&ring, [0., 0.], 8.);
    near(&ring, [9., 0.], -1.);
    near(&Shape::pie(10., 0., PI).unwrap(), [0., -2.], 2.);
    near(&Shape::arc(5., 2., 0., 0.).unwrap(), [5., 0.], -1.);
    assert_eq!(Shape::pie(10., 0., 0.).unwrap().distance([1., 0.]), None);
    assert_eq!(
        Shape::ring(4., 0., 0., TAU).unwrap().distance([4., 0.]),
        None
    );
    assert!(Shape::arc(2., 2., 0., TAU + 1.).is_err());
}

#[test]
fn open_paths_and_point_strokes() {
    let a = [0., 0.];
    let b = [10., 0.];
    near(&Shape::capsule(a, b, 2.).unwrap(), [5., 0.], -2.);
    near(&Shape::segment(a, a, 0.).unwrap(), [3., 4.], 5.);
    near(&Shape::segment(a, b, 1.).unwrap(), [11., 0.], 0.);
    near(&Shape::dashed(a, b, 2., 3., 1., 0.).unwrap(), [0., 0.], 1.);
    near(&Shape::dashed(a, b, 2., 3., 1., 0.).unwrap(), [10., 0.], 2.);
    assert!(Shape::dashed(a, b, 0., 1., 0., 0.).is_err());
    near(&Shape::quadratic(a, b, a, 0.).unwrap(), [6., 0.], 1.);
    near(&Shape::quadratic(a, a, a, 0.).unwrap(), [3., 4.], 5.);
    near(&Shape::quadratic(a, [5., 8.], b, 0.).unwrap(), [5., 4.], 0.);
}

#[test]
fn sharp_corner_does_not_flatten_the_interior_field() {
    near(
        &Shape::rounded_box(10., 8., [1., 0., 1., 0.]).unwrap(),
        [0., 0.],
        -4.,
    );
}
