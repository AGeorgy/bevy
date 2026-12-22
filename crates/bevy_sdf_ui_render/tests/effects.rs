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
