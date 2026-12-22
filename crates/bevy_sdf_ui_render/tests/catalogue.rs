//! Check the same example definitions used in the interactive gallery.
use bevy_math::Vec2;
use bevy_sdf::{CornerProfile, PolygonRadius, Shape};
use bevy_sdf_ui::SdfShape;
#[path = "../../../examples/shared/sdf_ui/catalogue.rs"]
mod catalogue;

#[test]
fn all_44_reset_shapes_are_live() {
    let mut world = bevy_ecs::world::World::new();
    let entity = world.spawn(SdfShape(Shape::circle(0.).unwrap())).id();
    for id in 1..=catalogue::COUNT + catalogue::EXTRA {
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
    assert!(catalogue::example(catalogue::COUNT + catalogue::EXTRA + 1).is_err());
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

#[test]
fn edit_every_geometry_parameter_and_preserve_last_valid_value() {
    for id in 1..=catalogue::COUNT + catalogue::EXTRA {
        let row = catalogue::row(id).unwrap();
        let initial = row.values();
        assert_eq!(
            row.build(&initial).unwrap(),
            catalogue::example(id).unwrap()
        );
        for i in 0..initial.len() {
            let mut values = initial.clone();
            assert!(row.edit(&mut values, i, f32::NAN).is_err());
            assert_eq!(values, initial);
            let delta = row.fields[i].step;
            let changed = row
                .edit(&mut values, i, initial[i] + delta)
                .or_else(|_| row.edit(&mut values, i, initial[i] - delta))
                .unwrap_or_else(|e| panic!("Q{id} field {i}: {e}"));
            assert_ne!(changed, catalogue::example(id).unwrap(), "Q{id} field {i}");
            assert_eq!(
                row.edit(&mut values, i, initial[i]).unwrap(),
                catalogue::example(id).unwrap()
            );
        }
    }
}

#[test]
fn coupled_limits_are_atomic_and_sweeps_reach_both_ends() {
    use core::f32::consts::TAU;
    for (id, index, endpoint, outside) in [
        (2, 2, 48., 49.),
        (3, 2, 40., 41.),
        (19, 2, 50., 51.),
        (20, 2, TAU, TAU + 0.01),
        (21, 1, -50., -51.),
        (22, 3, TAU, TAU + 0.01),
        (23, 1, 50., 51.),
        (25, 1, 100., 101.),
        (26, 4, 80., 81.),
        (31, 2, 14., 15.),
        (40, 0, 1., 0.),
    ] {
        let row = catalogue::row(id).unwrap();
        let mut v = row.values();
        row.edit(&mut v, index, endpoint)
            .unwrap_or_else(|e| panic!("Q{id} {e}"));
        assert!(row.edit(&mut v, index, outside).is_err(), "Q{id}");
        assert_eq!(v[index], endpoint);
    }
    for (id, i) in [(20, 2), (22, 3), (23, 3), (51, 3)] {
        let row = catalogue::row(id).unwrap();
        let mut v = row.values();
        let start = row.edit(&mut v, i, 0.).unwrap();
        let end = row.edit(&mut v, i, TAU).unwrap();
        assert_ne!(start, end);
    }
}

#[test]
fn every_geometry_control_reaches_its_two_edge_examples() {
    for id in 1..=catalogue::COUNT + catalogue::EXTRA {
        let row = catalogue::row(id).unwrap();
        let initial = row.values();
        for i in 0..initial.len() {
            let ends = catalogue::endpoints(id, i, &initial);
            assert!(ends[0] < ends[1]);
            for value in ends {
                let mut v = initial.clone();
                let shape = row
                    .edit(&mut v, i, value)
                    .unwrap_or_else(|e| panic!("Q{id} field {i} at {value}: {e}"));
                for p in [[0., 0.], [8., -13.], [-30., 40.]] {
                    assert!(
                        shape.distance(p).is_none_or(f32::is_finite),
                        "Q{id} field {i} at {value}"
                    );
                }
            }
        }
    }
}

#[test]
fn reset_values_follow_the_authoring_contract() {
    use core::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};
    // Keep this table independent of the controls so a change to both the
    // reset constructor and its own defaults cannot silently move an example.
    let rows: &[&[f32]] = &[
        &[50.],
        &[120., 80., 8., 16., 24., 32., 0., 0.],
        &[120., 80., 12.],
        &[120., 80.],
        &[-40., 0., 40., 0., 20.],
        &[-40., 0., 40., 0., 0.],
        &[100., 60.],
        &[60., 100., 70.],
        &[90., 60., 20.],
        &[90.],
        &[80., 100.],
        &[-40., 30., 10., -45., 50., 20.],
        &[-40., 0., 40., 0., 20., 10.],
        &[50.],
        &[50., 0.],
        &[50.],
        &[50.],
        &[50.],
        &[5., 50., 25.],
        &[50., 0., FRAC_PI_2],
        &[50., 10.],
        &[45., 10., 0., PI],
        &[50., 10., 0., TAU],
        &[36., PI, 25., 10.],
        &[100., 60.],
        &[-40., 0., 40., 0., 40.],
        &[50., 45., 24., 0.],
        &[50., 0.6],
        &[60., 16., 30., 0.8],
        &[80.],
        &[100., 28., 0.],
        &[60., 10.],
        &[-40., -30., 40., -30., 10., 0., 40., 30., -40., 30.],
        &[50., 30.],
        &[0.02],
        &[100., 40.],
        &[-40., 0., 0., -60., 40., 0., 0.],
        &[50., 0.5],
        &[80., 40.],
        &[5., 16., 12.],
        &[50.],
        &[50., 0.25, 1.],
        &[100.],
        &[22., FRAC_PI_3],
        &[-40., 0., 40., 0., 12.],
        &[-40., 0., 40., 0., 12., 6., 0., 0.],
        &[-60., -40., 60., -40., 60., 40., -60., 40.],
        &[-40., 0., 0., -40., 40., 0., 0.],
        &[0.; 3],
        &[0.; 3],
        &[50., 10., 0., PI],
        &[-40., 0., -20., -60., 20., 60., 40., 0.],
    ];
    assert_eq!(rows.len(), catalogue::COUNT + catalogue::EXTRA);
    for (i, &values) in rows.iter().enumerate() {
        let id = i + 1;
        assert_eq!(
            catalogue::row(id).unwrap().values(),
            values,
            "geometry {id}"
        );
    }
}

#[path = "support/edge.rs"]
mod edge;
#[test]
fn inner_corners_and_rotated_edges_have_one_physical_pixel_of_spread() {
    for x in [7, 32] {
        for y in [7, 32] {
            assert_eq!(edge::reference(4, x, y), 1.);
        }
    }
    assert_eq!(edge::reference(4, 8, 8), 0.);
    // The local top straight edge is 10.5 units from the pivot. With
    // clockwise rotation and 1.1 scale it lies at screen x = 35.55.
    assert!((edge::reference(9, 35, 23) - 0.55).abs() < 1e-6);
    assert!((edge::reference(9, 12, 23) - 0.55).abs() < 1e-6);
}
