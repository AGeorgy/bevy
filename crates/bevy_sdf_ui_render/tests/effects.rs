//! Rendering parameter contracts.
use bevy_sdf_ui::Falloff;
#[test]
fn falloffs_and_remote_light() {
    assert_eq!(Falloff::default().intensity(0.5), 0.25);
    assert_eq!(Falloff::Linear.intensity(0.5), 0.5);
    assert_eq!(Falloff::Squared.intensity(2.), 0.);
    assert_eq!(Falloff::Inverse.intensity(99.), 0.01);
    assert_eq!(Falloff::Inverse.intensity(-1.), 1.);
}

use bevy_sdf_ui::{Extent, Ramp, SdfFill, SdfGradient, Stop, StopPosition};
#[test]
fn stops_preserve_order_and_resolve_auto_positions() {
    let mut stops = vec![Stop::auto(SdfFill::default()); 5];
    stops[2].position = StopPosition::Absolute(30.);
    stops[3].position = StopPosition::Fraction(0.3);
    let g = SdfGradient::new(Ramp::Linear(0.), stops).unwrap();
    let positions: Vec<_> = g.resolved(100.).iter().map(|s| s.0).collect();
    assert_eq!(positions, [0., 0.15, 0.3, 0.3, 1.]);
}
#[test]
fn gradients_reject_invalid_edits() {
    assert!(SdfGradient::new(Ramp::Linear(0.), vec![]).is_err());
    let stops = vec![Stop::auto(SdfFill::NONE)];
    for ramp in [
        Ramp::Linear(f32::NAN),
        Ramp::Radial {
            center: [0.5, 0.5],
            extent: Extent::Ellipse([0., 1.]),
        },
        Ramp::Distance(1., 1.),
    ] {
        assert!(SdfGradient::new(ramp, stops.clone()).is_err());
    }
    assert_eq!(Extent::default(), Extent::ClosestCorner);
}

#[test]
fn stock_positions_and_hints_are_retained() {
    use bevy_color::Color;
    use bevy_ui::{AngularColorStop, ColorStop};
    let mut percent = ColorStop::percent(Color::WHITE, 25.);
    percent.hint = 0.25;
    let stop = Stop::try_from(percent).unwrap();
    assert!(matches!(stop.position, StopPosition::Fraction(0.25)));
    assert_eq!(stop.hint.get(), 0.25);
    let angle = Stop::try_from(AngularColorStop::new(Color::BLACK, 1.25)).unwrap();
    assert!(matches!(angle.position, StopPosition::Absolute(1.25)));
}

#[test]
fn groups_keep_all_lights_and_never_schedule_empty_work() {
    use bevy_sdf_ui::LightMode;
    assert_eq!(LightMode::Direct.groups(5), 5);
    assert_eq!(LightMode::Accumulated.groups(5), 1);
    let groups = LightMode::Grouped(3.try_into().unwrap());
    assert_eq!(groups.groups(7), 3);
    assert_eq!(groups.groups(2), 2);
    assert_eq!(groups.groups(0), 0);
}

#[test]
fn separate_painted_bounds() {
    use bevy_math::{Affine2, Rect, Vec2};
    use bevy_sdf_ui::{Influence, SdfEffects, SdfStroke, Shadow, StrokeAlignment, StrokeWidth};
    let geom = Rect::new(0., 0., 100., 50.);
    let shadow = Shadow::new([4., -3.], SdfFill::default(), 2_f32.try_into().unwrap()).unwrap();
    let stroke = SdfStroke {
        alignment: StrokeAlignment::Outer,
        width: StrokeWidth::Fixed(3_f32.try_into().unwrap()),
        ..Default::default()
    };
    let b = Influence::new(
        geom,
        Affine2::from_scale(Vec2::new(2., 1.)),
        Default::default(),
        Some(stroke),
        Some(SdfEffects {
            shadow: Some(shadow),
            ..Default::default()
        }),
    );
    assert_eq!(b.geometry, geom);
    assert_eq!(b.painted, Rect::new(-3.5, -8.5, 115.5, 53.5));
}

#[test]
fn audit_04a_repeated_geometry_keeps_the_distant_winner() {
    use bevy_math::Vec2;
    use bevy_sdf::{
        modifiers::{CopyTransform, Repetition},
        Shape,
    };
    let field = Shape::circle(1.).unwrap();
    let placements = Repetition::new(
        [1., 1., 14.]
            .into_iter()
            .enumerate()
            .map(|(i, r)| CopyTransform::new([10. * i as f32, 0.], 0., r, false).unwrap())
            .collect(),
    );
    for x in -12..=140 {
        let x = x as f32 / 4.;
        let expected = (x.abs() - 1.)
            .min((x - 10.).abs() - 1.)
            .min((x - 20.).abs() - 14.);
        assert!(
            (placements.distance(&field, Vec2::new(x, 0.)).unwrap() - expected).abs() < 0.00001
        );
    }
}

