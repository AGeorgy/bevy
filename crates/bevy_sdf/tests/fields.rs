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
