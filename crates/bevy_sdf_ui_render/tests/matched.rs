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