#[test]
fn audit_04b_displaced_shell_keeps_its_hole() {
    use bevy_sdf::{modifiers::Modifier, Shape};
    use core::f32::consts::TAU;
    let field = Shape::circle(4.).unwrap();
    for frame in 0..=60 {
        let phase = frame as f32 * TAU / 60.;
        let edits = [
            Modifier::shell(0.75).unwrap(),
            Modifier::grid([12.; 2], [0.; 2]).unwrap(),
            Modifier::wave(4., 12., phase).unwrap(),
        ];
        let y = 4. * bevy_math::ops::sin(phase);
        assert!(field.modified_distance([0., y], &edits).unwrap() > 3.);
        assert!(field.modified_distance([0., y + 4.], &edits).unwrap() < -0.7);
    }
}

#[path = "support/oracle.rs"]
mod oracle;

#[test]
fn audit_07_profile_cutoffs_and_08_physical_edge() {
    use bevy_sdf::composition::{Join, Profile};
    for (profile, width, at_nine) in [
        (Profile::Quadratic, 8., 0.),
        (Profile::Cubic, 12., -0.03125),
    ] {
        let join = Join {
            profile,
            strength: 2_f32.try_into().unwrap(),
            ..Default::default()
        };
        assert_eq!(join.evaluate(0., 0.).distance, -2.);
        assert!((join.evaluate(0., 9.).distance - at_nine).abs() < 1e-6);
        assert!(join.evaluate(0., width - 0.125).distance < 0.);
        assert_eq!(join.evaluate(0., width).distance, 0.);
        assert_eq!(join.evaluate(0., width + 0.125).distance, 0.);
    }
    for scale in [0.5, 1., 2.] {
        for (x, want) in [(-0.5, 0.75), (0., 0.5), (0.5, 0.25)] {
            assert_eq!(
                oracle::reference("audit-08", x / scale, 0., scale, 0.)[0],
                want
            );
        }
    }
}

#[test]
fn audit_09_weak_lights_10_lens_and_11_self_crossing() {
    use bevy_sdf_ui::SdfLight;
    let light = SdfLight::ambient(SdfFill::default(), 0.2 / 255.).unwrap();
    let summed = (0..5).map(|_| light.radiance()[0]).sum::<f32>();
    assert!((f64::from(summed) - oracle::reference("audit-09", 0., 0., 1., 0.)[0]).abs() < 1e-8);
    let lens = |t| oracle::reference("audit-10", 11., 0., 1., t)[0];
    assert_eq!(lens(0.), 0.);
    assert_eq!(lens(core::f64::consts::FRAC_PI_2), 0.375);
    let single = oracle::reference("audit-11", 0., 0., 1., 0.)[0];
    assert_eq!(single, 0.5);
    assert_eq!(single + single * (1. - single), 0.75);
}

#[test]
fn audit_12_chamfer_and_13_remote_blocker() {
    use bevy_sdf::composition::{Boolean, Decoration, Treatment};
    let chamfer = Decoration::new(Treatment::Chamfer, 4., 0., 1).unwrap();
    for x in -12..12 {
        for y in -12..12 {
            let u = f64::from(x) + 0.25;
            let v = f64::from(y) + 0.25;
            let b = u * 3_f64.sqrt() * 0.5 + v * 0.5;
            let d = chamfer.distance(Boolean::Union, u as f32, b as f32);
            assert_eq!(d <= 0., oracle::reference("audit-12", u, v, 1., 0.)[0] > 0.);
        }
    }
    let shadow = |t| oracle::reference("audit-13", -12., 0., 1., t)[0];
    assert_eq!(shadow(0.), 0.);
    assert_eq!(shadow(core::f64::consts::FRAC_PI_2), 32. / 56.);
}
#[test]
fn audit_14_clipped_dashes_and_15_quadratic_tie() {
    use bevy_sdf::Shape;
    for tick in 0..=40 {
        let time = f64::from(tick) / 40.;
        let shape = Shape::dashed([0., 0.], [6., 0.], 7., 3., (time * 10.) as f32, 1.).unwrap();
        for sample in -8..=32 {
            let x = f64::from(sample) * 0.25 + 0.125;
            let actual = shape.distance([x as f32, 0.]).is_some_and(|d| d <= 0.);
            assert_eq!(
                actual,
                oracle::reference("audit-14", x, 0., 1., time)[0] > 0.,
                "phase {tick}, x {x}"
            );
        }
    }
    let q = Shape::quadratic([-1., 0.], [0., 2.], [1., 0.], 0.).unwrap();
    for p in [[0., 0.], [0., 1.]] {
        assert!(q.gradient(p).is_none());
    }
    let a = q.gradient([-0.01, 0.]).unwrap();
    let b = q.gradient([0.01, 0.]).unwrap();
    assert!((a[0] + b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5);
}

#[test]
fn lens_softens_both_edges_without_moving_either_midpoint() {
    for width in [2., 12.] {
        for spread in [1., 5., 9.] {
            assert_eq!(oracle::lens_ramps(-width / 2., width, spread)[0], 0.5);
            assert_eq!(oracle::lens_ramps(width / 2., width, spread)[1], 0.5);
            for (i, center) in [-width / 2., width / 2.].into_iter().enumerate() {
                assert_eq!(
                    oracle::lens_ramps(center - spread / 2., width, spread)[i],
                    1.
                );
                assert_eq!(
                    oracle::lens_ramps(center + spread / 2., width, spread)[i],
                    0.
                );
            }
            let [inner, outer] = oracle::lens_ramps(0., width, spread);
            assert!((outer - inner - (width / spread).min(1.)).abs() < 1e-10);
        }
    }
}
