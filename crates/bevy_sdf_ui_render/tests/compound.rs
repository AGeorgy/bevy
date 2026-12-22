//! Paint ownership at the Boolean boundary.
use bevy_sdf::composition::{Boolean, Join};
#[test]
fn cutter_has_no_color_and_transparent_union_winner_stays_transparent() {
    let subtract = Join {
        operation: Boolean::Subtract,
        ..Default::default()
    };
    assert_eq!(subtract.evaluate(-1., -1.).second, 1.);
    let union = Join::default();
    assert_eq!(union.evaluate(-1., -1.).second, 0.);
    let smooth = Join {
        strength: 1_f32.try_into().unwrap(),
        ..union
    };
    let red = [1., 0., 0., 1.];
    let faded = red.map(|v| v * (1. - smooth.evaluate(0., 0.).second));
    assert_eq!(faded, [0.5, 0., 0., 0.5]);
}

#[test]
fn only_the_result_paints_unless_explicitly_requested() {
    use bevy_ecs::prelude::*;
    use bevy_sdf_ui::{CompositionGraph, DrawSource, SdfComposition, SdfShape};
    let mut world = World::new();
    let group = world.spawn(SdfComposition::default()).id();
    let source = world
        .spawn((
            SdfShape(bevy_sdf::Shape::circle(3.).unwrap()),
            ChildOf(group),
        ))
        .id();
    assert!(!CompositionGraph::read(&world).draws(source));
    world.entity_mut(source).insert(DrawSource);
    assert!(CompositionGraph::read(&world).draws(source));
}

#[test]
fn simple_projection() {
    use bevy_math::Vec2;
    use bevy_sdf::boundary::Span;
    let edge = Span::Line(Vec2::ZERO, Vec2::new(6., 8.));
    assert!((edge.distance(Vec2::new(7., 1.)) - 5.).abs() < 1e-5);
}

#[test]
fn compound_contour() {
    use bevy_math::{Affine2, Vec2};
    use bevy_sdf::{boundary::Boundary, Shape};
    let disk = |x| {
        Boundary::new(
            &Shape::circle(5.).unwrap(),
            Affine2::from_translation(Vec2::new(x, 0.)),
        )
        .unwrap()
    };
    let visible = disk(-3.).apply(disk(3.), Boolean::Union).exposed();
    assert!(visible.iter().all(|edge| edge.distance(Vec2::ZERO) > 3.99));
}

#[test]
fn tangent_cancellation() {
    use bevy_math::Affine2;
    use bevy_sdf::{boundary::Boundary, Shape};
    let disk = Boundary::new(&Shape::circle(5.).unwrap(), Affine2::IDENTITY).unwrap();
    assert!(disk
        .clone()
        .apply(disk, Boolean::Subtract)
        .exposed()
        .is_empty());
}

#[test]
fn exact_stroke() {
    use bevy_math::{Affine2, Vec2};
    use bevy_sdf::{boundary::Boundary, Shape};
    let disk = |x| {
        Boundary::new(
            &Shape::circle(5.).unwrap(),
            Affine2::from_translation(Vec2::new(x, 0.)),
        )
        .unwrap()
    };
    assert!(
        disk(-3.)
            .apply(disk(3.), Boolean::Union)
            .signed_distance(Vec2::ZERO)
            .unwrap()
            < -3.
    );
}

#[test]
fn approximate_interior() {
    use bevy_math::{Affine2, Vec2};
    use bevy_sdf::{boundary::Boundary, Shape};
    let disk = |x| {
        Boundary::new(
            &Shape::circle(5.).unwrap(),
            Affine2::from_translation(Vec2::new(x, 0.)),
        )
        .unwrap()
    };
    let joined = disk(-3.).apply(disk(3.), Boolean::Union);
    assert!(joined.approximate_interior(Vec2::ZERO).unwrap() > -3.);
}
