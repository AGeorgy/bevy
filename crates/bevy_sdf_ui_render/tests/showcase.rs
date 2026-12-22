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

#[test]
fn dragging_the_disk_edits_its_radius_in_local_units() {
    let mut view = navigation::Navigation::default();
    view.zoom_at(Vec2::ZERO, 2.);
    let mut radius = 30.;
    view.begin_drag(Some(0));
    view.drag(Vec2::new(14., 0.), &mut radius);
    assert_eq!(radius, 37.);
    assert_eq!(view.offset, Vec2::ZERO);
    view.begin_drag(None);
    view.drag(Vec2::new(10., 0.), &mut radius);
    assert_eq!(view.selected, Some(0));
    assert_eq!(view.offset.x, 10.);
    assert_eq!(radius, 37.);
}

#[test]
fn pinch_keeps_the_content_beneath_the_moving_midpoint() {
    let mut view = navigation::Navigation::default();
    view.pinch([Vec2::ZERO, Vec2::X * 20.], [Vec2::X * 20., Vec2::X * 60.]);
    assert_eq!(view.zoom, 2.);
    assert_eq!(view.offset, Vec2::X * 20.);
    view.pinch([Vec2::ZERO; 2], [Vec2::X; 2]);
    assert_eq!(view.zoom, 2.);
}

use bevy_sdf::Shape;
#[path = "../../../examples/shared/sdf_ui/controls.rs"]
mod controls;

#[test]
fn gallery_edits_are_independent_and_rejected_inputs_do_not_replace_geometry() {
    let mut gallery = controls::Gallery::default();
    let original = gallery.shape(2, 0.).unwrap();
    gallery.try_set(0, 25.);
    gallery.fixed[0] = true;
    gallery.try_set(2, 12.);
    let edited = gallery.shape(2, 0.).unwrap();
    assert_ne!(original, edited);
    gallery.try_set(2, 200.);
    assert_eq!(gallery.shape(2, 0.).unwrap(), edited);
    gallery.reset(2);
    assert_eq!(gallery.shape(2, 0.).unwrap(), original);
    assert_eq!(gallery.values[0], 25.);
    assert!(gallery.fixed[0]);
}

#[test]
fn gallery_has_thirteen_distinct_shapes_and_a_moving_dash() {
    let gallery = controls::Gallery::default();
    let mut shapes = Vec::new();
    for i in 0..controls::COUNT {
        let shape = gallery.shape(i, 0.).unwrap();
        assert!(!shapes.contains(&shape));
        shapes.push(shape);
    }
    assert_eq!(shapes.len(), 13);
    assert_ne!(gallery.shape(5, 3.).unwrap(), shapes[5]);
}

#[test]
fn field_edits_and_reset_are_scoped_to_the_current_tile() {
    use controls::{Field::*, Gallery};
    let mut gallery = Gallery::default();
    assert_eq!(gallery.field, Geometry);
    let radius = gallery.value(0, Geometry);
    gallery.edit(0, Width, 3.);
    assert_eq!(gallery.value(0, Geometry), radius);
    assert_eq!(gallery.value(0, Width), 5.);
    gallery.edit(0, Opacity, -1000.);
    assert_eq!(gallery.value(0, Opacity), 0.);
    gallery.edit(1, Rotation, 90.);
    gallery.edit(0, Spread, -5.);
    assert_eq!(gallery.value(0, Spread), 0.);
    gallery.reset(0);
    for field in controls::FIELDS {
        assert_eq!(gallery.value(0, field), Gallery::default().value(0, field));
    }
    assert_eq!(gallery.value(1, Rotation), 90.);
}
