//! Exercise the same physical-pixel inputs used by the standalone renderer.
use bevy_math::{Affine2, Vec2};
use bevy_sdf::Shape;
#[path = "../../../examples/shared/sdf_ui/diagnostics.rs"]
mod diagnostics;
#[path = "../../../examples/shared/sdf_ui/fixtures.rs"]
mod fixtures;
#[path = "../../../examples/shared/sdf_ui/scripts.rs"]
mod scripts;
use fixtures::*;
#[test]
fn seed_allocation_and_paired_poses() {
    assert_eq!(sequence(0), [955863294, 110225632, 508781842]);
    assert_eq!(allocation(5), [3, 2, 0]);
    for (count, expected) in [
        (1000, [598, 299, 103]),
        (10000, [5996, 3003, 1001]),
        (100000, [59999, 30004, 9997]),
    ] {
        let mut bins = [0; 3];
        let mut kinds = [0; 13];
        for i in 0..count {
            let d = diameter(count, i);
            bins[match d {
                8 => 0,
                24 => 1,
                64 => 2,
                _ => panic!(),
            }] += 1;
            kinds[i % 13] += 1;
        }
        assert_eq!(bins, expected);
        assert!(kinds.iter().max().unwrap() - kinds.iter().min().unwrap() <= 1);
    }
    for size in [[1920, 1080], [3024, 1964]] {
        for tick in [0, 150, 300, 450] {
            let a = stress(1000, 1, true, size, tick).unwrap();
            let b = stress(1000, 2, true, size, tick).unwrap();
            let spread = stress(1000, 0, true, size, tick).unwrap();
            for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                assert_eq!(x.alpha, 1.);
                assert_eq!(y.alpha, 0.5);
                assert_eq!(x.center, y.center);
                assert_eq!(x.scale, y.scale);
                assert_eq!(x.angle, y.angle);
                assert_eq!(x.shape, y.shape);
                assert_eq!(x.shape, spread[i].shape);
                let v = viewport(size).unwrap();
                assert!(x.center.cmpge(v * 0.25).all() && x.center.cmple(v * 0.75).all());
            }
            if tick == 0 {
                assert_eq!(spread, stress(1000, 0, false, size, 0).unwrap());
            }
        }
    }
}
#[test]
fn reject_clipping_count_mismatch_and_unavailable_size() {
    let mut list = stress(37, 0, true, [1920, 1080], 0).unwrap();
    assert!(check(&list, 38, [1920, 1080]).is_err());
    list[0].center = Vec2::ZERO;
    assert!(check(&list, 37, [1920, 1080]).is_err());
    assert!(stress(1000, 0, false, [160, 1080], 0).is_err());
}
#[test]
fn diagnostic_poses() {
    for (id, count) in [
        ("diag-sparse", 1000),
        ("diag-dense", 5000),
        ("diag-panels", 200),
        ("diag-lines", 10000),
        ("diag-zoom", 50000),
    ] {
        let size = [1920, 1080];
        let start = diagnostics::scene(id, size, 0).unwrap();
        assert_eq!(start.len(), count);
        let next = diagnostics::scene(id, size, 300).unwrap();
        assert_eq!(next.len(), count);
        assert_eq!(next, diagnostics::scene(id, size, 300).unwrap());
        assert_eq!(next == start, id == "diag-sparse");
        assert_eq!(
            next[1].alpha,
            if matches!(id, "diag-lines" | "diag-dense") {
                0.5
            } else {
                1.
            }
        );
        if id == "diag-zoom" {
            assert_eq!(next[1].scale, start[1].scale * 0.25);
        }
        if id == "diag-panels" {
            assert_eq!(&start[1..], &next[1..]);
        }
    }
    assert!(diagnostics::scene("diag-sparse", [350, 220], 0).is_err());
}
#[test]
fn showcase_restarts_and_changes_only_the_requested_inputs() {
    for id in ["scroll", "zoom", "radius", "smooth"] {
        let a = scripts::scene(id, [1920, 1080], 0).unwrap();
        assert_eq!(a.len(), 146);
        let b = scripts::scene(id, [1920, 1080], 300).unwrap();
        assert_eq!(a, scripts::scene(id, [1920, 1080], 0).unwrap());
        assert_eq!(
            a.iter().zip(&b).filter(|(x, y)| x != y).count(),
            match id {
                "radius" => 10,
                "smooth" => 4,
                _ => 146,
            }
        );
    }
}
#[test]
fn distribution_overlap_is_measured_before_occlusion() {
    assert_eq!(PALETTE[0], [0.85, 0.15, 0.1]);
    let size = [1920, 1080];
    for frame in [0, 150, 300, 450] {
        let measure = |distribution| {
            overlap(
                &stress(1000, distribution, true, size, frame).unwrap(),
                size,
            )
            .unwrap()
        };
        let a = measure(0);
        let b = measure(1);
        assert!(b.ratio() > a.ratio());
        assert_eq!(b, measure(2));
    }
}
#[test]
fn all_templates_are_centered_and_normalized() {
    for k in 0..13 {
        let item = template(k, 64.).unwrap();
        assert!((item.half.max_element() * item.scale * 2. - 64.).abs() < 1e-4);
        assert_eq!(item.width > 0., matches!(k, 4 | 5 | 12));
    }
}

