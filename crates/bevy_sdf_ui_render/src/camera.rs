use bevy_camera::{Camera, OrthographicProjection, Projection, RenderTarget};
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use bevy_math::{URect, UVec2};
use bevy_render::render_resource::CachedPipelineState;

/// A dedicated camera for fullscreen signed distance UI.
#[derive(Component, Default)]
#[require(Camera, Projection::Orthographic(OrthographicProjection::default_2d()))]
pub struct SdfUiCamera;

/// View schedule for the SDF renderer.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SdfUiSchedule;

impl SdfUiCamera {
    /// Physical viewport for a drawable camera.
    pub fn viewport(camera: &Camera) -> Option<URect> {
        if !camera.is_active {
            return None;
        }
        let target = camera.computed.target_info.as_ref()?;
        if !target.scale_factor.is_finite() || target.scale_factor <= 0. {
            return None;
        }
        let min = camera
            .viewport
            .as_ref()
            .map_or(UVec2::ZERO, |v| v.physical_position);
        let size = camera.physical_viewport_size()?;
        // Check the remaining extent before adding the origin. A viewport
        // inherited from another target can exceed the new dimensions.
        if size.min_element() == 0 || size.cmpgt(target.physical_size.saturating_sub(min)).any() {
            return None;
        }
        Some(URect {
            min,
            max: min + size,
        })
    }
}

/// Whether the current view can draw its current scene.
#[derive(Debug, PartialEq, Eq)]
pub enum SdfViewState {
    /// Pipeline creation is incomplete.
    Pending,
    /// This pipeline cannot run.
    Unsupported,
    /// The current pipeline is usable.
    Ready,
}
impl SdfViewState {
    /// Classifies a pipeline without blocking the render thread.
    pub fn from_pipeline(state: &CachedPipelineState) -> Self {
        match state {
            CachedPipelineState::Queued | CachedPipelineState::Creating(_) => Self::Pending,
            CachedPipelineState::Err(_) => Self::Unsupported,
            CachedPipelineState::Ok(_) => Self::Ready,
        }
    }
}

// Bevy refreshes camera dimensions on projection or target asset changes.
// Switching between two already loaded targets need not change either.
pub(crate) fn refresh_target(
    mut cameras: Query<(&mut Camera, &mut Projection), (With<SdfUiCamera>, Changed<RenderTarget>)>,
) {
    for (mut camera, mut projection) in &mut cameras {
        camera.computed.target_info = None;
        projection.set_changed();
    }
}
