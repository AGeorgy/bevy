//! Identity comparisons for the stock adapter and candidate.
use bevy_math::ops::sin;
#[path = "../../../examples/shared/sdf_ui/matched.rs"]
mod matched;
use matched::*;
#[test]
fn compare_every_input() {
    for id in 1..=10 {
        let a = stimulus(id, [1920, 1080], 150).unwrap();
        assert_eq!(a.items.len(), 130);
        assert_eq!(a, stimulus(id, [1920, 1080], 150).unwrap());
        for change in 0..6 {
            let mut b = a.clone();
            match change {
                0 => b.items[0].angle += 0.1,
                1 => b.items[0].color[1] += 0.1,
                2 => b.items[0].clips.push([1., 1.]),
                3 => b.frame += 1,
                4 => b.backend = "different",
                _ => b.size[0] += 1,
            }
            assert_ne!(a, b);
        }
    }
}
#[test]
fn odd_size_origin_is_rounded_before_motion() {
    let scene = stimulus(9, [520, 480], 150).unwrap();
    let first = &scene.items[0];
    assert_eq!(first.size, [28., 21.]);
    assert_eq!(first.center[1] - first.size[1] / 2., 10.);
    assert_eq!(first.delta, [4., 3.]);
}

#[test]
fn coverage_replay_keeps_the_same_layout_and_excludes_shadow() {
    for case in 1..=10 {
        let scene = stimulus(case, [520, 480], 150).unwrap();
        let mut mask = scene.clone();
        mask.coverage_only();
        assert_eq!(mask.palette, [[1.; 3]; 3]);
        for (original, white) in scene.items.iter().zip(mask.items) {
            let mut expected = original.clone();
            expected.color = [1.; 3];
            expected.shadow = false;
            assert_eq!(white, expected);
        }
    }
}

#[test]
fn all_comparison_phases_preserve_order_and_geometry() {
    for size in [[1920, 1080], [3024, 1964]] {
        for case in 1..=10 {
            let reset = stimulus(case, size, 0).unwrap();
            for frame in 0..1800 {
                let current = stimulus(case, size, frame).unwrap();
                assert_eq!(current.items.len(), 130);
                let angle = core::f64::consts::TAU * f64::from(frame % 600) / 600.;
                for (i, (item, base)) in current.items.iter().zip(&reset.items).enumerate() {
                    assert_eq!(item.center, base.center);
                    assert_eq!(item.size, base.size);
                    assert_eq!(item.color, COLORS[i % 3]);
                    assert_eq!(item.clips, base.clips);
                    let wave = angle.sin();
                    match case {
                        9 => {
                            assert!((f64::from(item.delta[0]) - 4. * wave).abs() < 0.00001);
                            assert!((f64::from(item.delta[1]) - 3. * wave).abs() < 0.00001);
                            assert!((f64::from(item.scale) - 1. - 0.1 * wave).abs() < 0.00001);
                            assert!((f64::from(item.angle) - angle).abs() < 0.00001);
                        }
                        10 => {
                            let [w, h] = size.map(f64::from);
                            let span = 0.7 * (w / 13.).min(h / 12.);
                            assert!((f64::from(item.delta[0]) - 0.25 * span * wave).abs() < 0.0001);
                            assert_eq!(item.clips.len(), 2);
                        }
                        _ => assert_eq!(item, base),
                    }
                }
            }
        }
    }
}
