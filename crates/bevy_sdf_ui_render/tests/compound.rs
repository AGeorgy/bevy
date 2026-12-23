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

#[test]
fn compound_stroke_in_local_or_screen_units_follows_exposed_edges() {
    use bevy_math::{Affine2, Vec2};
    use bevy_sdf::{boundary::Boundary, Shape};
    let frame = Affine2::from_scale_angle_translation(
        Vec2::new(2., 1.),
        core::f32::consts::FRAC_PI_6,
        Vec2::new(80., 80.),
    );
    for fixed in [false, true] {
        let map = if fixed { frame } else { Affine2::IDENTITY };
        let rect = |x, w, h| {
            Boundary::new(
                &Shape::rectangle(w, h).unwrap(),
                map * Affine2::from_translation(Vec2::new(x, 0.)),
            )
            .unwrap()
        };
        let base = rect(-12., 36., 52.).apply(rect(12., 36., 52.), Boolean::Union);
        let cut = base.apply(rect(0., 20., 16.), Boolean::Subtract);
        for (mid, normal) in [
            (Vec2::new(30., 0.), Vec2::X),
            (Vec2::new(0., 26.), Vec2::Y),
            (Vec2::new(10., 0.), Vec2::NEG_X),
            (Vec2::new(0., 8.), Vec2::NEG_Y),
        ] {
            for sign in [-1., 1.] {
                for offset in [-2.5, -1.5, 1.5, 2.5] {
                    let p = sign * (mid + normal * offset);
                    let d = cut.signed_distance(map.transform_point2(p)).unwrap();
                    let expected = if fixed && normal.x != 0. {
                        2. * offset
                    } else {
                        offset
                    };
                    assert!((d - expected).abs() < 0.0001, "{p:?} {d} {expected}");
                }
            }
        }
    }
}

#[path = "support/oracle.rs"]
mod oracle;
#[test]
fn ellipse_slivers_and_real_crossings_survive_hard_boolean_cancellation() {
    let ellipse = bevy_sdf::Shape::ellipse(10., 5.).unwrap();
    for (name, operation) in [
        ("audit-06-ellipse-subtract", Boolean::Subtract),
        ("audit-06-ellipse-xor", Boolean::Xor),
    ] {
        let join = Join {
            operation,
            ..Default::default()
        };
        for shift in [0., 0.25, 12.] {
            for y in -6..=6 {
                for x in -18..=18 {
                    let x = x as f32 + 0.125;
                    let a = ellipse.distance([x + shift / 2., y as f32]).unwrap();
                    let b = ellipse.distance([x - shift / 2., y as f32]).unwrap();
                    if a.abs().min(b.abs()) < 0.0001 {
                        continue;
                    }
                    let visible =
                        oracle::reference(name, x.into(), y.into(), 1., shift.into())[0] > 0.;
                    assert_eq!(join.evaluate(b, a).distance < 0., visible);
                }
            }
        }
        assert_eq!(oracle::reference(name, -10., 0., 1., 0.25)[0], 1.);
        assert_eq!(oracle::reference(name, -0.125, 4., 1., 12.)[0], 1.);
    }
}
