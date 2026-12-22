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
