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
