//! Reference anchors from the independently specified blend table.
use bevy_sdf::composition::{Boolean, Join, Profile::*};
#[test]
fn nine_profiles() {
    let anchors: [(_, f64, f64); 9] = [
        (Quadratic, 0.562500, 0.281250),
        (Cubic, 0.578704, 0.289352),
        (Quartic, 0.569901, 0.284950),
        (Exponential, 0.584963, 0.292481),
        (Root, 0.618034, 0.309017),
        (Sigmoid, 0.581977, 0.290988),
        (Circular, 0.552344, 0.276172),
        (CircularApproximation, 0.549175, 0.274587),
        (Geometric, 0.767327, 0.414214),
    ];
    for (profile, lowering, p) in anchors {
        let join = Join {
            profile,
            strength: 1_f32.try_into().unwrap(),
            ..Default::default()
        };
        let result = join.evaluate(0., 1.);
        assert!(
            (f64::from(result.distance) + lowering).abs() < 0.000001,
            "{profile:?} {result:?}"
        );
        assert!((f64::from(result.second) - p).abs() < 0.000001);
        assert!((join.evaluate(1., 0.).second + result.second - 1.).abs() < 1e-6);
        assert_eq!(join.evaluate(0., 0.).second, 0.5);
        assert_eq!(
            Join {
                strength: Default::default(),
                ..join
            }
            .evaluate(1., 1.)
            .second,
            0.
        );
        let remote = join.evaluate(0., 12.);
        assert_eq!(
            remote.distance < 0.,
            matches!(profile, Exponential | Root | Sigmoid)
        );
    }
}
#[test]
fn hard_operations_and_gradient_are_distinct_from_paint() {
    for (operation, expected) in [
        (Boolean::Union, -3.),
        (Boolean::Intersection, -1.),
        (Boolean::Subtract, 1.),
        (Boolean::Xor, 1.),
    ] {
        assert_eq!(
            Join {
                operation,
                ..Default::default()
            }
            .evaluate(-1., -3.)
            .distance,
            expected
        );
    }
    let j = Join {
        strength: 1_f32.try_into().unwrap(),
        ..Default::default()
    };
    let slope = (j.evaluate(0., 2.001).distance - j.evaluate(0., 1.999).distance) / 0.002;
    assert!((slope - 0.25).abs() < 0.0001);
    assert_eq!(j.evaluate(0., 2.).second, 0.125);
    assert_eq!(j.evaluate(0., 4.).distance, 0.);
}

#[test]
fn quadratic_cutoff_and_zero_width_limit() {
    for k in [1.0_f32, 0.00001] {
        let j = Join {
            strength: k.try_into().unwrap(),
            ..Default::default()
        };
        for ratio in [0., 1.99, 2., 3.999, 4., 4.001] {
            let b = k * ratio;
            let w = 4. * f64::from(k);
            let delta = (w - f64::from(b)).max(0.);
            let expected = -delta * delta / (4. * w);
            let actual = j.evaluate(0., b);
            assert!((f64::from(actual.distance) - expected).abs() <= 1e-6 * w);
        }
    }
    let geometric = Join {
        profile: Geometric,
        strength: 1_f32.try_into().unwrap(),
        ..Default::default()
    };
    assert_eq!(geometric.evaluate(5., 5.).second, 0.5);
    assert!((geometric.evaluate(1., 1.).distance).abs() < 1e-6);
}

#[test]
fn gradient_weight_and_singular_ties() {
    let hard = Join::default();
    assert_eq!(hard.union_gradient_weight(0., 0.), None);
    let soft = Join {
        strength: 1_f32.try_into().unwrap(),
        ..hard
    };
    assert_eq!(soft.union_gradient_weight(0., 2.), Some(0.25));
    assert_eq!(soft.union_gradient_weight(0., 0.), Some(0.5));
    assert_eq!(soft.combine(None, Some(-1.)).unwrap().second, 1.);
    assert_eq!(
        Join {
            operation: Boolean::Intersection,
            ..soft
        }
        .combine(None, Some(3.)),
        None
    );
}
