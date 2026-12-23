//! Detail thresholds are physical pixels. Eligibility always beats history.
#[path = "../../src/variants/lod.rs"]
mod detail;
use bevy_math::{Affine2, Vec2};
use bevy_sdf_ui_render::diagnostics::Experiment;
use detail::{choose, project, Level::*, Policy::*};

#[test]
fn independent_levels_and_full_control() {
    for (name, policy, want) in [
        ("o11-simple", SimpleOnly, Simple),
        ("o11-silhouette", SilhouetteOnly, Silhouette),
        ("o11-aggregate", AggregateOnly, Aggregate),
        ("o11-negligible", NegligibleOnly, Negligible),
        ("o11-auto", Auto, Negligible),
    ] {
        assert_eq!(choose(policy, Full, 0.2, true, true), want);
        let mut mode = Experiment::select(name).unwrap();
        assert_eq!(mode.requested(), name);
        mode.restore();
        assert_eq!(mode.actual(), "untuned");
    }
    assert_eq!(choose(Auto, Full, 60., true, false), Full);
    assert_eq!(choose(AggregateOnly, Full, 2., false, false), Full);
}

#[test]
fn thresholds_do_not_chatter_and_safety_wins() {
    for (policy, threshold, level) in [
        (SimpleOnly, 32., Simple),
        (SilhouetteOnly, 12., Silhouette),
        (AggregateOnly, 4., Aggregate),
        (NegligibleOnly, 0.25, Negligible),
    ] {
        let mut state = Full;
        for scale in [0.99, 1.01, 0.99, 1.15] {
            state = choose(policy, state, threshold * scale, true, true);
            assert_eq!(state, level);
        }
        assert_eq!(choose(policy, state, threshold * 1.26, true, true), Full);
    }
    assert_eq!(choose(Auto, Negligible, 0.1, false, false), Silhouette);
    assert_eq!(choose(Auto, Aggregate, 1., false, false), Silhouette);
    assert_eq!(choose(Auto, Simple, f32::NAN, false, false), Full);
}

#[test]
fn projected_diameter_and_sample_support_preserve_visible_dots() {
    let t = Affine2::from_scale_angle_translation(Vec2::splat(2.), 0.5, Vec2::splat(20.));
    let (size, empty) = project(t.inverse(), 0.05, 1.).unwrap();
    assert!((size - 0.2).abs() < 0.00001);
    assert!(empty);
    let aligned = Affine2::from_translation(Vec2::splat(-20.5));
    assert!(!project(aligned, 0.1, 1.).unwrap().1);
    assert!(!project(t.inverse(), 0.05, 2.).unwrap().1);
    assert!(project(Affine2::from_scale(Vec2::new(1., 2.)), 0.1, 1.).is_none());
    assert!(project(Affine2::ZERO, 0.1, 1.).is_none());
}

#[test]
fn apparent_size_is_independent_of_sampling_density() {
    use detail::DisplayPolicy::*;
    let a = Angular {
        ppi: 100.,
        distance_mm: 600.,
    };
    let b = Angular {
        ppi: 200.,
        distance_mm: 900.,
    };
    assert_eq!(a.size(10.), b.size(30.));
    assert_eq!(
        Logical {
            pixels_per_unit: 2.
        }
        .size(20.),
        Pixels.size(10.)
    );
    assert_eq!(
        Angular {
            ppi: 0.,
            distance_mm: 300.
        }
        .size(11.),
        11.
    );
    assert_eq!(
        Angular {
            ppi: 200.,
            distance_mm: f32::NAN
        }
        .size(11.),
        11.
    );
    assert_eq!(
        Logical {
            pixels_per_unit: 0.
        }
        .size(11.),
        11.
    );
    assert_eq!(
        choose(Auto, Full, a.size(10.), false, false),
        choose(Auto, Full, b.size(30.), false, false)
    );
}

#[test]
fn redundant_points_are_removed_without_erasing_reversals_or_thin_bends() {
    let p = [
        Vec2::ZERO,
        Vec2::X,
        2. * Vec2::X,
        Vec2::X,
        Vec2::new(1.001, 0.01),
        Vec2::Y,
    ];
    let reduced = detail::simplify(&p);
    assert_eq!(reduced, vec![p[0], p[2], p[3], p[4], p[5]]);
}

#[test]
fn chord_envelope_contains_every_sample_of_the_curve() {
    let a = Vec2::new(-4., 0.);
    let b = Vec2::new(4., 0.);
    let c = Vec2::new(0., 6.);
    let bound = detail::deviation(a, c, b);
    for j in 0..=100 {
        let t = j as f32 / 100.;
        let q = a.lerp(c, t).lerp(c.lerp(b, t), t);
        assert!(q.distance(a.lerp(b, t)) <= bound + 0.00001);
    }
}

#[test]
fn reduced_blur_conserves_bilinear_weights_and_extent() {
    let weights = detail::blur_weights();
    let mut reference = [0f32; 5];
    let mut sum = 0.;
    for i in -8i32..=8 {
        let w = bevy_math::ops::exp(-0.0625 * (i * i) as f32);
        let x = (i + 8) as usize;
        reference[x / 4] += w * (1. - (x % 4) as f32 / 4.);
        if !x.is_multiple_of(4) {
            reference[x / 4 + 1] += w * (x % 4) as f32 / 4.;
        }
        sum += w;
    }
    for i in 0..5 {
        assert!((weights[i] - reference[i] / sum).abs() < 0.000001);
    }
    assert!(weights[0] > 0. && weights[4] > 0.);
}

#[test]
fn four_independent_compound_paths() {
    for mode in ["fx-full", "fx-geometry", "fx-effects", "fx-both"] {
        assert_eq!(Experiment::select(mode).unwrap().requested(), mode);
    }
}