#[test]
fn full_input_matrix_stays_inside_at_all_quarter_turns() {
    for size in [[1920, 1080], [3024, 1964]] {
        for count in [1_000, 10_000, 100_000] {
            for distribution in 0..3 {
                for animated in [false, true] {
                    for frame in [0, 150, 300, 450] {
                        let items = stress(count, distribution, animated, size, frame).unwrap();
                        assert_eq!(items.len(), count);
                        for (i, item) in items.iter().enumerate() {
                            assert_eq!(item.alpha, if distribution == 2 { 0.5 } else { 1. });
                            let initial = diameter(count, i) as f32;
                            let factor = if animated {
                                [1., 1.25, 1., 0.75][(frame / 150) as usize]
                            } else {
                                1.
                            };
                            assert!(
                                (item.half.max_element() * 2. * item.scale - initial * factor)
                                    .abs()
                                    < 0.001
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn continuous_motion_envelope_covers_every_stress_item() {
    // Animated displacements are differences of two unit vectors times
    // six. The circumscribed disk contains every orientation of each box.
    for size in [[1920, 1080], [3024, 1964]] {
        let view = viewport(size).unwrap();
        for dense in [false, true] {
            let margin = if dense {
                view * 0.25 + 16.
            } else {
                Vec2::splat(80.)
            };
            let entries = stress(100_000, usize::from(dense), false, size, 0).unwrap();
            for item in entries {
                let free = item.center.min(view - item.center);
                assert!(free.cmpge(margin - 0.001).all());
                let reach = item.half.length() * item.scale * 1.25 + 12. + 1.;
                assert!(free.min_element() > reach);
                if dense {
                    assert!((free - 12.).cmpge(view * 0.25).all());
                }
            }
        }
        // Check all phases of the fundamental period. The two remaining
        // cycles use identical phase indices, including the wrap to zero.
        for frame in 0..600 {
            assert_eq!(theta(frame), theta(frame + 600));
            assert_eq!(theta(frame), theta(frame + 1200));
            let u = progress(frame);
            assert!((0.0..=1.0).contains(&u));
            let cell = view / Vec2::new(13., 12.);
            let d = 0.7 * cell.min_element();
            for id in ["scroll", "zoom", "radius", "smooth"] {
                let entries = scripts::scene(id, size, frame).unwrap();
                assert_eq!(entries.len(), 146);
                for (i, item) in entries.iter().enumerate() {
                    let center = cell * (Vec2::new((i % 13) as f32, (i / 13) as f32) + 0.5);
                    let want = match id {
                        "scroll" => center - Vec2::Y * 0.25 * view.y * u,
                        "zoom" => view * 0.5 + (center - view * 0.5) * (1. + 3. * u),
                        _ => center,
                    };
                    assert!(item.center.abs_diff_eq(want, 0.001));
                    if i >= 130 {
                        let Some(Group::Pair { op, nested, cutoff }) = item.group else {
                            panic!("missing compound")
                        };
                        assert_eq!((op, nested), (((i - 130) / 2) % 4, i % 2 == 1));
                        let width = if i < 138 {
                            0.
                        } else if id == "smooth" && nested {
                            0.08 + 0.12 * u
                        } else {
                            0.08
                        };
                        assert!((cutoff - width * d).abs() < 0.0001);
                    } else if i % 13 == 2 {
                        let Shape::RoundedBox(r) = &item.shape else {
                            panic!("missing panel")
                        };
                        let top = if id == "radius" {
                            0.05 + 0.25 * u
                        } else {
                            0.05
                        };
                        assert_eq!(r.radii(), [top, 0.1, 0.15, 0.2]);
                    }
                }
            }
        }
        for id in ["scroll", "zoom"] {
            let scene = scripts::scene(id, size, 300).unwrap();
            assert!(
                check(&scene, 146, size).is_err(),
                "this script intentionally crosses the viewport"
            );
        }
    }
}

#[test]
fn ten_thousand_top_level_results_and_a_repeatable_zoom() {
    let size = [1920, 1080];
    let a = scripts::scene("lod-10000", size, 0).unwrap();
    let b = scripts::scene("lod-10000", size, 90).unwrap();
    assert_eq!(a.len(), 10_000);
    assert_eq!(b.len(), a.len());
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x.center, y.center);
        assert!(x.scale < y.scale);
    }
    assert_eq!(a.iter().filter(|x| x.group.is_some()).count(), 4000);
    assert_eq!(
        a.iter()
            .filter(|x| matches!(x.shape, Shape::Polygon(_)))
            .count(),
        2000
    );
    assert_eq!(a.iter().filter(|x| x.width > 0.).count(), 2000);
}
