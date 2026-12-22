//! Synthetic report integrity and matched-trial checks.
#[path = "../../../examples/shared/sdf_ui/report.rs"]
mod report;
use report::*;
#[test]
fn median_p95_and_budget_do_not_hide_slow_frames() {
    let mut samples = vec![10.; 19];
    samples.push(70.);
    let s = summary(&samples).unwrap();
    assert_eq!((s.median, s.p95, s.in_budget), (10., 10., 19));
    assert_eq!(s.count, 20);
    assert!(s.passes());
    samples[0] = 18.;
    assert!(!summary(&samples).unwrap().passes());
    assert_eq!(summary(&[1., 2., 3., 100.]).unwrap().median, 2.5);
    for invalid in [vec![], vec![0.], vec![f64::NAN], vec![1., -2.]] {
        assert!(summary(&invalid).is_none());
    }
}
#[test]
fn failures_caps_and_missing_work_never_qualify() {
    assert!(valid("complete", true, 12, 12, 1));
    for status in [
        "timeout",
        "cancelled",
        "failed",
        "unsupported",
        "incomparable",
        "pending",
    ] {
        assert!(!valid(status, true, 12, 12, 1));
    }
    assert!(!valid("complete", false, 12, 12, 1));
    assert!(!valid("complete", true, 12, 11, 1));
    assert!(!valid("complete", true, 12, 12, 0));
}
#[test]
fn only_three_distinct_matched_repeats_count() {
    let a = [(1, 10.), (2, 9.9), (3, 10.1)];
    assert_eq!(
        compare(&a, &[(1, 10.1), (2, 10.1), (3, 9.)], true),
        Verdict::Tie
    );
    assert_eq!(
        compare(&a, &[(1, 8.), (2, 7.), (3, 10.)], true),
        Verdict::Faster
    );
    assert_eq!(
        compare(&a, &[(1, 12.), (2, 11.), (3, 10.)], true),
        Verdict::Slower
    );
    assert_eq!(compare(&a, &a, false), Verdict::Incomparable);
    for invalid in [
        &a[..2],
        &[(1, 10.), (1, 11.), (3, 10.)],
        &[(1, 10.), (2, 11.), (3, 10.)],
    ] {
        assert_eq!(compare(invalid, &a, true), Verdict::Inconclusive);
    }
}

#[test]
fn incomplete_or_discontinuous_samples_are_unverified() {
    assert!(complete_window(&[[0., 16000.], [16., 15000.]]));
    assert!(!complete_window(&[[0., 12000.]]));
    assert!(!complete_window(&[[0., 12000.], [16., 15000.]]));
    assert!(!complete_window(&[[0., 12000.], [11., 21000.]]));
    assert!(!complete_window(&[[0., 60000.]]));
}
