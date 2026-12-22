//! Comparison behavior for untimed renderer probes.
#[path = "support/reference.rs"]
mod reference;
#[test]
fn never_accept_missing_or_nonfinite_samples() {
    assert!(!reference::matches(&[], &[1.], 0.01));
    assert!(!reference::matches(&[], &[], 0.01));
    assert!(!reference::matches(
        &[f32::INFINITY],
        &[f32::INFINITY],
        0.01
    ));
    assert!(reference::matches(&[0.501], &[0.5], 0.002));
    assert!(!reference::matches(&[0.52], &[0.5], 0.002));
}

use reference::{compare, Frame, Probe};

fn motion() -> Vec<Frame<'static>> {
    (0..2)
        .map(|index| Frame {
            case: "audit-05",
            size: [64, 64],
            index,
            samples: vec![
                Probe {
                    pixel: [32, 32],
                    distance: -4.,
                    coverage: 1.,
                    color: [1., 0., 0., 1.],
                    gradient: None,
                },
                Probe {
                    pixel: [32, 36],
                    distance: 0.1 * index as f32,
                    coverage: 0.5 - 0.1 * index as f32,
                    color: [1., 0., 0., 1.],
                    gradient: Some([0., 1.]),
                },
            ],
        })
        .collect()
}

#[test]
fn frame_identity_and_motion_are_required() {
    let reference = motion();
    assert!(compare(&reference, &reference));
    for edit in 0..7 {
        let mut candidate = reference.clone();
        let frame = &mut candidate[1];
        match edit {
            0 => frame.index = 0,
            1 => frame.case = "audit-04a",
            2 => frame.size = [32, 32],
            3 => {
                frame.samples.pop();
            }
            4 => frame.samples = reference[0].samples.clone(),
            5 => frame.samples[0].pixel = [31, 32],
            _ => frame.samples[1].gradient = None,
        }
        assert!(!compare(&candidate, &reference), "bad capture {edit}");
    }
}
#[test]
fn edge_tolerance_never_relaxes_color_or_gradient_limits() {
    let reference = motion();
    let mut candidate = reference.clone();
    candidate[0].samples[1].coverage += 0.049;
    assert!(compare(&candidate, &reference));
    for edit in 0..5 {
        let mut bad = candidate.clone();
        let samples = &mut bad[0].samples;
        match edit {
            0 => samples[1].coverage += 0.01,
            1 => samples[0].coverage -= 0.02,
            2 => samples[1].color[3] -= 0.005,
            3 => samples[1].gradient = Some([0.002, 1.]),
            _ => samples[1].distance += 0.011,
        }
        assert!(!compare(&bad, &reference), "bad sample {edit}");
    }
}

#[test]
fn capture_contract() {
    use bevy_sdf_ui_render::capture::Capture;
    let args = |case: &str, size: &str| {
        ["--capture-v1", case, "--size", size, "--frame", "61"].map(String::from)
    };
    let valid = Capture::parse(&args("audit-04a", "2x1")).unwrap();
    assert_eq!(valid.frame, 61);
    for (case, size) in [
        ("audit-04", "1x1"),
        ("audit-16", "2x2"),
        ("audit-05", "0x1"),
        ("audit-04b", "4294967295x4294967295"),
    ] {
        assert!(Capture::parse(&args(case, size)).is_err());
    }
    let file =
        std::env::temp_dir().join(format!("sdf-capture-{}-contract.rgba", std::process::id()));
    assert!(valid.write(&file, &[0; 7]).is_err());
    valid.write(&file, &[1; 8]).unwrap();
    assert!(valid.write(&file, &[2; 8]).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), [1; 8]);
    std::fs::remove_file(file).unwrap();
}
#[path = "support/oracle.rs"]
mod oracle;
#[test]
fn analytic_reference_anchors() {
    let white = [1.; 4];
    let black = [0., 0., 0., 1.];
    assert_eq!(oracle::reference("audit-05", 0., 0., 1., 0.), black);
    assert_eq!(oracle::reference("audit-05", 0., 2., 1., 0.), white);
    assert_eq!(oracle::reference("audit-04a", 4., 0., 1., 0.), black);
    assert_eq!(oracle::reference("audit-04a", 7., 0., 1., 0.), white);
    assert_eq!(oracle::reference("audit-08", -0.5, 0., 1., 0.)[0], 0.75);
    assert_eq!(oracle::reference("audit-08", 0., 0., 1., 0.)[0], 0.5);
    assert_eq!(oracle::reference("audit-08", 0.5, 0., 1., 0.)[0], 0.25);
    assert_eq!(oracle::reference("audit-09", 0., 0., 1., 0.)[0], 1. / 255.);
    assert_eq!(oracle::reference("audit-11", 0., 0., 1., 0.)[0], 0.5);
}

