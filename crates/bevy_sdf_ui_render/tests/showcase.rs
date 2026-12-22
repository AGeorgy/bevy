//! Navigation is shared by pointer and touch controls.
#[path = "../../../examples/ui/sdf_ui_showcase/navigation.rs"]
mod navigation;
use bevy_math::Vec2;
#[test]
fn pan_zoom_and_reset_preserve_selection() {
    let mut view = navigation::Navigation {
        selected: Some(3),
        ..Default::default()
    };
    view.pan(Vec2::splat(10.));
    view.zoom_at(Vec2::splat(20.), 2.);
    assert_eq!(view.zoom, 2.);
    assert_eq!(view.offset, Vec2::ZERO);
    view.reset_view();
    assert_eq!(view.zoom, 1.);
    assert_eq!(view.selected, Some(3));
}
