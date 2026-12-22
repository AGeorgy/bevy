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