use bevy_math::{Affine2, Vec2};
use bevy_sdf::{
    boundary::Boundary,
    composition::{Boolean, Join, Profile},
    FieldSample, Shape,
};

fn near(got: f32, want: f64, tolerance: f64) {
    assert!(
        (f64::from(got) - want).abs() <= tolerance,
        "{got} expected {want}"
    );
}

// Independent normalized analytic expressions from the blend contract.
// Differentiate this f64 oracle numerically, never the production shader.
fn minimum(profile: Profile, a: f64, b: f64, k: f64) -> (f64, f64) {
    use Profile::*;
    let m = a.min(b);
    let hard = if a <= b { 0. } else { 1. };
    if k == 0. {
        return (m, hard);
    }
    let gap = (a - b).abs();
    let r = core::f64::consts::FRAC_1_SQRT_2;
    let c = 1. - r;
    let h = |width: f64| (1. - gap / width).max(0.);
    let lowering = match profile {
        Quadratic => k * h(4. * k).powi(2),
        Cubic => k * h(6. * k).powi(3),
        Quartic => {
            let v = h(16. * k / 3.);
            k * v.powi(3) * (4. - v) / 3.
        }
        Exponential => k * (1. + (-gap / k).exp2()).log2(),
        Root => 0.5 * ((gap * gap + 4. * k * k).sqrt() - gap),
        Sigmoid => {
            if gap == 0. {
                k
            } else {
                gap / (gap / k).exp_m1()
            }
        }
        Circular => {
            let w = k / c;
            let v = h(w);
            0.5 * w * (1. + v - (1. + 2. * v - v * v).sqrt())
        }
        CircularApproximation => {
            let w = k / c;
            let v = h(w);
            w * v * v * (13. / 4. - 4. * r + (0.75 - r) * v * (v - 4.))
        }
        Geometric => {
            let radius = k / c;
            let x = (radius - a).max(0.);
            let y = (radius - b).max(0.);
            let weight = if x + y > 0. {
                y / (x + y)
            } else if a == b {
                0.5
            } else {
                hard
            };
            return (radius.max(m) - (x * x + y * y).sqrt(), weight);
        }
    };
    let weight = lowering / (2. * k);
    (m - lowering, if a <= b { weight } else { 1. - weight })
}

#[test]
fn profiles_keep_field_paint_and_derivative_separate() {
    use Profile::*;
    for profile in [
        Quadratic,
        Cubic,
        Quartic,
        Exponential,
        Root,
        Sigmoid,
        Circular,
        CircularApproximation,
        Geometric,
    ] {
        for k in [0_f32, 0.0001, 1., 2.] {
            let join = Join {
                profile,
                strength: k.try_into().unwrap(),
                ..Default::default()
            };
            for gap in [
                0_f32, 0.00001, 0.25, 1., 3.413, 3.415, 3.999, 4.001, 5.332, 5.334, 5.999, 6.001,
                9., 12., 32.,
            ] {
                for (a, b) in [(0., gap), (gap, 0.), (-gap, 0.), (0., -gap)] {
                    let got = join.evaluate(a, b);
                    let (x, y, w) = (f64::from(a), f64::from(b), f64::from(k));
                    let (d, paint) = minimum(profile, x, y, w);
                    near(got.distance, d, 0.00001);
                    near(got.second, paint, 0.00001);
                    if k == 0. && a == b {
                        assert_eq!(join.union_gradient_weight(a, b), None);
                        continue;
                    }
                    let step = if k == 0. { 1e-8 } else { w * 1e-5 };
                    let dx = (minimum(profile, x + step, y, w).0
                        - minimum(profile, x - step, y, w).0)
                        / (2. * step);
                    let dy = (minimum(profile, x, y + step, w).0
                        - minimum(profile, x, y - step, w).0)
                        / (2. * step);
                    let g = FieldSample {
                        distance: a,
                        gradient: Some(Vec2::X),
                    }
                    .union(
                        FieldSample {
                            distance: b,
                            gradient: Some(Vec2::Y),
                        },
                        join,
                    )
                    .gradient
                    .unwrap();
                    near(g.x, dx, 0.001);
                    near(g.y, dy, 0.001);
                    near(g.length(), (dx * dx + dy * dy).sqrt(), 0.001);
                }
            }
        }
    }
}

