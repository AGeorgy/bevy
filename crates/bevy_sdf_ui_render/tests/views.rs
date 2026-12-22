//! Dedicated SDF camera behavior.
use bevy_app::App;
use bevy_camera::{Camera, Camera2d, Camera3d, Projection, RenderTargetInfo};
use bevy_math::UVec2;
use bevy_render::camera::CameraRenderGraph;
use bevy_sdf_ui_render::{SdfUiCamera, SdfUiRenderPlugin, SdfUiSchedule};

#[test]
fn dedicated_camera_without_render_app() {
    let mut app = App::new();
    app.add_plugins(SdfUiRenderPlugin);
    let world = app.world_mut();
    let ordinary = world.spawn(Camera2d).id();
    let sdf = world.spawn(SdfUiCamera).id();
    assert!(world.get::<SdfUiCamera>(ordinary).is_none());
    assert!(world.get::<Camera2d>(sdf).is_none());
    assert!(world.get::<Camera3d>(sdf).is_none());
    assert!(world.get::<Camera>(sdf).is_some());
    assert!(matches!(
        world.get::<Projection>(sdf),
        Some(Projection::Orthographic(_))
    ));
    assert_eq!(
        world.get::<CameraRenderGraph>(sdf).unwrap().0,
        CameraRenderGraph::new(SdfUiSchedule).0
    );
    world.despawn(sdf);
    assert_eq!(world.query::<&SdfUiCamera>().iter(world).count(), 0);
    assert!(world.get::<Camera>(ordinary).is_some());
}

#[test]
fn inactive_missing_or_empty_target_has_no_viewport() {
    let mut camera = Camera::default();
    assert_eq!(SdfUiCamera::viewport(&camera), None);
    for size in [UVec2::ZERO, UVec2::new(100, 50), UVec2::new(80, 90)] {
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: size,
            scale_factor: 2.,
        });
        assert_eq!(
            SdfUiCamera::viewport(&camera).map(|r| r.size()),
            (size != UVec2::ZERO).then_some(size)
        );
    }
    camera.is_active = false;
    assert_eq!(SdfUiCamera::viewport(&camera), None);
}

#[test]
fn queued_pipeline_cannot_draw() {
    use bevy_render::render_resource::CachedPipelineState;
    use bevy_sdf_ui_render::SdfViewState;
    assert_eq!(
        SdfViewState::from_pipeline(&CachedPipelineState::Queued),
        SdfViewState::Pending
    );
}

#[test]
fn clipped_circle_uses_viewport_origin_and_scale() {
    use bevy_math::{Affine2, Rect, Vec2};
    use bevy_sdf_ui_render::local_sample;
    use bevy_ui::{CalculatedClip, UiGlobalTransform};
    let transform = UiGlobalTransform::from(Affine2::from_translation(Vec2::splat(100.)));
    let clip = CalculatedClip::default().with_rect(Rect::new(-100., -100., 0., 100.), &transform);
    let sample = |x| {
        local_sample(
            Vec2::new(x, 120.),
            Vec2::new(40., 20.),
            &transform,
            0.5,
            Some(&clip),
        )
    };
    assert_eq!(sample(130.), Some(Vec2::new(-5., 0.)));
    assert_eq!(sample(150.), None);
}
