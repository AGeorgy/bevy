//! Check the same example definitions used in the interactive gallery.
use bevy_sdf::{PolygonRadius, Shape};
use bevy_sdf_ui::SdfShape;
#[path = "../../../examples/shared/sdf_ui/catalogue.rs"]
mod catalogue;

#[test]
fn all_44_reset_shapes_are_live() {
    let mut world = bevy_ecs::world::World::new();
    let entity = world.spawn(SdfShape(Shape::circle(0.).unwrap())).id();
    for id in 1..=catalogue::COUNT {
        let next = catalogue::example(id).unwrap_or_else(|_| panic!("missing Q{id:02}"));
        let mut current = world.get_mut::<SdfShape>(entity).unwrap();
        current.0 = next;
        for point in [[0., 0.], [8., -13.], [-30., 40.]] {
            assert!(
                current.0.distance(point).is_some_and(f32::is_finite),
                "Q{id:02} at {point:?}"
            );
        }
    }
    assert!(catalogue::example(45).is_err());
}
#[test]
fn characteristic_distances() {
    for (id, p, want) in [
        (3, [60., 40.], 12. / core::f32::consts::SQRT_2),
        (5, [0., 0.], -10.),
        (7, [50., 0.], 0.),
        (8, [0., 35.], 0.),
        (13, [-40., 0.], -20.),
        (21, [0., 10.], 0.),
        (25, [0., 0.], -30.),
        (26, [0., 0.], -20.),
        (27, [0., 0.], 21.),
        (32, [0., 0.], -10.),
        (35, [10., 2.], 0.),
        (36, [50., 40.], 0.),
        (39, [0., -40.], 0.),
        (41, [50., 0.], 0.),
    ] {
        let shape = catalogue::example(id).unwrap();
        let d = shape.distance(p).unwrap();
        assert!(
            (d - want).abs() < 0.001,
            "Q{id:02} at {p:?} got {d} expected {want}"
        );
    }
}
