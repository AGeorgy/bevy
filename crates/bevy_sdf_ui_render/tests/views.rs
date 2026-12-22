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

#[test]
fn rebinding_requires_a_valid_target_and_viewport() {
    use bevy_camera::Viewport;
    use bevy_math::URect;

    let mut camera = Camera {
        viewport: Some(Viewport {
            physical_position: UVec2::new(12, 8),
            physical_size: UVec2::new(64, 32),
            ..Default::default()
        }),
        ..Default::default()
    };
    let expected = Some(URect::new(12, 8, 76, 40));
    let target = |width, scale_factor| {
        Some(RenderTargetInfo {
            physical_size: UVec2::new(width, 40),
            scale_factor,
        })
    };
    camera.computed.target_info = target(76, 2.);
    assert_eq!(SdfUiCamera::viewport(&camera), expected);
    camera.computed.target_info = None;
    assert_eq!(SdfUiCamera::viewport(&camera), None);
    camera.computed.target_info = target(75, 1.);
    assert_eq!(SdfUiCamera::viewport(&camera), None);
    for scale in [0., -1., f32::NAN, f32::INFINITY] {
        camera.computed.target_info = target(76, scale);
        assert_eq!(SdfUiCamera::viewport(&camera), None, "scale {scale}");
    }
    camera.computed.target_info = target(76, 1.);
    assert_eq!(SdfUiCamera::viewport(&camera), expected);
}

#[test]
fn invalid_viewport_cannot_wrap_back_onto_the_target() {
    use bevy_camera::Viewport;
    let mut camera = Camera {
        viewport: Some(Viewport {
            physical_position: UVec2::splat(u32::MAX - 1),
            physical_size: UVec2::splat(4),
            ..Default::default()
        }),
        ..Default::default()
    };
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::splat(100),
        scale_factor: 1.,
    });
    assert_eq!(SdfUiCamera::viewport(&camera), None);
}

#[test]
fn pending_materials_and_images_are_visuals_but_layout_is_not() {
    use bevy_color::Color;
    use bevy_ecs::prelude::*;
    use bevy_sdf_ui_render::StockUiVisuals;
    use bevy_ui::{widget::ImageNode, Node, Outline};

    #[derive(Component)]
    struct PendingMaterial;

    let mut world = World::new();
    let mut visuals = StockUiVisuals::default();
    let entity = world.spawn(Node::default()).id();
    assert!(!visuals.contains(world.entity(entity)));
    world.entity_mut(entity).insert(PendingMaterial);
    assert!(!visuals.contains(world.entity(entity)));
    visuals.register::<PendingMaterial>();
    assert!(visuals.contains(world.entity(entity)));
    world.entity_mut(entity).remove::<PendingMaterial>();
    assert!(!visuals.contains(world.entity(entity)));
    world.entity_mut(entity).insert(ImageNode::default());
    assert!(visuals.contains(world.entity(entity)));
    world
        .entity_mut(entity)
        .remove::<ImageNode>()
        .insert(Outline {
            color: Color::WHITE,
            ..Default::default()
        });
    assert!(visuals.contains(world.entity(entity)));
}
