//! Variant isolation, activation and the fixed comparison schedule.
use bevy_sdf_ui_render::diagnostics::Experiment;
#[path = "../../../examples/shared/sdf_ui/comparisons.rs"]
mod comparisons;

#[test]
fn single_choice_and_restoration() {
    let mut trial = Experiment::select("o02-grid").unwrap();
    assert_eq!(trial.requested(), "o02-grid");
    assert!(!trial.engaged());
    assert!(Experiment::select("o02-grid,o02-tree").is_err());
    trial.restore();
    assert_eq!(trial.requested(), "untuned");
    assert_eq!(trial.actual(), "untuned");
    assert_eq!(trial.rejected(), 0);
    assert!(!trial.engaged());
}
#[test]
fn unavailable_choice_cannot_claim_a_win() {
    let trial = Experiment::select("o02-tree").unwrap();
    assert_eq!(trial.actual(), "untuned");
    assert!(trial.fallback().is_some());
    assert!(!trial.engaged());
    assert!(!comparisons::eligible(false, true, true));
    assert!(!comparisons::eligible(true, false, true));
    assert!(!comparisons::eligible(true, true, false));
    assert!(comparisons::eligible(true, true, true));
}
#[test]
fn schedule_is_versioned() {
    assert_eq!(comparisons::VERSION, 1);
    for n in 2..=34 {
        let id = format!("O{n:02}");
        let cases = comparisons::cases(&id).unwrap();
        assert!(!cases.is_empty());
        if n <= 7 {
            assert_eq!(cases, ["diag-sparse", "diag-dense", "scroll"]);
        }
        assert_eq!(comparisons::sweep(&id), matches!(n, 7 | 20 | 34));
    }
    assert_eq!(comparisons::cases("B4").unwrap().len(), 18);
    assert!(comparisons::sweep("B4"));
    assert!(comparisons::cases("O35").is_none());
}
#[path = "variants/viewport.rs"]
mod viewport;

#[path = "variants/bounds.rs"]
mod bounds;

#[path = "variants/grid.rs"]
mod grid;

#[path = "variants/lists.rs"]
mod lists;

#[path = "variants/tiled.rs"]
mod tiled;

#[path = "variants/empty.rs"]
mod empty;

#[path = "variants/dirty.rs"]
mod dirty;

#[path = "variants/persistent.rs"]
mod persistent;

#[path = "variants/incremental.rs"]
mod incremental;

#[path = "variants/lod.rs"]
mod lod;

#[path = "variants/pan_zoom.rs"]
mod pan_zoom;

#[path = "variants/patterns.rs"]
mod patterns;
