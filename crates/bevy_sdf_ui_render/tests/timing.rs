//! Synthetic clocks only. No workload is timed by the test suite.
#[path = "../../../examples/shared/sdf_ui/timing.rs"]
mod timing;
use timing::*;
#[test]
fn wait_for_a_complete_frame_and_reset_after_warmup() {
    let mut trial = Clock::default();
    assert_eq!(trial.phase(2.), Phase::Ready);
    trial.complete(3.);
    assert_eq!(trial.phase(3.), Phase::Warmup(-5.));
    assert_eq!(trial.phase(7.), Phase::Warmup(-1.));
    trial.complete(8.5);
    assert_eq!(trial.phase(8.5), Phase::Sample(0.));
    assert_eq!(trial.phase(38.499), Phase::Sample(38.499 - 8.5));
    assert_eq!(trial.phase(38.5), Phase::Done);
}
#[test]
fn timeout_is_since_last_gpu_completion_including_the_first() {
    let mut trial = Clock::default();
    assert!(!trial.stalled(59.999));
    assert!(trial.stalled(60.));
    trial.complete(48.);
    assert!(!trial.stalled(107.999));
    assert!(trial.stalled(108.));
}
#[test]
fn unobserved_counters_are_distinct_from_zero() {
    let sample = bevy_sdf_ui_render::diagnostics::Stages::default();
    assert_eq!(sample.gpu_ns, None);
    assert_eq!(sample.bytes_uploaded, 0);
    assert_eq!(sample.evaluations, None);
}
#[test]
fn short_screen_uses_separate_limits() {
    let mut trial = Clock::screen();
    trial.complete(0.);
    assert_eq!(trial.phase(0.), Phase::Warmup(-1.));
    trial.complete(1.);
    assert_eq!(trial.phase(1.), Phase::Sample(0.));
    assert_eq!(trial.phase(4.), Phase::Done);
    assert!(trial.stalled(9.));
}