#[test]
fn direct_geometry_and_paint_anchors() {
    let disk = Shape::circle(1.).unwrap();
    let smooth = Join {
        strength: 0.25_f32.try_into().unwrap(),
        ..Default::default()
    };
    let joint = FieldSample::at(&disk, Vec2::X)
        .unwrap()
        .union(FieldSample::at(&disk, Vec2::Y).unwrap(), smooth);
    let gradient = joint.gradient.unwrap();
    assert!(gradient.abs_diff_eq(Vec2::splat(0.5), 0.001));
    near(gradient.length(), core::f64::consts::FRAC_1_SQRT_2, 0.001);
    let square = Shape::rectangle(20., 20.).unwrap();
    for angle in [0., core::f32::consts::FRAC_PI_4] {
        let t = Affine2::from_angle(angle);
        let point = t.transform_point2(Vec2::new(11., 0.));
        near(
            square.maximum_distance(point, t).unwrap(),
            if angle == 0. {
                1.
            } else {
                core::f64::consts::FRAC_1_SQRT_2
            },
            0.01,
        );
    }
    let arch = Shape::quadratic([0., 0.], [50., 100.], [100., 0.], 0.).unwrap();
    let bounds = arch.geometric_bounds(Affine2::IDENTITY).unwrap();
    assert!(bounds.min.abs_diff_eq(Vec2::ZERO, 0.01));
    assert!(bounds.max.abs_diff_eq(Vec2::new(100., 50.), 0.01));
    let circle = Shape::circle(5.).unwrap();
    let side = |x| Boundary::new(&circle, Affine2::from_translation(Vec2::new(x, 0.))).unwrap();
    let union = side(-3.).apply(side(3.), Boolean::Union);
    near(union.signed_distance(Vec2::ZERO).unwrap(), -4., 0.01);
    near(union.approximate_interior(Vec2::ZERO).unwrap(), -2., 0.01);
    assert!(side(0.)
        .apply(side(0.), Boolean::Xor)
        .signed_distance(Vec2::ZERO)
        .is_none());
    let xor = Join {
        operation: Boolean::Xor,
        ..Default::default()
    };
    for x in [-2., 2.] {
        for y in [-3., 3.] {
            assert_eq!(
                xor.evaluate(x, y).distance,
                if x * y > 0. { 2. } else { -2. }
            );
        }
    }
    let lens = |t| oracle::reference("audit-10", 11., 0., 1., t)[0];
    assert_eq!(lens(0.), 0.);
    assert_eq!(lens(core::f64::consts::FRAC_PI_2), 0.375);
    let alpha = oracle::reference("audit-11", 0., 0., 1., 0.)[0];
    assert_eq!(alpha + alpha * (1. - alpha), 0.75);
    let curve = Shape::quadratic([-1., 0.], [0., 2.], [1., 0.], 0.).unwrap();
    near(curve.distance([0., 0.]).unwrap(), 3_f64.sqrt() / 2., 0.01);
    near(curve.distance([0., 1.]).unwrap(), 0., 0.01);
    assert_eq!(curve.gradient([0., 0.]), None);
    assert_eq!(curve.gradient([0., 1.]), None);
}
